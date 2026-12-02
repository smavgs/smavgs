use crate::contract::{self, Contract};
use anyhow::{ensure, Context, Result};
use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::{json, Value};
use std::{
    io::{BufRead, BufReader, Read, Write},
    path::Path,
    process::{Child, ChildStdin, ChildStdout},
    sync::Mutex,
};

/// A hosted contract owns one interpreter. Ambiguous transport failures are never replayed.
#[derive(Default)]
pub(crate) struct Receiver(Mutex<Option<Worker>>);
struct Worker {
    process: Child,
    input: ChildStdin,
    output: BufReader<ChildStdout>,
}
impl Drop for Worker {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}
impl Worker {
    fn open(config: &Value) -> Result<Self> {
        let mut child = contract::python_command(contract::HOST)
            .arg("--worker")
            .spawn()
            .context("starting hosted Python receiver")?;
        let input = child.stdin.take().context("missing receiver stdin")?;
        let output = BufReader::new(child.stdout.take().context("missing receiver stdout")?);
        let mut worker = Self {
            process: child,
            input,
            output,
        };
        let reply = worker.request(config)?;
        ensure!(
            reply.get("error").is_none(),
            "receiver initialization failed: {}",
            reply["error"]
        );
        Ok(worker)
    }
    fn request(&mut self, message: &Value) -> Result<Value> {
        serde_json::to_writer(&mut self.input, message)?;
        self.input.write_all(b"\n")?;
        self.input.flush()?;
        let mut line = Vec::new();
        let n = (&mut self.output)
            .take(contract::LIMIT + 1)
            .read_until(b'\n', &mut line)?;
        ensure!(
            n > 0 && n as u64 <= contract::LIMIT && line.ends_with(b"\n"),
            "receiver closed or exceeded the response limit"
        );
        Ok(serde_json::from_slice(&line)?)
    }
}
impl Receiver {
    pub fn invoke(&self, m: &Contract, root: &Path, name: &str, args: &Value) -> Result<Value> {
        m.method(name)?;
        let (source, bytes) = m.verified_source(root)?;
        let mut guard = self
            .0
            .lock()
            .map_err(|_| anyhow::anyhow!("receiver lock unavailable"))?;
        if guard.is_none() {
            let only: Vec<_> = m.surface.methods.iter().map(|m| &m.name).collect();
            *guard = Some(Worker::open(
                &json!({"source":STANDARD.encode(bytes),"filename":source,"only":only}),
            )?);
        }
        let response = guard
            .as_mut()
            .context("missing receiver")?
            .request(&json!({"method":name,"arguments":args}));
        match response {
            Err(e) => {
                *guard = None;
                Err(e.context("receiver connection lost; the invocation was not replayed"))
            }
            Ok(reply) => {
                if let Some(error) = reply.get("error") {
                    anyhow::bail!("{}", error.as_str().unwrap_or("receiver error"))
                }
                reply
                    .get("value")
                    .cloned()
                    .context("invalid receiver response")
            }
        }
    }
}
