//! A first run on the published history or on a user's own directory.
use anyhow::{ensure, Context, Result};
use smavgs::{archive, common::hash_reader};
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[derive(PartialEq)]
enum Entry {
    Directory,
    File(String, u64),
    Link(PathBuf),
}

fn contents(root: &Path) -> Result<BTreeMap<PathBuf, Entry>> {
    let mut files = BTreeMap::new();
    for item in WalkDir::new(root).min_depth(1) {
        let item = item?;
        let path = item.path();
        let entry = if item.file_type().is_symlink() {
            Entry::Link(fs::read_link(path)?)
        } else if item.file_type().is_dir() {
            Entry::Directory
        } else {
            let (digest, size) = hash_reader(&mut File::open(path)?)?;
            Entry::File(digest, size)
        };
        files.insert(path.strip_prefix(root)?.to_owned(), entry);
    }
    Ok(files)
}

pub fn run(source: Option<PathBuf>) -> Result<()> {
    let source = match source {
        Some(path) => path,
        None => std::env::current_exe()?
            .canonicalize()?
            .parent()
            .context("cannot locate the distribution folder")?
            .join("examples/super-ii-history"),
    };
    ensure!(source.is_dir(), "choose a folder with 'smavgs try PATH', or extract the complete download for the included Super ii history");
    let scratch = tempfile::tempdir()?;
    let output = scratch.path().join("verified.smavg");
    let restored = scratch.path().join("restored");
    archive::pack(&source, &output)?;
    let report = archive::verify(&output)?;
    archive::restore(&output, &restored)?;
    ensure!(
        contents(&source)? == contents(&restored)?,
        "source and restored contents differ"
    );
    println!("Folder: {}", source.display());
    println!(
        "Original: {} bytes\nArchive:  {} bytes",
        report.logical_bytes, report.archive_bytes
    );
    if report.logical_bytes > 0 {
        let ratio = report.logical_bytes as f64 / report.archive_bytes as f64;
        let saved = 100.0 * (1.0 - 1.0 / ratio);
        if saved >= 0.0 {
            println!("Storage: {ratio:.2}x compression, {saved:.2}% saved.");
        } else {
            println!("Storage: archive is {:.2}% larger on this folder.", -saved);
        }
    } else {
        println!("Storage: an empty input has no savings percentage.");
    }
    println!(
        "Verified: {} regular files restored byte for byte. Paths and link targets match.",
        report.files
    );
    println!("Trial complete. Temporary archive and restored copy are removed on exit.");
    Ok(())
}
