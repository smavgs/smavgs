use crate::common::{bounded, digest, hex, local_name};
use anyhow::{bail, ensure, Context, Result};
use flate2::{read::ZlibDecoder, write::ZlibEncoder, Compression};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::io::{Read, Write};
use xz2::{read::XzDecoder, write::XzEncoder};

pub const INDEX_LIMIT: u64 = 64 * 1024 * 1024;
pub const CHUNK_LIMIT: u64 = 256 * 1024 * 1024;
const H_MAGIC: &[u8; 8] = b"SMHSTV4\n";
pub const V4: &str = "history_pack_v4_merkle_lzma";

pub fn zlib(bytes: &[u8]) -> Result<Vec<u8>> {
    let mut out = ZlibEncoder::new(Vec::new(), Compression::best());
    out.write_all(bytes)?;
    Ok(out.finish()?)
}
pub fn unzip(bytes: &[u8], max: u64) -> Result<Vec<u8>> {
    bounded(ZlibDecoder::new(bytes), max)
}
fn latin(bytes: &[u8]) -> String {
    bytes.iter().copied().map(char::from).collect()
}
fn bytes(s: &Value) -> Result<Vec<u8>> {
    s.as_str()
        .context("expected byte string")?
        .chars()
        .map(|c| u8::try_from(c as u32).context("invalid byte string"))
        .collect()
}
fn array(v: &Value) -> Result<&Vec<Value>> {
    v.as_array().context("expected array")
}
fn string(v: &Value) -> Result<&str> {
    v.as_str().context("expected string")
}
fn number(v: &Value) -> Result<usize> {
    usize::try_from(v.as_u64().context("expected non-negative integer")?)
        .context("integer overflow")
}

fn root_update(h: &mut Sha256, name: &str, data: &[u8]) {
    h.update((name.len() as u32).to_le_bytes());
    h.update(name.as_bytes());
    h.update((data.len() as u64).to_le_bytes());
    h.update(Sha256::digest(data));
}
// Match Python bytes.splitlines(keepends=True), including standalone carriage returns.
fn lines(data: &[u8]) -> Vec<&[u8]> {
    let (mut start, mut i) = (0, 0);
    let mut out = Vec::new();
    while i < data.len() {
        let b = data[i];
        i += 1;
        if b == b'\r' && data.get(i) == Some(&b'\n') {
            i += 1;
        }
        if b == b'\n' || b == b'\r' {
            out.push(&data[start..i]);
            start = i;
        }
    }
    if start < i {
        out.push(&data[start..i]);
    }
    out
}
fn delta(old: &[u8], new: &[u8]) -> Value {
    let a = lines(old);
    let b = lines(new);
    let prefix = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let suffix = a[prefix..]
        .iter()
        .rev()
        .zip(b[prefix..].iter().rev())
        .take_while(|(x, y)| x == y)
        .count();
    let mut ops = Vec::new();
    if prefix > 0 {
        ops.push(json!(["=", 0, prefix]));
    }
    if prefix + suffix < b.len() {
        ops.push(json!(["+", latin(&b[prefix..b.len() - suffix].concat())]));
    }
    if suffix > 0 {
        ops.push(json!(["=", a.len() - suffix, a.len()]));
    }
    Value::Array(ops)
}
fn patch(old: &[u8], ops: &Value, limit: usize) -> Result<Vec<u8>> {
    let source = lines(old);
    let mut out = Vec::new();
    for op in array(ops)? {
        let parts = array(op)?;
        match parts.as_slice() {
            [kind, start, end] if kind == "=" => {
                for part in source
                    .get(number(start)?..number(end)?)
                    .context("invalid line span")?
                {
                    ensure!(
                        part.len() <= limit.saturating_sub(out.len()),
                        "decoded size exceeds limit"
                    );
                    out.extend_from_slice(part);
                }
            }
            [kind, text] if kind == "+" => {
                let data = bytes(text)?;
                ensure!(
                    data.len() <= limit.saturating_sub(out.len()),
                    "decoded size exceeds limit"
                );
                out.extend_from_slice(&data);
            }
            _ => bail!("invalid delta operation"),
        }
    }
    Ok(out)
}

fn xz_json(value: &Value) -> Result<Vec<u8>> {
    let raw = serde_json::to_string(value)?;
    let mut bytes = Vec::with_capacity(raw.len());
    // The legacy format uses a Latin-1 JSON transport for byte strings.
    for ch in raw.chars() {
        if (ch as u32) <= 255 {
            bytes.push(ch as u8);
        } else {
            for unit in ch.encode_utf16(&mut [0; 2]) {
                write!(&mut bytes, "\\u{unit:04x}")?;
            }
        }
    }
    let mut packed = XzEncoder::new(Vec::new(), 6);
    packed.write_all(&bytes)?;
    Ok(packed.finish()?)
}
fn xz_read(data: &[u8]) -> Result<Value> {
    let unpacked = bounded(XzDecoder::new(data), CHUNK_LIMIT)?;
    Ok(serde_json::from_str(&latin(&unpacked))?)
}

pub fn encode(members: &[(String, Vec<u8>)]) -> Result<Vec<u8>> {
    let mut chunks = Vec::new();
    let mut region = Vec::new();
    let logical: usize = members.iter().map(|(_, d)| d.len()).sum();
    for (ix, group) in members.chunks(32).enumerate() {
        let mut entries = Vec::new();
        let mut root = Sha256::new();
        let mut previous: Option<&[u8]> = None;
        let mut names = Vec::new();
        let mut size = 0;
        for (name, data) in group {
            let entry = match previous {
                None => json!(["b", latin(data)]),
                Some(p) => json!(["d", delta(p, data)]),
            };
            entries.push(entry);
            root_update(&mut root, name, data);
            size += data.len();
            names.push(name);
            previous = Some(data);
        }
        let packed = xz_json(&json!({"v":4,"chunk_index":ix,"entries":entries}))?;
        chunks.push(json!({"index":ix,"offset":region.len(),"length":packed.len(),"sha256":digest(&packed),
            "root":hex(&root.finalize()),"file_count":names.len(),"logical_bytes":size,
            "first_path":names[0],"last_path":names[names.len()-1],"members":names,"groups":vec![".";group.len()]}));
        region.extend(packed);
    }
    let first = &members.first().context("empty family")?.0;
    let last = &members.last().unwrap().0;
    let index = zlib(&serde_json::to_vec(
        &json!({"format":"smavg-history-pack","version":4,"checkpoint_interval":32,
        "verification":"chunk-merkle-root","groups":[{"name":".","file_count":members.len(),"first_path":first,"last_path":last}],
        "chunks":chunks,"file_count":members.len(),"logical_bytes":logical}),
    )?)?;
    let mut result = H_MAGIC.to_vec();
    result.extend((index.len() as u64).to_le_bytes());
    result.extend((region.len() as u64).to_le_bytes());
    result.extend(Sha256::digest(&index));
    result.extend(index);
    result.extend(region);
    Ok(result)
}

fn old_entry(entry: &Value, previous: Option<&[u8]>, v1: bool) -> Result<(String, Vec<u8>)> {
    let a = array(entry)?;
    ensure!(a.len() == if v1 { 3 } else { 5 }, "invalid history member");
    let name = string(&a[1])?;
    local_name(name)?;
    let limit = if v1 {
        CHUNK_LIMIT as usize
    } else {
        number(&a[3])?.min(CHUNK_LIMIT as usize)
    };
    let part = a.last().unwrap();
    let data = match string(&a[0])? {
        "base" => bytes(part)?,
        "delta" => patch(previous.context("delta missing base")?, part, limit)?,
        _ => bail!("unknown history entry"),
    };
    if !v1 {
        ensure!(
            data.len() == number(&a[3])? && digest(&data) == string(&a[2])?,
            "history member hash or length differs"
        );
    }
    Ok((name.to_string(), data))
}

pub fn decode<R: Read>(
    mut source: R,
    length: u64,
    codec: &str,
    mut visit: impl FnMut(&str, &[u8]) -> Result<()>,
) -> Result<()> {
    if codec == "history_pack_v2_lzma" {
        let packed = bounded(source, CHUNK_LIMIT)?;
        let doc = xz_read(&packed)?;
        let v = number(&doc["v"])?;
        ensure!([1, 2].contains(&v), "unknown history version");
        for group in array(&doc["groups"])? {
            let mut previous = None;
            for entry in array(&group["files"])? {
                let (name, data) = old_entry(entry, previous.as_deref(), v == 1)?;
                visit(&name, &data)?;
                previous = Some(data);
            }
        }
        return Ok(());
    }
    let version = match codec {
        "history_pack_v3_chunked_lzma" => 3,
        V4 => 4,
        _ => bail!("unsupported history codec {codec}"),
    };
    let mut header = [0u8; 56];
    source.read_exact(&mut header)?;
    ensure!(
        &header[..8] == if version == 4 { H_MAGIC } else { b"SMHSTV3\n" },
        "wrong history magic"
    );
    let index_len = u64::from_le_bytes(header[8..16].try_into()?);
    let region_len = u64::from_le_bytes(header[16..24].try_into()?);
    ensure!(
        index_len <= INDEX_LIMIT
            && index_len
                .checked_add(region_len)
                .and_then(|s| s.checked_add(56))
                == Some(length),
        "bad history length"
    );
    let idx = bounded((&mut source).take(index_len), INDEX_LIMIT)?;
    ensure!(
        idx.len() as u64 == index_len && Sha256::digest(&idx)[..] == header[24..],
        "history index hash mismatch"
    );
    let doc: Value = serde_json::from_slice(&unzip(&idx, INDEX_LIMIT)?)?;
    ensure!(
        doc["format"] == "smavg-history-pack" && doc["version"] == version,
        "invalid history index"
    );
    let (mut pos, mut files, mut total) = (0usize, 0usize, 0usize);
    for (ix, chunk) in array(&doc["chunks"])?.iter().enumerate() {
        let size = number(&chunk["length"])?;
        ensure!(
            number(&chunk["index"])? == ix
                && number(&chunk["offset"])? == pos
                && size as u64 <= CHUNK_LIMIT,
            "invalid history chunk location"
        );
        pos = pos.checked_add(size).context("history position overflow")?;
        let raw = bounded((&mut source).take(size as u64), CHUNK_LIMIT)?;
        ensure!(
            raw.len() == size && digest(&raw) == string(&chunk["sha256"])?,
            "chunk checksum differs"
        );
        let data = xz_read(&raw)?;
        ensure!(
            data["v"] == version && number(&data["chunk_index"])? == ix,
            "invalid chunk header"
        );
        let names = array(&chunk["members"])?;
        let entries = array(&data[if version == 4 { "entries" } else { "files" }])?;
        ensure!(
            names.len() == entries.len() && number(&chunk["file_count"])? == entries.len(),
            "chunk member count differs"
        );
        let mut root = Sha256::new();
        let mut logical = 0usize;
        let mut old: Option<Vec<u8>> = None;
        let mut by_group = BTreeMap::<String, Vec<u8>>::new();
        for (i, e) in entries.iter().enumerate() {
            let member = &names[i];
            let name = member
                .as_str()
                .or_else(|| member.get("path")?.as_str())
                .context("missing member path")?;
            local_name(name)?;
            if version == 4 {
                let key = string(&chunk["groups"][i])?;
                let payload = match array(e)?.as_slice() {
                    [k, p] if k == "b" => bytes(p)?,
                    [k, p] if k == "d" => patch(
                        by_group.get(key).context("delta missing base")?,
                        p,
                        number(&chunk["logical_bytes"])?
                            .saturating_sub(logical)
                            .min(CHUNK_LIMIT as usize),
                    )?,
                    _ => bail!("invalid v4 entry"),
                };
                root_update(&mut root, name, &payload);
                logical = logical
                    .checked_add(payload.len())
                    .context("size overflow")?;
                visit(name, &payload)?;
                by_group.insert(key.to_owned(), payload);
            } else {
                let (exact, payload) = old_entry(e, old.as_deref(), false)?;
                ensure!(exact == name, "path differs from index");
                logical = logical
                    .checked_add(payload.len())
                    .context("size overflow")?;
                visit(name, &payload)?;
                old = Some(payload);
            }
        }
        if version == 4 {
            ensure!(
                hex(&root.finalize()) == string(&chunk["root"])?,
                "history chunk root differs"
            );
        }
        ensure!(
            logical == number(&chunk["logical_bytes"])?,
            "chunk logical size differs"
        );
        files += entries.len();
        total = total.checked_add(logical).context("size overflow")?;
    }
    ensure!(
        pos as u64 == region_len
            && files == number(&doc["file_count"])?
            && total == number(&doc["logical_bytes"])?,
        "history totals differ"
    );
    Ok(())
}
