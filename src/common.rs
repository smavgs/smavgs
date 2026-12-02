use anyhow::{bail, ensure, Context, Result};
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Component, Path, PathBuf};
use tempfile::NamedTempFile;

pub fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut output = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        write!(output, "{b:02x}").expect("writing to a String");
    }
    output
}
pub fn digest(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}

pub fn hash_reader(input: &mut impl Read) -> Result<(String, u64)> {
    let mut hasher = Sha256::new();
    let read = io::copy(input, &mut hasher)?;
    Ok((hex(&hasher.finalize()), read))
}

pub fn hash_region(file: &mut File, pos: u64, len: u64) -> Result<String> {
    file.seek(SeekFrom::Start(pos))?;
    let (hash, n) = hash_reader(&mut file.take(len))?;
    ensure!(n == len, "truncated archive region");
    Ok(hash)
}

pub fn bounded(reader: impl Read, limit: u64) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    reader
        .take(limit.checked_add(1).context("size overflow")?)
        .read_to_end(&mut bytes)?;
    ensure!(
        bytes.len() as u64 <= limit,
        "input exceeds the {} byte limit",
        limit
    );
    Ok(bytes)
}

pub fn local_name(name: &str) -> Result<&Path> {
    ensure!(
        !name.is_empty() && !name.contains(['\0', '\\']) && !name.starts_with('/'),
        "invalid relative path"
    );
    for part in name.split('/') {
        ensure!(
            !matches!(part, "" | "." | "..") && !part.contains(':'),
            "invalid path component in {name:?}"
        );
    }
    let path = Path::new(name);
    ensure!(
        path.components().all(|c| matches!(c, Component::Normal(_))),
        "invalid relative path"
    );
    Ok(path)
}

pub fn safe_link(name: &str, target: &str) -> Result<()> {
    ensure!(
        !target.is_empty() && !target.starts_with('/') && !target.contains(['\0', '\\', ':']),
        "unsafe symlink at {name}"
    );
    let mut depth = name.split('/').count() - 1;
    for part in target.split('/') {
        match part {
            "." | "" => (),
            ".." if depth == 0 => bail!("symlink escapes the source at {name}"),
            ".." => depth -= 1,
            _ => depth += 1,
        }
    }
    Ok(())
}

pub fn parent(path: &Path) -> &Path {
    path.parent()
        .filter(|v| !v.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
}

pub fn write_new(path: &Path, write: impl FnOnce(&mut File) -> Result<()>) -> Result<()> {
    let dir = parent(path);
    fs::create_dir_all(dir)?;
    let mut tmp = NamedTempFile::new_in(dir)?;
    write(tmp.as_file_mut())?;
    tmp.as_file_mut().flush()?;
    tmp.as_file().sync_all()?;
    tmp.persist_noclobber(path)
        .with_context(|| format!("cannot create {}", path.display()))?;
    Ok(())
}

// All state published by the library is complete before it becomes visible.
pub fn publish_dir(source: &Path, dest: &Path) -> Result<()> {
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        use rustix::fs::{renameat_with, RenameFlags, CWD};
        renameat_with(CWD, source, CWD, dest, RenameFlags::NOREPLACE)?;
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        ensure!(dest.symlink_metadata().is_err(), "destination exists");
        fs::rename(source, dest)?;
    }
    Ok(())
}

pub fn utf8_path(path: &Path) -> Result<String> {
    let text = path
        .to_str()
        .context("non-UTF-8 path cannot be represented in this format")?;
    let normalized = if cfg!(windows) {
        text.replace('\\', "/")
    } else {
        text.to_owned()
    };
    local_name(&normalized)?;
    Ok(normalized)
}

pub fn confined(root: &Path, relative: &str) -> Result<PathBuf> {
    let root = root.canonicalize()?;
    let candidate = root.join(local_name(relative)?).canonicalize()?;
    ensure!(
        candidate.starts_with(&root),
        "path leaves the selected root"
    );
    Ok(candidate)
}
