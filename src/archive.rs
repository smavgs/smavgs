use crate::common::{
    bounded, digest, hash_reader, hash_region, hex, local_name, parent, publish_dir, safe_link,
    utf8_path, write_new,
};
use crate::history::{self, INDEX_LIMIT};
use anyhow::{bail, ensure, Context, Result};
use flate2::{read::ZlibDecoder, write::ZlibEncoder, Compression};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

const HEADER: u64 = 88;
const BATCH: u64 = 8 * 1024 * 1024;
const MAGIC: &[u8; 8] = b"SMAVG001";

#[derive(Serialize, Deserialize)]
struct Record {
    path: String,
    codec: String,
    offset: u64,
    length: u64,
    payload_sha256: String,
    sha256: String,
    logical_size: u64,
    is_text: bool,
}
#[derive(Serialize, Deserialize)]
struct Family {
    id: String,
    kind: String,
    codec: String,
    offset: u64,
    length: u64,
    sha256: String,
    file_count: u64,
    logical_bytes: u64,
}
#[derive(Serialize, Deserialize)]
struct Entry {
    path: String,
    kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    mode: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    target: Option<String>,
}
#[derive(Serialize, Deserialize)]
struct Manifest {
    format: String,
    version: u64,
    manifest_codec: String,
    created_at: String,
    source_path: String,
    payload_sha256: String,
    payload_bytes: u64,
    file_count: u64,
    logical_bytes: u64,
    families: Vec<Family>,
    fallback_files: Vec<Record>,
    planner: Value,
    #[serde(default)]
    tree_entries: Vec<Entry>,
    #[serde(default)]
    tree_entry_count: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    file_mode_default: Option<u32>,
    #[serde(default)]
    file_mode_overrides: BTreeMap<String, u32>,
}
#[derive(Serialize)]
pub struct Stats {
    pub files: u64,
    pub logical_bytes: u64,
    pub archive_bytes: u64,
    pub sha256: String,
    pub verified: bool,
}
struct Archive {
    file: File,
    manifest: Manifest,
    start: u64,
    stats: Stats,
}

#[cfg(unix)]
fn mode(meta: &fs::Metadata) -> u32 {
    use std::os::unix::fs::PermissionsExt;
    meta.permissions().mode() & 0o7777
}
#[cfg(not(unix))]
fn mode(_: &fs::Metadata) -> u32 {
    0o644
}
#[cfg(unix)]
fn set_mode(path: &Path, value: u32) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(value & 0o777))?;
    Ok(())
}
#[cfg(not(unix))]
fn set_mode(_: &Path, _: u32) -> Result<()> {
    Ok(())
}

struct Source {
    relative: String,
    path: PathBuf,
    size: u64,
}
fn fallback(source: &Source, output: &mut File, manifest: &mut Manifest) -> Result<()> {
    let mut input = File::open(&source.path)?;
    let offset = output.stream_position()?;
    let mut encoder = ZlibEncoder::new(&mut *output, Compression::best());
    let mut h = Sha256::new();
    let mut count = 0;
    let mut text = true;
    let mut buf = [0u8; 65536];
    loop {
        let n = input.read(&mut buf)?;
        if n == 0 {
            break;
        }
        if count == 0 {
            text = !buf[..n].contains(&0);
        }
        encoder.write_all(&buf[..n])?;
        h.update(&buf[..n]);
        count += n as u64;
    }
    encoder.finish()?;
    let end = output.stream_position()?;
    let length = end - offset;
    let compressed = hash_region(output, offset, length)?;
    manifest.fallback_files.push(Record {
        path: source.relative.clone(),
        codec: "full_zlib".into(),
        offset,
        length,
        payload_sha256: compressed,
        sha256: hex(&h.finalize()),
        logical_size: count,
        is_text: text,
    });
    manifest.logical_bytes = manifest
        .logical_bytes
        .checked_add(count)
        .context("size overflow")?;
    Ok(())
}
fn flush_batch(items: &[Source], out: &mut File, m: &mut Manifest) -> Result<()> {
    if items.len() >= 2 {
        let mut members = Vec::new();
        let mut individual = 0usize;
        for item in items {
            let bytes = bounded(File::open(&item.path)?, BATCH)?;
            individual += history::zlib(&bytes)?.len();
            members.push((item.relative.clone(), bytes));
        }
        let packed = history::encode(&members)?;
        if packed.len() < individual {
            let offset = out.stream_position()?;
            out.write_all(&packed)?;
            let logical = members.iter().map(|(_, d)| d.len() as u64).sum();
            m.families.push(Family {
                id: format!("family-{}", m.families.len()),
                kind: "history_pack".into(),
                codec: history::V4.into(),
                offset,
                length: packed.len() as u64,
                sha256: digest(&packed),
                file_count: items.len() as u64,
                logical_bytes: logical,
            });
            m.logical_bytes += logical;
            return Ok(());
        }
    }
    for s in items {
        fallback(s, out, m)?;
    }
    Ok(())
}

pub fn pack(source: &Path, output: &Path) -> Result<Stats> {
    let root = source.canonicalize()?;
    ensure!(root.is_dir(), "source must be a directory");
    fs::create_dir_all(parent(output))?;
    let outdir = parent(output).canonicalize()?;
    ensure!(
        !outdir.starts_with(&root),
        "archive must be outside the input directory"
    );
    ensure!(output.symlink_metadata().is_err(), "archive already exists");
    let mut m = Manifest {
        format: "smavg-container".into(),
        version: 1,
        manifest_codec: "zlib".into(),
        created_at: "1970-01-01T00:00:00Z".into(),
        source_path: ".".into(),
        payload_bytes: 0,
        payload_sha256: String::new(),
        file_count: 0,
        logical_bytes: 0,
        families: vec![],
        fallback_files: vec![],
        planner: json!({"implementation":"smavgs","deterministic":true}),
        tree_entries: vec![],
        tree_entry_count: 0,
        file_mode_default: Some(0o644),
        file_mode_overrides: BTreeMap::new(),
    };
    let mut files = Vec::new();
    for ent in WalkDir::new(&root)
        .min_depth(1)
        .follow_links(false)
        .sort_by_file_name()
    {
        let entry = ent?;
        let path = entry.path();
        let name = utf8_path(path.strip_prefix(&root)?)?;
        let meta = fs::symlink_metadata(path)?;
        if meta.file_type().is_symlink() {
            let target = fs::read_link(path)?;
            let target = target.to_str().context("non-UTF-8 symlink")?.to_owned();
            safe_link(&name, &target)?;
            m.tree_entries.push(Entry {
                path: name,
                kind: "symlink".into(),
                target: Some(target),
                mode: None,
            });
        } else if meta.is_dir() {
            m.tree_entries.push(Entry {
                path: name,
                kind: "dir".into(),
                mode: Some(mode(&meta)),
                target: None,
            });
        } else if meta.is_file() {
            if mode(&meta) != 0o644 {
                m.file_mode_overrides.insert(name.clone(), mode(&meta));
            }
            files.push(Source {
                relative: name,
                path: path.to_owned(),
                size: meta.len(),
            });
        } else {
            bail!("unsupported filesystem entry at {name}");
        }
    }
    m.file_count = files.len() as u64;
    m.tree_entry_count = m.tree_entries.len() as u64;
    files.sort_by(|a, b| {
        a.path
            .extension()
            .cmp(&b.path.extension())
            .then(a.relative.cmp(&b.relative))
    });
    let mut spool = tempfile::tempfile_in(&outdir)?;
    let (mut first, mut size) = (0, 0);
    for i in 0..files.len() {
        if i > first && (size + files[i].size > BATCH || i - first >= 128) {
            flush_batch(&files[first..i], &mut spool, &mut m)?;
            first = i;
            size = 0;
        }
        if files[i].size > BATCH {
            fallback(&files[i], &mut spool, &mut m)?;
            first = i + 1;
            size = 0;
        } else {
            size += files[i].size;
        }
    }
    flush_batch(&files[first..], &mut spool, &mut m)?;
    spool.rewind()?;
    (m.payload_sha256, m.payload_bytes) = hash_reader(&mut spool)?;
    spool.rewind()?;
    let packed = history::zlib(&serde_json::to_vec(&m)?)?;
    let mut tmp = tempfile::NamedTempFile::new_in(&outdir)?;
    let payload_hash = hash_region_raw(&mut spool, m.payload_bytes)?;
    tmp.write_all(MAGIC)?;
    tmp.write_all(&(packed.len() as u64).to_le_bytes())?;
    tmp.write_all(&m.payload_bytes.to_le_bytes())?;
    tmp.write_all(&Sha256::digest(&packed))?;
    tmp.write_all(&payload_hash)?;
    tmp.write_all(&packed)?;
    spool.rewind()?;
    io::copy(&mut spool, &mut tmp)?;
    tmp.flush()?;
    tmp.as_file().sync_all()?;
    let stats = verify(tmp.path())?;
    tmp.persist_noclobber(output)?;
    Ok(stats)
}
fn hash_region_raw(file: &mut File, len: u64) -> Result<Vec<u8>> {
    file.rewind()?;
    let mut h = Sha256::new();
    let n = io::copy(&mut file.take(len), &mut h)?;
    ensure!(n == len, "truncated payload");
    Ok(h.finalize().to_vec())
}

impl Archive {
    fn open(path: &Path) -> Result<Self> {
        let mut file = File::open(path)?;
        let size = file.metadata()?.len();
        let mut h = [0u8; HEADER as usize];
        file.read_exact(&mut h).context("short archive header")?;
        ensure!(&h[..8] == MAGIC, "expected a SMAVG001 archive");
        let index_size = u64::from_le_bytes(h[8..16].try_into()?);
        let payload = u64::from_le_bytes(h[16..24].try_into()?);
        ensure!(
            index_size <= INDEX_LIMIT
                && index_size
                    .checked_add(HEADER)
                    .and_then(|n| n.checked_add(payload))
                    == Some(size),
            "archive length mismatch"
        );
        let index = bounded((&mut file).take(index_size), INDEX_LIMIT)?;
        ensure!(
            Sha256::digest(&index)[..] == h[24..56],
            "manifest checksum mismatch"
        );
        let m: Manifest = serde_json::from_slice(&history::unzip(&index, INDEX_LIMIT)?)?;
        ensure!(
            m.format == "smavg-container" && m.version == 1 && m.manifest_codec == "zlib",
            "invalid container version"
        );
        ensure!(
            m.planner.is_null() || m.planner.is_object(),
            "invalid archive planner"
        );
        let offset = HEADER + index_size;
        ensure!(
            hex(&h[56..]) == m.payload_sha256
                && m.payload_bytes == payload
                && hash_region(&mut file, offset, payload)? == m.payload_sha256,
            "payload checksum mismatch"
        );
        ensure!(
            m.tree_entry_count == m.tree_entries.len() as u64,
            "tree count mismatch"
        );
        let stats = Stats {
            files: m.file_count,
            logical_bytes: m.logical_bytes,
            archive_bytes: size,
            sha256: String::new(),
            verified: false,
        };
        Ok(Self {
            file,
            manifest: m,
            start: offset,
            stats,
        })
    }
    fn process(
        mut self,
        dest: Option<&Path>,
        mut select: Option<(&str, &mut File)>,
    ) -> Result<Stats> {
        let m = &self.manifest;
        let mut occupied = BTreeMap::<String, bool>::new();
        for e in &m.tree_entries {
            local_name(&e.path)?;
            ensure!(
                occupied.insert(e.path.clone(), e.kind == "dir").is_none(),
                "duplicate tree entry"
            );
            match e.kind.as_str() {
                "dir" => {
                    ensure!(
                        e.mode.is_some_and(|v| v <= 0o7777),
                        "invalid directory mode"
                    );
                }
                "symlink" => safe_link(
                    &e.path,
                    e.target.as_deref().context("missing symlink target")?,
                )?,
                _ => bail!("unknown tree entry"),
            }
        }
        let links: BTreeMap<_, _> = m
            .tree_entries
            .iter()
            .filter_map(|e| e.target.as_deref().map(|t| (e.path.as_str(), t)))
            .collect();
        for (name, target) in &links {
            let mut parts: Vec<_> = name.split('/').collect();
            parts.pop();
            let mut pending: std::collections::VecDeque<_> = target.split('/').collect();
            let mut hops = 0;
            while let Some(part) = pending.pop_front() {
                match part {
                    "" | "." => continue,
                    ".." => {
                        ensure!(
                            parts.pop().is_some(),
                            "symlink chain escapes the archive at {name}"
                        );
                    }
                    _ => {
                        parts.push(part);
                        if let Some(next) = links.get(parts.join("/").as_str()) {
                            hops += 1;
                            ensure!(
                                hops <= 40,
                                "cyclic or excessively long symlink chain at {name}"
                            );
                            parts.pop();
                            for component in next.split('/').rev() {
                                pending.push_front(component);
                            }
                        }
                    }
                }
            }
        }
        let mut seen = BTreeSet::new();
        let (mut count, mut total, mut found) = (0u64, 0u64, false);
        let mut member =
            |name: &str, data: &mut dyn Read, len: u64, expected: Option<&str>| -> Result<()> {
                local_name(name)?;
                ensure!(
                    !occupied.contains_key(name) && seen.insert(name.to_owned()),
                    "duplicate file {name:?}"
                );
                for p in Path::new(name).ancestors().skip(1) {
                    if let Some(key) = p.to_str() {
                        ensure!(
                            occupied.get(key) != Some(&false) && !seen.contains(key),
                            "non-directory parent"
                        );
                    }
                }
                let mut file = None;
                if let Some(root) = dest {
                    let target = root.join(name);
                    fs::create_dir_all(parent(&target))?;
                    file = Some(
                        OpenOptions::new()
                            .create_new(true)
                            .write(true)
                            .open(target)?,
                    );
                }
                let mut sha = Sha256::new();
                let mut bytes = 0;
                let mut buf = [0u8; 65536];
                loop {
                    let n = data.read(&mut buf)?;
                    if n == 0 {
                        break;
                    }
                    bytes += n as u64;
                    ensure!(bytes <= len, "file exceeds declared length");
                    sha.update(&buf[..n]);
                    if let Some(out) = &mut file {
                        out.write_all(&buf[..n])?;
                    }
                    if let Some((which, out)) = &mut select {
                        if *which == name {
                            out.write_all(&buf[..n])?;
                        }
                    }
                }
                ensure!(bytes == len, "file length mismatch");
                if let Some(hash) = expected {
                    ensure!(
                        hex(&sha.finalize()) == hash,
                        "file checksum mismatch for {name}"
                    );
                }
                found |= select.as_ref().is_some_and(|(which, _)| *which == name);
                if let Some(root) = dest {
                    set_mode(
                        &root.join(name),
                        *m.file_mode_overrides
                            .get(name)
                            .unwrap_or(&m.file_mode_default.unwrap_or(0o644)),
                    )?;
                }
                count += 1;
                total = total.checked_add(len).context("size overflow")?;
                Ok(())
            };
        for family in &m.families {
            ensure!(family.kind == "history_pack", "unknown family kind");
            check_segment(
                &mut self.file,
                self.start,
                m.payload_bytes,
                family.offset,
                family.length,
                &family.sha256,
            )?;
            let (mut n, mut sz) = (0, 0u64);
            history::decode(
                (&mut self.file).take(family.length),
                family.length,
                &family.codec,
                |name, bytes| {
                    member(name, &mut &bytes[..], bytes.len() as u64, None)?;
                    n += 1;
                    sz = sz
                        .checked_add(bytes.len() as u64)
                        .context("size overflow")?;
                    Ok(())
                },
            )?;
            ensure!(
                n == family.file_count && sz == family.logical_bytes,
                "family totals mismatch"
            );
        }
        for record in &m.fallback_files {
            ensure!(record.codec == "full_zlib", "unknown fallback codec");
            check_segment(
                &mut self.file,
                self.start,
                m.payload_bytes,
                record.offset,
                record.length,
                &record.payload_sha256,
            )?;
            let mut dec = ZlibDecoder::new((&mut self.file).take(record.length));
            member(
                &record.path,
                &mut dec,
                record.logical_size,
                Some(&record.sha256),
            )?;
            ensure!(dec.total_in() == record.length, "trailing fallback bytes");
        }
        ensure!(
            total == m.logical_bytes && count == m.file_count,
            "archive totals mismatch"
        );
        for path in occupied.keys().chain(seen.iter()) {
            for p in Path::new(path)
                .ancestors()
                .skip(1)
                .filter_map(|p| p.to_str())
            {
                ensure!(
                    !seen.contains(p) && occupied.get(p) != Some(&false),
                    "non-directory parent"
                );
            }
        }
        for (path, mode) in &m.file_mode_overrides {
            ensure!(
                seen.contains(path) && *mode <= 0o7777,
                "invalid permissions entry"
            );
        }
        ensure!(
            m.file_mode_default.unwrap_or(0) <= 0o7777,
            "invalid default permissions"
        );
        if select.is_some() {
            ensure!(found, "file does not exist in archive");
        }
        if let Some(root) = dest {
            for e in m.tree_entries.iter().filter(|e| e.kind == "dir") {
                fs::create_dir_all(root.join(&e.path))?;
            }
            for e in m.tree_entries.iter().filter(|e| e.kind == "symlink") {
                let target = e.target.as_deref().unwrap();
                let dst = root.join(&e.path);
                fs::create_dir_all(parent(&dst))?;
                #[cfg(unix)]
                std::os::unix::fs::symlink(target, &dst)?;
                #[cfg(not(unix))]
                bail!("restoring symlinks on this platform is unsupported: {target}");
            }
            // A case-folding or normalization-sensitive filesystem can merge distinct directory names.
            let actual: BTreeSet<_> = WalkDir::new(root)
                .min_depth(1)
                .follow_links(false)
                .into_iter()
                .map(|entry| {
                    let e = entry?;
                    utf8_path(e.path().strip_prefix(root)?)
                })
                .collect::<Result<_>>()?;
            ensure!(
                seen.iter()
                    .chain(occupied.keys())
                    .all(|name| actual.contains(name)),
                "host filesystem cannot represent every archive path exactly"
            );
            let mut dirs: Vec<_> = m.tree_entries.iter().filter(|e| e.kind == "dir").collect();
            dirs.sort_by_key(|e| std::cmp::Reverse(e.path.matches('/').count()));
            for e in dirs {
                set_mode(&root.join(&e.path), e.mode.unwrap())?;
            }
        }
        self.file.rewind()?;
        self.stats.sha256 = hash_reader(&mut self.file)?.0;
        self.stats.verified = true;
        Ok(self.stats)
    }
}
fn check_segment(
    file: &mut File,
    start: u64,
    total: u64,
    offset: u64,
    length: u64,
    hash: &str,
) -> Result<()> {
    ensure!(
        offset.checked_add(length).is_some_and(|n| n <= total),
        "invalid archive segment"
    );
    ensure!(
        hash_region(file, start + offset, length)? == hash,
        "archive segment checksum mismatch"
    );
    file.seek(SeekFrom::Start(start + offset))?;
    Ok(())
}
pub fn verify(path: &Path) -> Result<Stats> {
    Archive::open(path)?.process(None, None)
}
pub fn restore(path: &Path, dest: &Path) -> Result<Stats> {
    ensure!(
        dest.symlink_metadata().is_err(),
        "destination already exists"
    );
    fs::create_dir_all(parent(dest))?;
    let staging = tempfile::tempdir_in(parent(dest))?;
    let stats = Archive::open(path)?.process(Some(staging.path()), None)?;
    publish_dir(staging.path(), dest)?;
    Ok(stats)
}
pub fn extract(path: &Path, member: &str, out: &Path) -> Result<()> {
    local_name(member)?;
    write_new(out, |f| {
        Archive::open(path)?.process(None, Some((member, f)))?;
        Ok(())
    })
}
