use serde_json::Value;
use std::{fs, process::Command};
use tempfile::tempdir;

#[test]
fn counts_selected_text_and_reports_a_zero_text_baseline() {
    let root = tempdir().unwrap();
    let measure = |args: &[&str]| {
        let output = Command::new(env!("CARGO_BIN_EXE_smavgs"))
            .arg("scan")
            .arg(root.path())
            .arg("--json")
            .args(args)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        serde_json::from_slice::<Value>(&output.stdout).unwrap()
    };
    fs::write(root.path().join("binary"), [0, 255, 0]).unwrap();
    let only_binary = measure(&[]);
    let counts = &only_binary["reading"]["payload_tokens"];
    assert_eq!(counts["before"], 0);
    assert!(counts["percent_saved"].is_null());
    assert!(
        only_binary["storage_bytes"]["percent_saved"]
            .as_f64()
            .unwrap()
            < 0.0
    );
    fs::write(root.path().join("note.txt"), "hello world").unwrap();
    let scanned = measure(&["--expand", "note.txt"]);
    let reading = &scanned["reading"];
    assert_eq!(reading["counted_text_files"], 1);
    assert_eq!(reading["payload_tokens"]["before"], 2);
    assert_eq!(reading["expansion_tokens"], 2);
    assert_eq!(reading["expansion"]["text"], "hello world");
    assert_eq!(
        reading["payload_tokens"]["after"].as_u64().unwrap(),
        reading["brief_tokens"].as_u64().unwrap() + 2
    );
    let missing = Command::new(env!("CARGO_BIN_EXE_smavgs"))
        .arg("scan")
        .arg(root.path())
        .args(["--json", "--expand", "missing"])
        .output()
        .unwrap();
    assert!(!missing.status.success() && missing.stdout.is_empty());
}
