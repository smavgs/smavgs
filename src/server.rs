use crate::{
    archive,
    common::{confined, hex},
    context::{read_verified, Index},
    contract::Contract,
    CREDIT,
};
use anyhow::{ensure, Context, Result};
use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    io::{BufRead, Write},
    path::{Path, PathBuf},
    time::Instant,
};

pub const FRAME: usize = 8 * 1024 * 1024;
pub struct Server {
    receiver: crate::worker::Receiver,
    pub root: PathBuf,
    pub index: Index,
    pub module: Option<Contract>,
    pub full: bool,
    pub ledger: Option<PathBuf>,
}
fn obj(props: Value, req: &[&str]) -> Value {
    json!({"type":"object","properties":props,"required":req,"additionalProperties":false})
}
fn tool(name: &str, desc: &str, schema: Value) -> Value {
    json!({"name":name,"description":desc,"inputSchema":schema})
}
fn receiver_id(name: &str) -> String {
    format!(
        "receiver_{}_{}",
        name.replace('.', "_")
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
            .take(38)
            .collect::<String>(),
        &hex(&Sha256::digest(name.as_bytes()))[..12]
    )
}
fn field<'a>(v: &'a Value, k: &str) -> Result<&'a str> {
    v[k].as_str()
        .with_context(|| format!("{k} must be a string"))
}
pub fn rpc_error(id: &Value, code: i32, message: &str) -> Value {
    json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":message}})
}

impl Server {
    pub fn new(
        root: &Path,
        manifest: Option<&Path>,
        full: bool,
        ledger: Option<PathBuf>,
    ) -> Result<Self> {
        let root = root.canonicalize()?;
        let index = Index::scan(&root)?;
        let module = manifest.map(Contract::load).transpose()?;
        Ok(Self {
            receiver: Default::default(),
            root,
            index,
            module,
            full,
            ledger,
        })
    }
    pub fn catalog(&self) -> Value {
        let names: Vec<_> = self
            .module
            .iter()
            .flat_map(|m| m.surface.methods.iter().map(|s| s.name.as_str()))
            .collect();
        json!({"methods":names,"contract_sha256":self.module.as_ref().map(|m|m.sha256.as_str())})
    }
    pub fn tools(&self) -> Vec<Value> {
        let s = json!({"type":"string"});
        let mut list = vec![
            tool(
                "smavgs_brief",
                "Read a bounded map of the selected folder.",
                obj(
                    json!({"budget":{"type":"integer","minimum":64,"maximum":8192}}),
                    &[],
                ),
            ),
            tool(
                "smavgs_scan",
                "Verify the selected folder and count its initial reading payload. Uses temporary disk space.",
                obj(json!({"budget":{"type":"integer","minimum":64,"maximum":8192}}), &[]),
            ),
            tool(
                "smavgs_search",
                "Find indexed paths by substring. Each result includes a source hash.",
                obj(
                    json!({"query":s,"limit":{"type":"integer","minimum":1,"maximum":100}}),
                    &["query"],
                ),
            ),
            tool(
                "smavgs_expand",
                "Read one indexed file, verified against its pinned SHA-256.",
                obj(json!({"path":s,"sha256":s}), &["path", "sha256"]),
            ),
            tool(
                "smavgs_verify",
                "Verify the complete contents of a local .smavg archive.",
                obj(json!({"path":s}), &["path"]),
            ),
        ];
        if let Some(m) = &self.module {
            if self.full {
                for entry in &m.surface.methods {
                    list.push(tool(
                        &receiver_id(&entry.name),
                        &entry.description,
                        entry.input_schema.clone(),
                    ));
                }
            } else {
                list.extend([
                    tool(
                        "smavgs_catalog",
                        "List callable names and the contract hash.",
                        obj(json!({}), &[]),
                    ),
                    tool(
                        "smavgs_describe",
                        "Retrieve the full input and return schema for one method.",
                        obj(json!({"method":s}), &["method"]),
                    ),
                    tool(
                        "smavgs_call",
                        "Invoke one explicitly exposed method with named arguments.",
                        obj(
                            json!({"method":s,"arguments":{"type":"object"}}),
                            &["method", "arguments"],
                        ),
                    ),
                ]);
            }
        }
        list
    }
    pub fn call(&self, name: &str, a: &Value) -> Result<Value> {
        ensure!(a.is_object(), "arguments must be an object");
        match name {
            "smavgs_brief" => {
                let b = integer(a, "budget", 256, 64, 8192)?;
                Ok(serde_json::to_value(self.index.brief(b)?)?)
            }
            "smavgs_scan" => {
                let budget = integer(a, "budget", 140, 64, 8192)?;
                Ok(serde_json::to_value(crate::scan::measure(
                    &self.root, budget, None,
                )?)?)
            }
            "smavgs_search" => {
                let query = field(a, "query")?.to_lowercase();
                let limit = integer(a, "limit", 20, 1, 100)? as usize;
                let hits: Vec<_> = self
                    .index
                    .files
                    .iter()
                    .filter(|f| f.path.to_lowercase().contains(&query))
                    .take(limit)
                    .collect();
                Ok(json!({"files":hits}))
            }
            "smavgs_expand" => {
                let item = self.index.get(field(a, "path")?)?;
                ensure!(
                    field(a, "sha256")? == item.sha256,
                    "requested digest differs from index"
                );
                ensure!(
                    item.bytes <= 1024 * 1024,
                    "MCP expansion limit is 1 MiB; use CLI expand for larger files"
                );
                let mut data = Vec::new();
                read_verified(&self.root, item, &mut data)?;
                let (encoding, content) = match std::str::from_utf8(&data) {
                    Ok(s) if !s.contains('\0') => ("utf-8", s.to_owned()),
                    _ => ("base64", STANDARD.encode(&data)),
                };
                Ok(
                    json!({"path":item.path,"sha256":item.sha256,"bytes":item.bytes,"encoding":encoding,"content":content}),
                )
            }
            "smavgs_verify" => Ok(serde_json::to_value(archive::verify(&confined(
                &self.root,
                field(a, "path")?,
            )?)?)?),
            _ => {
                let m = self.module.as_ref().context("no module is registered")?;
                if self.full {
                    let e = m
                        .surface
                        .methods
                        .iter()
                        .find(|x| receiver_id(&x.name) == name)
                        .context("unknown tool")?;
                    return self.receiver.invoke(m, &self.root, &e.name, a);
                }
                match name {
                    "smavgs_catalog" => Ok(self.catalog()),
                    "smavgs_describe" => Ok(serde_json::to_value(m.method(field(a, "method")?)?)?),
                    "smavgs_call" => self.receiver.invoke(
                        m,
                        &self.root,
                        field(a, "method")?,
                        a.get("arguments").context("missing arguments")?,
                    ),
                    _ => anyhow::bail!("unknown tool"),
                }
            }
        }
    }
    pub fn dispatch(&self, v: &Value, mcp: bool) -> Option<Value> {
        let id = &v["id"];
        let method = v["method"].as_str().unwrap_or("");
        if v["jsonrpc"] != "2.0" || method.is_empty() {
            return Some(rpc_error(id, -32600, "invalid JSON-RPC request"));
        }
        v.get("id")?;
        let p = &v["params"];
        let now = Instant::now();
        let measured = if mcp && method == "tools/call" {
            p["name"].as_str()
        } else if !mcp && method == "call" {
            p["method"].as_str()
        } else {
            None
        };
        let answer: Result<Value> = (|| {
            if mcp {
                match method {
                    "initialize" => {
                        let requested = p["protocolVersion"].as_str().unwrap_or("");
                        let version = match requested {
                            "2024-11-05" | "2025-03-26" | "2025-06-18" | "2025-11-25" => requested,
                            _ => "2025-11-25",
                        };
                        Ok(
                            json!({"protocolVersion":version,"capabilities":{"tools":{}},"serverInfo":{"name":"smavgs","version":env!("CARGO_PKG_VERSION"),"title":CREDIT,"websiteUrl":"https://www.superii.site"},"instructions":"Use smavgs_brief and smavgs_search first. Expand selected files by SHA-256."}),
                        )
                    }
                    "ping" => Ok(json!({})),
                    "tools/list" => Ok(json!({"tools":self.tools()})),
                    "tools/call" => {
                        let name = field(p, "name")?;
                        let empty = json!({});
                        let args = p.get("arguments").unwrap_or(&empty);
                        let value = self.call(name, args)?;
                        let txt = serde_json::to_string(&value)?;
                        Ok(json!({"content":[{"type":"text","text":txt}],"isError":false}))
                    }
                    _ => anyhow::bail!("unknown RPC method"),
                }
            } else {
                match method {
                    "smavgs" => Ok(self.catalog()),
                    "contract" => {
                        let m = self.module.as_ref().context("no module registered")?;
                        Ok(serde_json::to_value(m)?)
                    }
                    "call" => {
                        let m = self.module.as_ref().context("no module registered")?;
                        self.receiver
                            .invoke(m, &self.root, field(p, "method")?, &p["arguments"])
                    }
                    _ => anyhow::bail!("unknown RPC method"),
                }
            }
        })();
        if let (Some(path), Some(name)) = (&self.ledger, measured) {
            if let Err(e) = crate::ledger::record(
                path,
                name,
                answer.is_ok(),
                now.elapsed(),
                v,
                answer.as_ref().ok(),
            ) {
                return Some(rpc_error(
                    id,
                    -32603,
                    &format!("could not record call: {e}"),
                ));
            }
        }
        let response = match answer {
            Ok(r) => json!({"jsonrpc":"2.0","id":id,"result":r}),
            Err(e) if e.to_string() == "unknown RPC method" => {
                rpc_error(id, -32601, &e.to_string())
            }
            Err(e) if mcp && method == "tools/call" => {
                json!({"jsonrpc":"2.0","id":id,"result":{"content":[{"type":"text","text":e.to_string()}],"isError":true}})
            }
            Err(e) => rpc_error(id, -32602, &e.to_string()),
        };
        Some(response)
    }
}
fn integer(a: &Value, k: &str, default: u64, min: u64, max: u64) -> Result<u64> {
    let n = match a.get(k) {
        Some(v) => v
            .as_u64()
            .with_context(|| format!("{k} must be an integer"))?,
        None => default,
    };
    ensure!(
        (min..=max).contains(&n),
        "{k} must be between {min} and {max}"
    );
    Ok(n)
}
pub fn stdio(server: &Server) -> Result<()> {
    let stdin = std::io::stdin();
    let mut input = stdin.lock();
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    loop {
        let mut line = Vec::new();
        let mut limited = std::io::Read::take(&mut input, FRAME as u64 + 1);
        if limited.read_until(b'\n', &mut line)? == 0 {
            break;
        }
        ensure!(line.len() <= FRAME, "request exceeds frame limit");
        let reply = match serde_json::from_slice(&line) {
            Ok(v) => server.dispatch(&v, true),
            Err(_) => Some(rpc_error(&Value::Null, -32700, "invalid JSON")),
        };
        if let Some(v) = reply {
            serde_json::to_writer(&mut out, &v)?;
            out.write_all(b"\n")?;
            out.flush()?;
        }
    }
    Ok(())
}
