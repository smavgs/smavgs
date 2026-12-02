use crate::common::{
    bounded, confined, digest, hash_reader, hex, local_name, utf8_path, write_new,
};
use anyhow::{ensure, Context, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::Path;
use walkdir::WalkDir;

const TEXT_LIMIT: u64 = 8 * 1024 * 1024;
#[derive(Clone, Deserialize, Serialize)]
pub struct Item {
    pub path: String,
    pub bytes: u64,
    pub sha256: String,
    pub text_tokens: Option<u64>,
}
#[derive(Deserialize, Serialize)]
pub struct Index {
    pub format: String,
    pub version: u8,
    pub files: Vec<Item>,
    pub digest: String,
}
#[derive(Serialize)]
pub struct Brief {
    pub files: usize,
    pub logical_bytes: u64,
    pub distinct_file_bytes: u64,
    pub estimated_raw_text_tokens: u64,
    pub text_files_counted: usize,
    pub estimated_brief_tokens: u64,
    pub text: String,
    pub index_sha256: String,
}
pub fn estimate(s: &str) -> u64 {
    let (mut n, mut word) = (0, false);
    for c in s.chars() {
        let next = c.is_alphanumeric() || c == '_';
        if next && !word || !next && !c.is_whitespace() {
            n += 1;
        }
        word = next;
    }
    n
}
impl Index {
    pub fn scan(root: &Path) -> Result<Self> {
        let root = root.canonicalize()?;
        ensure!(root.is_dir(), "source must be a directory");
        let mut files = Vec::new();
        let walk = WalkDir::new(&root)
            .follow_links(false)
            .sort_by_file_name()
            .into_iter()
            .filter_entry(|entry| {
                entry.depth() == 0
                    || !(entry.file_type().is_dir()
                        && matches!(
                            entry.file_name().to_str(),
                            Some(".git" | ".smavgs" | "target" | "node_modules" | "__pycache__")
                        ))
            });
        for result in walk {
            let e = result?;
            if !e.file_type().is_file() {
                continue;
            }
            let name = utf8_path(e.path().strip_prefix(&root)?)?;
            let mut file = File::open(e.path())?;
            let (sha256, bytes, text_tokens) = if file.metadata()?.len() <= TEXT_LIMIT {
                let data = bounded(&mut file, TEXT_LIMIT)?;
                let tokens = std::str::from_utf8(&data)
                    .ok()
                    .filter(|s| !s.contains('\0'))
                    .map(estimate);
                (digest(&data), data.len() as u64, tokens)
            } else {
                let (sha, n) = hash_reader(&mut file)?;
                (sha, n, None)
            };
            files.push(Item {
                path: name,
                bytes,
                sha256,
                text_tokens,
            });
        }
        files.sort_by(|a, b| a.path.cmp(&b.path));
        let digest = digest(&serde_json::to_vec(&files)?);
        Ok(Self {
            format: "smavgs-index".into(),
            version: 1,
            files,
            digest,
        })
    }
    pub fn load(path: &Path) -> Result<Self> {
        let i: Self = serde_json::from_slice(&bounded(File::open(path)?, 64 * 1024 * 1024)?)?;
        ensure!(
            i.format == "smavgs-index"
                && i.version == 1
                && digest(&serde_json::to_vec(&i.files)?) == i.digest,
            "index integrity check failed"
        );
        let mut last = None;
        for file in &i.files {
            local_name(&file.path)?;
            ensure!(
                last.is_none_or(|s: &str| s < file.path.as_str()),
                "duplicate or unsorted index path"
            );
            last = Some(&file.path);
        }
        Ok(i)
    }
    pub fn save(&self, path: &Path) -> Result<()> {
        write_new(path, |f| {
            serde_json::to_writer(f, self)?;
            Ok(())
        })
    }
    pub fn get(&self, path: &str) -> Result<&Item> {
        local_name(path)?;
        self.files
            .binary_search_by(|i| i.path.as_str().cmp(path))
            .ok()
            .map(|i| &self.files[i])
            .context("path is absent from this index")
    }
    pub fn brief(&self, budget: u64) -> Result<Brief> {
        ensure!(
            budget >= 64,
            "brief budget must be at least 64 estimated tokens"
        );
        let raw = self.files.iter().filter_map(|i| i.text_tokens).sum();
        let bytes = self.files.iter().map(|i| i.bytes).sum();
        let mut hashes = BTreeSet::new();
        let mut unique = 0;
        let mut families = BTreeMap::<String, usize>::new();
        for f in &self.files {
            if hashes.insert(&f.sha256) {
                unique += f.bytes;
            }
            let group = Path::new(&f.path)
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or("(no extension)");
            *families.entry(group.into()).or_default() += 1;
        }
        let mut text = format!(
            "{} files, {} bytes. Search the index for a path, then expand with its SHA-256.\n",
            self.files.len(),
            bytes
        );
        let mut used = estimate(&text);
        let mut append = |s: String| {
            let size = estimate(&s);
            if used + size > budget {
                return false;
            }
            text.push_str(&s);
            used += size;
            true
        };
        for (name, count) in families {
            if !append(format!("{name}: {count} files\n")) {
                break;
            }
        }
        for f in &self.files {
            if !append(format!("{} ({} bytes)\n", f.path, f.bytes)) {
                break;
            }
        }
        Ok(Brief {
            files: self.files.len(),
            logical_bytes: bytes,
            distinct_file_bytes: unique,
            estimated_raw_text_tokens: raw,
            text_files_counted: self
                .files
                .iter()
                .filter(|i| i.text_tokens.is_some())
                .count(),
            estimated_brief_tokens: estimate(&text),
            text,
            index_sha256: self.digest.clone(),
        })
    }
}
pub fn read_verified(root: &Path, item: &Item, output: &mut impl Write) -> Result<()> {
    let mut input = File::open(confined(root, &item.path)?)?;
    let mut h = Sha256::new();
    let mut count = 0u64;
    let mut buf = [0u8; 65536];
    loop {
        let n = input.read(&mut buf)?;
        if n == 0 {
            break;
        }
        count += n as u64;
        ensure!(count <= item.bytes, "source size changed");
        h.update(&buf[..n]);
        output.write_all(&buf[..n])?;
    }
    ensure!(
        count == item.bytes && hex(&h.finalize()) == item.sha256,
        "source digest changed"
    );
    Ok(())
}
pub fn expand(index: &Index, root: &Path, path: &str, out: &Path) -> Result<Item> {
    let item = index.get(path)?;
    write_new(out, |f| read_verified(root, item, f))?;
    Ok(item.clone())
}
pub fn snapshot(root: &Path, relative: &str, max: u64) -> Result<(Vec<u8>, String)> {
    let bytes = bounded(File::open(confined(root, relative)?)?, max)?;
    let sha = digest(&bytes);
    Ok((bytes, sha))
}
pub fn write_brief(path: &Path, text: &str) -> Result<()> {
    write_new(path, |f| {
        io::copy(&mut text.as_bytes(), f)?;
        Ok(())
    })
}
