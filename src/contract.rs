use crate::common::{bounded, confined, digest, utf8_path, write_new};
use anyhow::{ensure, Context, Result};
use base64::{engine::general_purpose::STANDARD, Engine};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    fs::File,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};
pub(crate) const HOST: &str = include_str!("../runtime/python_host.py");
const GENERATOR: &str = include_str!("../runtime/clients.py");
pub(crate) const LIMIT: u64 = 8 * 1024 * 1024;

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Method {
    pub name: String,
    pub description: String,
    pub input_schema: Value,
    pub returns: Value,
}
#[derive(Serialize, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct Surface {
    pub source: String,
    pub source_sha256: String,
    pub methods: Vec<Method>,
}
#[derive(Serialize, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct Contract {
    pub format: String,
    pub version: u8,
    pub surface: Surface,
    pub sha256: String,
}

pub(crate) fn python_command(script: &str) -> Command {
    let interpreter = std::env::var_os("SMAVGS_PYTHON")
        .map(PathBuf::from)
        .or_else(crate::bundled_python)
        .unwrap_or_else(|| PathBuf::from("python3"));
    let mut cmd = Command::new(interpreter);
    cmd.args(["-I", "-B", "-u", "-c", script])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit());
    cmd
}
fn python(script: &str, payload: &Value) -> Result<Value> {
    let mut child = python_command(script)
        .spawn()
        .context("starting python3; set SMAVGS_PYTHON to a Python 3.9+ executable")?;
    let sent = serde_json::to_writer(
        child.stdin.take().context("missing receiver pipe")?,
        payload,
    );
    let output = bounded(
        child.stdout.take().context("missing receiver stdout")?,
        LIMIT,
    );
    if output.is_err() {
        let _ = child.kill();
    }
    let status = child.wait()?;
    ensure!(status.success(), "Python receiver failed ({})", status);
    sent?;
    Ok(serde_json::from_slice(&output?)?)
}
pub fn expose(root: &Path, source: &Path, only: &[String], out: &Path) -> Result<Contract> {
    let root = root.canonicalize()?;
    let relative = utf8_path(
        source
            .canonicalize()?
            .strip_prefix(&root)
            .context("source must be within --root")?,
    )?;
    let data = bounded(File::open(confined(&root, &relative)?)?, LIMIT)?;
    let methods = serde_json::from_value(python(
        HOST,
        &json!({"op":"analyze","source":STANDARD.encode(&data),"only":only}),
    )?)?;
    let surface = Surface {
        source: relative,
        source_sha256: digest(&data),
        methods,
    };
    let contract = Contract {
        format: "smavgs-contract".into(),
        version: 1,
        sha256: digest(&serde_json::to_vec(&surface)?),
        surface,
    };
    write_new(out, |f| {
        serde_json::to_writer_pretty(&mut *f, &contract)?;
        writeln!(f)?;
        Ok(())
    })?;
    Ok(contract)
}
impl Contract {
    pub fn load(path: &Path) -> Result<Self> {
        let m: Self = serde_json::from_slice(&bounded(File::open(path)?, LIMIT)?)?;
        ensure!(
            m.format == "smavgs-contract"
                && m.version == 1
                && digest(&serde_json::to_vec(&m.surface)?) == m.sha256,
            "contract integrity check failed"
        );
        crate::common::local_name(&m.surface.source)?;
        Ok(m)
    }
    pub fn method(&self, name: &str) -> Result<&Method> {
        self.surface
            .methods
            .iter()
            .find(|m| m.name == name)
            .context("method is absent from the registered contract")
    }
    pub(crate) fn verified_source(&self, root: &Path) -> Result<(PathBuf, Vec<u8>)> {
        let file = confined(root, &self.surface.source)?;
        let bytes = bounded(File::open(&file)?, LIMIT)?;
        ensure!(
            digest(&bytes) == self.surface.source_sha256,
            "receiver source changed; review it and run smavgs expose again"
        );
        Ok((file, bytes))
    }
    pub fn call(&self, root: &Path, name: &str, args: &Value) -> Result<Value> {
        self.method(name)?;
        let (file, bytes) = self.verified_source(root)?;
        let only: Vec<_> = self.surface.methods.iter().map(|m| &m.name).collect();
        python(
            HOST,
            &json!({"op":"call","source":STANDARD.encode(bytes),"filename":file,"only":only,"method":name,"arguments":args}),
        )
    }
    pub fn clients(&self, lang: &str, out: &Path) -> Result<()> {
        ensure!(matches!(lang, "python" | "node"), "choose python or node");
        let data = python(GENERATOR, &json!({"contract":self,"lang":lang}))?;
        let dir = crate::common::parent(out);
        std::fs::create_dir_all(dir)?;
        let stage = tempfile::tempdir_in(dir)?;
        for (name, content) in data.as_object().context("invalid generator output")? {
            let file = crate::common::local_name(name)?;
            write_new(&stage.path().join(file), |f| {
                let comment = if lang == "python" { "#" } else { "//" };
                writeln!(f, "{comment} 🐲 {} · {}", crate::CREDIT, crate::CREATOR_URL)?;
                f.write_all(
                    content
                        .as_str()
                        .context("invalid generated file")?
                        .as_bytes(),
                )?;
                Ok(())
            })?;
        }
        crate::common::publish_dir(stage.path(), out)
    }
}
