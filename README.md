<div align="center">
  <a href="https://www.superii.site"><img src="https://raw.githubusercontent.com/smavgs/smavgs/main/assets/super-ii-logo.png" width="118" alt="Super ii"></a>

# 🐲 Smavgs

**Smavgs by Super ii · [superii.site](https://www.superii.site) · Created by [Aegis Wizard (Roman Mataru)](https://x.com/XTeamPal)**

[Quick start](#try-it-on-your-own-folder) · [Agent setup](docs/AGENTS.md) · [Graftcode demo](examples/graftcode/README.md) · [Benchmarks](benchmarks/README.md) · [Releases](https://github.com/smavgs/smavgs/releases)
</div>

Smavgs gives an agent a short map of a folder. The agent can search the map and recover the exact file it needs by SHA-256. The same Rust binary packs repeated file histories into a verified `.smavg` archive and exposes selected Python functions to other languages and agent harnesses.

On seven public Graftcode rule files, **130,217 original bytes fit into 8,758 archive bytes**. All seven restored byte for byte. On a separate 31-method Python math example, loading one callable schema on demand used **69.0% fewer discovery bytes**. [Reproduce both measurements](benchmarks/README.md).

## Try it on your own folder

Choose a prebuilt archive for your OS and processor from [GitHub Releases](https://github.com/smavgs/smavgs/releases), or build with stable Rust and a C compiler. Archives, context, and MCP file tools run directly in the resulting executable. Python 3.9+ is used for callable Python modules and client generation.

~~~sh
git clone --recurse-submodules https://github.com/smavgs/smavgs.git
cd smavgs
cargo install --locked --path .

smavgs brief examples --budget 120
smavgs pack examples --out examples.smavg
smavgs verify examples.smavg
smavgs restore examples.smavg --out restored-examples
diff -qr examples restored-examples
~~~

The last line is quiet when every file matches. Choose fresh output paths for a repeat run. `smavgs credits` prints the project and creator credit.

## I want to…

| Goal | Start here |
| --- | --- |
| Give an agent a map, then fetch one exact file | [Index → search → expand](docs/AGENTS.md#files) |
| Use any agent that can launch a process | [CLI and standard output](docs/AGENTS.md#shell) |
| Connect an MCP harness | [Stdio and localhost HTTP](docs/AGENTS.md#mcp) |
| Call an ordinary Python function from Node or Python | [Expose a contract and generate typed clients](docs/MODULES.md) |
| Host the same operation through Graftcode | [Run the Gateway demo](examples/graftcode/README.md) |
| Keep using my existing Smavg commands and workflows | [Original CLI and compatibility](docs/FORMAT.md#the-original-smavg) |
| Check the savings on a strong case and a weak one | [Benchmark methods and raw receipt](benchmarks/README.md) |
| Ship Smavgs in an app or a hosted service | [Attribution terms](LICENSE) and [copyable credit](NOTICE) |

## What crosses the boundary

| Interface | What the caller receives |
| --- | --- |
| `smavgs brief` | A budgeted text map, coverage counts and separately labeled token estimates |
| `smavgs expand` | Original bytes after verification against the saved index |
| `smavgs pack` | A deterministic `SMAVG001` archive with integrity checks and ordinary Unix permission bits |
| `smavgs mcp` | Newline-delimited JSON-RPC over stdio, with compact or full tool discovery |
| `smavgs serve` | Loopback HTTP, WebSocket, MCP and optional zstd bodies |
| `smavgs expose` | A reviewable contract pinned to one source file and the selected method schemas |

~~~sh
smavgs expose examples/energy.py --root . \
  --only Energy.calculate_bill,Energy.bill_for,echo_bytes --out energy.json
smavgs call energy.json Energy.bill_for --root . --args '{"kwh":250}'
# {"kwh":250.0,"total":60.0}
~~~

## What the numbers say

| Reproducible workload | Result |
| --- | ---: |
| Seven related public files, logical size | 130,217 B |
| Smavgs archive, including manifest and verification data | **8,758 B** |
| Original Smavg on the same seven files | 55,414 B |
| ZIP / DEFLATE level 9 | 55,081 B |
| tar.xz / XZ level 6 | 7,944 B |
| Hosted bill calculation, 10,000 calls, median / p95 | 0.636 / 0.775 ms |
| One unrelated 15-byte note in its own Smavgs archive | 496 B |
| 31-method discovery, full catalog → compact list + catalog + one schema | **7,824 → 2,425 B** |
| One editor’s rules + discovery, before → after exact expansion | **7,542 → 5,936 estimated tokens** |

A single-editor task gets a different result from a job that reads every editor variant. The last row counts the file text and discovery results under the published estimator. Billing, conversation history and tool-request overhead are outside that measurement. [Definitions, four-way comparison and raw data](benchmarks/README.md).

## Inside the release

The archive codec, integrity checks, context index, MCP dispatcher, loopback server, and ledger are Rust. The serving kernel runs as an ordinary user-space process. Typed Python receiver analysis uses the standard-library AST. Generated Node clients ship ESM with TypeScript declarations, and generated Python clients expose dataclasses. The original Smavg CLI, plugins, daemon and Work Mode remain available at a pinned public revision. [Implementation and compatibility notes](docs/FORMAT.md).

To run the release checks with stable Rust, Python 3.10+ and Node 22+:

~~~sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
python3 scripts/integration.py --bin target/release/smavgs
python3 scripts/compatibility.py --bin target/release/smavgs
python3 scripts/proof.py --bin target/release/smavgs
~~~

## Credit and reuse

Anyone can use, modify, host and redistribute Smavgs under the **Smavgs Attribution License 1.0**. Keep the following credit visible from first use in your product’s help, About page or documentation. Private use is covered by keeping the built-in credits. The repository includes the original Smavg and Super ii notices. [License](LICENSE) · [Notice](NOTICE)

**Smavgs by Super ii · [superii.site](https://www.superii.site) · Created by [Aegis Wizard (Roman Mataru)](https://x.com/XTeamPal)**
