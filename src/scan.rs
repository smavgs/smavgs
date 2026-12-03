//! Verify an archive and measure the actual plain-text reading payload on the same snapshot.
use crate::{
    archive, bundled_python,
    context::{read_verified, Index},
    trial,
};
use anyhow::{ensure, Context, Result};
use serde::Serialize;
use std::{path::Path, process::Command};

#[derive(Serialize)]
pub struct Comparison {
    before: u64,
    after: u64,
    ratio: Option<f64>,
    percent_saved: Option<f64>,
}

impl Comparison {
    fn new(before: u64, after: u64) -> Self {
        Self {
            before,
            after,
            ratio: (before > 0 && after > 0).then(|| before as f64 / after as f64),
            percent_saved: (before > 0).then(|| 100.0 * (1.0 - after as f64 / before as f64)),
        }
    }
    fn print(&self, name: &str) {
        print!("{name}: {} → {}", self.before, self.after);
        match (self.ratio, self.percent_saved) {
            (Some(ratio), Some(pct)) if pct >= 0.0 => println!(" ({ratio:.2}x, {pct:.2}% saved)."),
            (_, Some(pct)) if pct < 0.0 => println!(" ({:.2}% larger).", -pct),
            _ => println!(" (no comparable reduction)."),
        }
    }
}

#[derive(Serialize)]
pub struct Expansion {
    path: String,
    sha256: String,
    text: String,
}

#[derive(Serialize)]
pub struct Reading {
    encoding: &'static str,
    indexed_files: usize,
    counted_text_files: usize,
    brief_tokens: u64,
    expansion_tokens: u64,
    payload_tokens: Comparison,
    brief: String,
    expansion: Option<Expansion>,
}

#[derive(Serialize)]
pub struct Receipt {
    schema: &'static str,
    archive: archive::Stats,
    storage_bytes: Comparison,
    original_smavg_verified: bool,
    reading: Reading,
}

impl Receipt {
    pub fn print(&self) {
        self.storage_bytes.print("Storage bytes");
        println!(
            "Verified: {} regular files restored byte for byte. Paths and link targets match.",
            self.archive.files
        );
        if self.original_smavg_verified {
            println!("Original Smavg independently verified the archive.");
        } else {
            println!("Original verifier unavailable in this source-only build.");
        }
        self.reading
            .payload_tokens
            .print("Reading payload tokens (cl100k_base)");
        println!(
            "Counted {} text files. Brief: {} tokens. Exact expansion: {} tokens.",
            self.reading.counted_text_files,
            self.reading.brief_tokens,
            self.reading.expansion_tokens
        );
        println!("{}", self.reading.brief);
        if let Some(expanded) = &self.reading.expansion {
            println!("{}  {}\n{}", expanded.path, expanded.sha256, expanded.text);
        }
    }
}

pub fn measure(root: &Path, budget: u64, selected: Option<&str>) -> Result<Receipt> {
    ensure!(
        (64..=8192).contains(&budget),
        "choose a brief budget from 64 to 8192"
    );
    if let Some(path) = selected {
        crate::common::local_name(path)?;
    }
    let checked = trial::verify_folder(root)?;
    let restored = checked.scratch.path().join("restored");
    let original_smavg_verified = if let Some(python) = bundled_python() {
        let result = Command::new(python)
            .current_dir(checked.scratch.path())
            .env("HOME", checked.scratch.path())
            .args(["-I", "-B", "-m", "smavg.cli", "verify"])
            .arg(checked.scratch.path().join("verified.smavg"))
            .output()
            .context("running the original Smavg verifier")?;
        ensure!(
            result.status.success(),
            "original Smavg verification failed: {}",
            String::from_utf8_lossy(&result.stderr)
        );
        true
    } else {
        false
    };
    let index = Index::scan(&restored)?;
    if let Some(path) = selected {
        ensure!(
            index.get(path)?.text_tokens.is_some(),
            "expansion must be an indexed UTF-8 text file of at most 8 MiB"
        );
    }
    let brief = index.brief(budget)?;
    let encoder = tiktoken_rs::cl100k_base_singleton();
    let count = |s: &str| encoder.count_ordinary(s) as u64;
    let mut raw = 0;
    let mut expansion_tokens = 0;
    let mut expansion = None;
    for file in index.files.iter().filter(|f| f.text_tokens.is_some()) {
        let mut bytes = Vec::new();
        read_verified(&restored, file, &mut bytes)?;
        let text = String::from_utf8(bytes)?;
        let n = count(&text);
        raw += n;
        if selected == Some(file.path.as_str()) {
            expansion_tokens = n;
            expansion = Some(Expansion {
                path: file.path.clone(),
                sha256: file.sha256.clone(),
                text,
            });
        }
    }
    let brief_tokens = count(&brief.text);
    Ok(Receipt {
        schema: "smavgs-scan-v1",
        storage_bytes: Comparison::new(checked.stats.logical_bytes, checked.stats.archive_bytes),
        archive: checked.stats,
        original_smavg_verified,
        reading: Reading {
            encoding: "cl100k_base",
            indexed_files: index.files.len(),
            counted_text_files: brief.text_files_counted,
            brief_tokens,
            expansion_tokens,
            payload_tokens: Comparison::new(raw, brief_tokens + expansion_tokens),
            brief: brief.text,
            expansion,
        },
    })
}
