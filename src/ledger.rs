use anyhow::Result;
use fs2::FileExt;
use serde_json::{json, Value};
use std::{
    fs::OpenOptions,
    io::{BufRead, BufReader, Write},
    path::Path,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
/// Record payload lengths only; receiver arguments and results never enter the ledger.
pub fn record(
    path: &Path,
    method: &str,
    ok: bool,
    elapsed: Duration,
    request: &Value,
    result: Option<&Value>,
) -> Result<()> {
    let event = json!({"v":1,"method":method,"ok":ok,"unix_ms":SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis(),
        "elapsed_us":elapsed.as_micros(),"request_json_bytes":serde_json::to_vec(request)?.len(),"result_json_bytes":result.map(serde_json::to_vec).transpose()?.map(|b|b.len())});
    append(path, &event)
}
pub fn wire(path: &Path, transport: &str, ok: bool, input: usize, output: usize) -> Result<()> {
    append(
        path,
        &json!({"v":1,"kind":"wire","transport":transport,"ok":ok,"request_body_bytes":input,"response_body_bytes":output}),
    )
}
fn append(path: &Path, event: &Value) -> Result<()> {
    std::fs::create_dir_all(crate::common::parent(path))?;
    let mut f = OpenOptions::new().append(true).create(true).open(path)?;
    FileExt::lock_exclusive(&f)?;
    let mut data = serde_json::to_vec(event)?;
    data.push(b'\n');
    f.write_all(&data)?;
    f.sync_data()?;
    Ok(())
}
pub fn summarize(path: &Path) -> Result<Value> {
    let f = std::fs::File::open(path)?;
    FileExt::lock_shared(&f)?;
    let (mut success, mut failed, mut input, mut output) = (0u64, 0u64, 0u64, 0u64);
    let (mut wire_in, mut wire_out, mut wire_ok, mut wire_fail) = (0u64, 0u64, 0u64, 0u64);
    for line in BufReader::new(&f).lines() {
        let v: Value = serde_json::from_str(&line?)?;
        anyhow::ensure!(v["v"] == 1 && v["ok"].is_boolean(), "invalid ledger row");
        if v["kind"] == "wire" {
            if v["ok"] == true {
                wire_ok += 1;
                wire_in += v["request_body_bytes"].as_u64().unwrap_or(0);
                wire_out += v["response_body_bytes"].as_u64().unwrap_or(0);
            } else {
                wire_fail += 1;
            }
            continue;
        }
        if v["ok"] == true {
            success += 1;
            input += v["request_json_bytes"].as_u64().unwrap_or(0);
            output += v["result_json_bytes"].as_u64().unwrap_or(0)
        } else {
            failed += 1
        }
    }
    Ok(
        json!({"successful_calls":success,"failed_calls":failed,"successful_request_json_bytes":input,"successful_result_json_bytes":output,"wire":{"successful_responses":wire_ok,"failed_responses":wire_fail,"successful_request_body_bytes":wire_in,"successful_response_body_bytes":wire_out}}),
    )
}
