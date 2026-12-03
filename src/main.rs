use anyhow::{ensure, Context, Result};
use clap::{Args, Parser, Subcommand, ValueEnum};
use serde_json::{json, Value};
use smavgs::{
    archive,
    common::{bounded, digest},
    context::{self, Index},
    contract::{self, Contract},
    ledger, scan,
    server::{self, Server},
    transport, trial, CREATOR_URL, CREDIT,
};
use std::{io::Read, path::PathBuf, time::Instant};

#[derive(Parser)]
#[command(
    name = "smavgs",
    version,
    about = "🐲 Smavgs by Super ii · superii.site · Created by Avi",
    after_help = "Creator: https://x.com/XTeamPal"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}
#[derive(Clone, ValueEnum)]
enum Discovery {
    Compact,
    Full,
}
#[derive(Args)]
struct HostArgs {
    /// Index this folder. Only these files are available for context expansion.
    #[arg(long, default_value = ".")]
    root: PathBuf,
    /// Explicitly trust a local callable contract.
    #[arg(long)]
    module: Option<PathBuf>,
    #[arg(long, value_enum, default_value = "compact")]
    discovery: Discovery,
    /// Optional JSONL call ledger outside the indexed input.
    #[arg(long)]
    ledger: Option<PathBuf>,
}
impl HostArgs {
    fn open(self) -> Result<Server> {
        Server::new(
            &self.root,
            self.module.as_deref(),
            matches!(self.discovery, Discovery::Full),
            self.ledger,
        )
    }
}
#[derive(Subcommand)]
enum Cmd {
    /// Measure a real folder, restore it and compare every file. Defaults to the bundled Smavg history.
    Try { source: Option<PathBuf> },
    /// Run the original Smavg CLI included in the same download (try: classic --help).
    #[command(disable_help_flag = true, trailing_var_arg = true)]
    Classic {
        #[arg(allow_hyphen_values = true)]
        args: Vec<std::ffi::OsString>,
    },
    /// Pack a directory and verify before publishing the archive.
    #[command(alias = "apply")]
    Pack {
        source: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
    },
    /// Verify manifest, payload, per-file and family checksums.
    Verify { archive: PathBuf },
    /// Restore to a new directory.
    Restore {
        archive: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
    },
    /// Retrieve one exact archived file.
    Extract {
        archive: PathBuf,
        member: String,
        #[arg(short, long)]
        out: PathBuf,
    },
    /// Index a folder for later search and verified expansion.
    Index {
        root: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
    },
    /// Verify a round trip and count the text tokens in a brief and optional exact expansion.
    Scan {
        /// Folder to check. With no folder, use the four included Smavg README revisions.
        root: Option<PathBuf>,
        #[arg(long, default_value_t = 140)]
        budget: u64,
        /// Include one indexed UTF-8 file, identified by its relative path.
        #[arg(long)]
        expand: Option<String>,
        /// Print a structured receipt and the text it counts.
        #[arg(long)]
        json: bool,
        /// Write only the original index, as in versions before 0.3.
        #[arg(short, long, conflicts_with_all = ["expand", "json", "budget"])]
        out: Option<PathBuf>,
    },
    /// Produce a budgeted context map and per-stage size estimates.
    #[command(alias = "context")]
    Brief {
        root: PathBuf,
        #[arg(long, default_value_t = 256)]
        budget: u64,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Find paths in a verified index.
    Search {
        index: PathBuf,
        query: String,
        #[arg(long, default_value_t = 20)]
        limit: usize,
    },
    /// Materialize one original indexed file and verify the digest.
    Expand {
        index: PathBuf,
        path: String,
        #[arg(long, default_value = ".")]
        root: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
    },
    /// Analyze selected Python functions into a pinned, reviewable contract.
    Expose {
        source: PathBuf,
        #[arg(long, default_value = ".")]
        root: PathBuf,
        #[arg(long, required = true, value_delimiter = ',')]
        only: Vec<String>,
        #[arg(short, long)]
        out: PathBuf,
    },
    /// Return one method schema, or a compact catalog.
    Describe {
        contract: PathBuf,
        method: Option<String>,
    },
    /// Call a trusted receiver using a JSON argument object. Use --args - for stdin.
    Call {
        contract: PathBuf,
        method: String,
        #[arg(long, default_value = "{}")]
        args: String,
        #[arg(long, default_value = ".")]
        root: PathBuf,
        #[arg(long)]
        expect_contract: Option<String>,
        #[arg(long)]
        ledger: Option<PathBuf>,
    },
    /// Emit typed Python or Node.js clients to a new directory.
    Clients {
        contract: PathBuf,
        #[arg(long)]
        lang: String,
        #[arg(short, long)]
        out: PathBuf,
    },
    /// Serve MCP over standard input and output.
    Mcp(HostArgs),
    /// Run a loopback-only HTTP, WebSocket and MCP service.
    Serve {
        #[command(flatten)]
        host: HostArgs,
        #[arg(long, default_value_t = 7433)]
        port: u16,
    },
    /// Summarize successful and failed calls in a JSONL ledger.
    Ledger { path: PathBuf },
    /// Count exact raw and zstd body bytes for a file.
    Measure { path: PathBuf },
    /// Display the project and creator credit.
    Credits,
}
fn emit(value: impl serde::Serialize) -> Result<()> {
    println!("{}", serde_json::to_string(&value)?);
    Ok(())
}
#[cfg(unix)]
fn classic(module: &str, args: impl IntoIterator<Item = std::ffi::OsString>) -> Result<()> {
    use std::os::unix::process::CommandExt;
    let python = smavgs::bundled_python().context(
        "open the complete Smavg + Smavgs download and keep libexec next to the executables",
    )?;
    Err(std::process::Command::new(python)
        .args(["-I", "-B", "-u", "-m", module])
        .args(args)
        .exec())
    .context("starting bundled Smavg")
}
#[cfg(not(unix))]
fn classic(_: &str, _: impl IntoIterator<Item = std::ffi::OsString>) -> Result<()> {
    anyhow::bail!("the combined release supports macOS and Linux")
}
fn write_index(root: &std::path::Path, out: &std::path::Path) -> Result<()> {
    let index = Index::scan(root)?;
    index.save(out)?;
    emit(json!({"files":index.files.len(),"index_sha256":index.digest}))
}
fn run() -> Result<()> {
    let mut args = std::env::args_os();
    let invoked_as = args.next().map(PathBuf::from).unwrap_or_default();
    match invoked_as.file_name().and_then(|s| s.to_str()) {
        Some("smavg") => return classic("smavg.cli", args),
        Some("smavg-mcp") => return classic("smavg.mcp_server", args),
        _ => (),
    }
    match Cli::parse().cmd {
        Cmd::Try { source } => trial::run(source),
        Cmd::Scan {
            root,
            budget,
            expand,
            json,
            out,
        } => {
            let source = trial::source_path(root)?;
            if let Some(output) = out {
                return write_index(&source, &output);
            }
            let receipt = scan::measure(&source, budget, expand.as_deref())?;
            if json {
                emit(receipt)
            } else {
                receipt.print();
                Ok(())
            }
        }
        Cmd::Classic { args } => classic("smavg.cli", args),
        Cmd::Pack { source, out } => emit(archive::pack(&source, &out)?),
        Cmd::Verify { archive: path } => emit(archive::verify(&path)?),
        Cmd::Restore { archive: path, out } => emit(archive::restore(&path, &out)?),
        Cmd::Extract {
            archive: path,
            member,
            out,
        } => archive::extract(&path, &member, &out),
        Cmd::Index { root, out } => write_index(&root, &out),
        Cmd::Brief { root, budget, out } => {
            let b = Index::scan(&root)?.brief(budget)?;
            if let Some(out) = out {
                context::write_brief(&out, &b.text)?;
            }
            emit(b)
        }
        Cmd::Search {
            index,
            query,
            limit,
        } => {
            let i = Index::load(&index)?;
            let q = query.to_lowercase();
            emit(
                i.files
                    .iter()
                    .filter(|f| f.path.to_lowercase().contains(&q))
                    .take(limit)
                    .collect::<Vec<_>>(),
            )
        }
        Cmd::Expand {
            index,
            path,
            root,
            out,
        } => emit(context::expand(&Index::load(&index)?, &root, &path, &out)?),
        Cmd::Expose {
            source,
            root,
            only,
            out,
        } => emit(contract::expose(&root, &source, &only, &out)?),
        Cmd::Describe { contract, method } => {
            let m = Contract::load(&contract)?;
            if let Some(k) = method {
                emit(m.method(&k)?)
            } else {
                emit(
                    json!({"sha256":m.sha256,"methods":m.surface.methods.iter().map(|m|&m.name).collect::<Vec<_>>()}),
                )
            }
        }
        Cmd::Call {
            contract,
            method,
            args,
            root,
            expect_contract,
            ledger: path,
        } => {
            let m = Contract::load(&contract)?;
            if let Some(expected) = expect_contract {
                ensure!(
                    m.sha256 == expected,
                    "client and contract pins differ; regenerate the client"
                )
            }
            let data = if args == "-" {
                bounded(std::io::stdin().lock(), server::FRAME as u64)?
            } else {
                args.into_bytes()
            };
            let a: Value = serde_json::from_slice(&data).context("invalid JSON arguments")?;
            let now = Instant::now();
            let value = m.call(&root, &method, &a);
            if let Some(p) = path {
                ledger::record(
                    &p,
                    &method,
                    value.is_ok(),
                    now.elapsed(),
                    &a,
                    value.as_ref().ok(),
                )?;
            }
            emit(value?)
        }
        Cmd::Clients {
            contract,
            lang,
            out,
        } => Contract::load(&contract)?.clients(&lang, &out),
        Cmd::Mcp(host) => server::stdio(&host.open()?),
        Cmd::Serve { host, port } => transport::serve(host.open()?, port),
        Cmd::Ledger { path } => emit(ledger::summarize(&path)?),
        Cmd::Measure { path } => {
            let data = bounded(std::fs::File::open(path)?, 64 * 1024 * 1024)?;
            let packed = zstd::stream::encode_all(&data[..], 3)?;
            let mut check = Vec::new();
            zstd::stream::read::Decoder::new(&packed[..])?.read_to_end(&mut check)?;
            ensure!(check == data, "round-trip mismatch");
            emit(
                json!({"raw_bytes":data.len(),"zstd_bytes":packed.len(),"level":3,"sha256":digest(&data)}),
            )
        }
        Cmd::Credits => {
            println!("🐲 {CREDIT}\n{CREATOR_URL}");
            Ok(())
        }
    }
}
fn main() {
    if let Err(err) = run() {
        eprintln!("smavgs: {err:#}");
        std::process::exit(1);
    }
}
