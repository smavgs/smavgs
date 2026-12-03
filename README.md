<h1 align="center">🐲 Smavg + Smavgs</h1>

<p align="center"><img src="https://raw.githubusercontent.com/smavgs/smavgs/main/assets/smavg-and-smavgs.png" alt="Smavg and Smavgs by Super ii. Pack a folder, restore exact files, or give an agent a shorter reading list." width="100%"></p>

**Smavgs by Super ii · [superii.site](https://www.superii.site) · Created by [Avi](https://x.com/XTeamPal)**

## 🐲 Smavg + Smavgs is live ▶️

**Give your agent the short version first. Keep the exact files one request away.** On the four real README revisions in the kit, the full text counted **8,401 tokens**. The initial map used **86**. Opening the complete latest revision brought the total to **2,153 tokens**, still **74.37% fewer** than reading all four. The scan tells you what happened on your own folder.

🔥 **For repeated work.** Try a folder of code revisions, skills, logs, memories or reports. Smavgs measures the actual archive and restores every file. Your originals stay in place.

📉 **Two results from the original Smavg project.** A Luau code-history archive went from **171,156,036 to 277,293 bytes** (**617.24×, 99.84% less storage**). A Kimi MCP package catalog went from **6,394,079 estimated source tokens to a 4,685-token initial brief** (**1,364.80×, 99.93% fewer before expansion**). API charges depend on the model, its pricing and what else you send. [Luau archive report](https://github.com/aegiswizard/smavg/blob/45936f7a40bdf55fa76e9806367e1ca63ca31f90/benchmarks/2026-05-11-history-pack-v4.md) · [Kimi catalog report](https://github.com/aegiswizard/smavg/blob/45936f7a40bdf55fa76e9806367e1ca63ca31f90/benchmarks/2026-05-11-reliability-pass-v1.md)

🤖 **Give a shell-capable agent this one instruction.** It works as a request for Codex, Claude Code, Gemini CLI, Kimi, OpenClaw, Hermes or another host that can download and run local commands.

> Get Smavgs from https://github.com/smavgs/smavgs. Use its verified installer for my computer and run **Smavg Scan** on the included example. Tell me the archive sizes, whether both tools verified it, and how many tokens the brief used.

**Already have it?** From the kit folder, run `./smavgs scan`. To check a particular project, tell the agent **“Smavg Scan this folder”** and give it the folder path. A registered MCP client can call `smavgs_scan` directly. [Connect an agent](#connect-an-agent) · [See the machine-readable receipt](https://github.com/smavgs/smavgs/blob/main/benchmarks/first-scan.json)

<details>
<summary>Install both tools and run the first scan from Terminal</summary>

Copy this line on a supported Mac or GNU/Linux computer with curl. It fetches the versioned installer, checks the matching release archive against its published SHA-256, installs the complete kit in your user data folder, and runs the sample. It prints the kit’s path for your next run. On later runs it reuses the installation. To scan your own project, pass its quoted path after `sh "$starter"`. [Read the installer](https://github.com/smavgs/smavgs/blob/v0.3.0/runtime/get-smavgs.sh)

~~~sh
starter=$(mktemp) && curl -fsSL https://raw.githubusercontent.com/smavgs/smavgs/v0.3.0/runtime/get-smavgs.sh -o "$starter" && sh "$starter"
~~~

</details>

**One download gives you both tools.** Use `smavgs` to see how much space a folder actually saves, build an archive or give an AI agent just the files it needs. Use `smavg` for the original Work Mode, snapshots, store, daemon and plugins. Both read the same `.smavg` archive format. The Python runtime and the two agent servers come in the box.

On **four published revisions of the Smavg README**, the Rust command stored **32,341 bytes in 4,731 bytes**. That is **6.84× compression and 85.37% less storage**. The download includes those exact four files so you can repeat the measurement offline.

[Download both tools](#download-both-tools) · [Run your first check](#run-your-first-check) · [Try your own folder](#measure-your-own-folder) · [Connect an agent](#connect-an-agent) · [See the results](#measured-results)

## Download both tools

**1. Choose your computer.** Open **Apple menu → About This Mac** and look for **Chip** or **Processor**. On Linux, open Terminal and type `uname -m`. Choose one link.

- **Mac with an Apple M-series chip** · [Download for Apple silicon](https://github.com/smavgs/smavgs/releases/download/v0.3.0/smavgs-0.3.0-aarch64-apple-darwin.tar.gz)
- **Mac with an Intel processor** · [Download for Intel Mac](https://github.com/smavgs/smavgs/releases/download/v0.3.0/smavgs-0.3.0-x86_64-apple-darwin.tar.gz)
- **GNU/Linux showing `x86_64`** · [Download for Intel or AMD](https://github.com/smavgs/smavgs/releases/download/v0.3.0/smavgs-0.3.0-x86_64-unknown-linux-gnu.tar.gz)
- **GNU/Linux showing `aarch64`** · [Download for ARM64](https://github.com/smavgs/smavgs/releases/download/v0.3.0/smavgs-0.3.0-aarch64-unknown-linux-gnu.tar.gz)

The package includes Rust Smavgs, original Smavg, CPython, the history files, an offline README and license notices. You can use the file tools without an account, an API key, a compiler or a separate Python install. GitHub’s **Assets** list shows each download’s size and matching checksum. [Release and checksums](https://github.com/smavgs/smavgs/releases/tag/v0.3.0)

**2. Extract it.** On Mac, double-click the downloaded `.tar.gz` in Finder. On Linux, right-click it and choose **Extract Here**. Some browsers extract downloads automatically. Look inside the resulting folder for `smavgs`, `smavg`, `smavg-mcp` and `libexec`. Keep the folder together when moving it.

**3. Open Terminal in that folder.** On Mac, open Terminal, type `cd ` including its space, drag the extracted folder into the window, and press Return. On Linux, use **Open in Terminal** from the folder. Copy one command at a time and press Return. The `./` at the beginning runs the copy in this folder.

~~~sh
./smavgs --version
~~~

You should see `smavgs 0.3.0`. To see the original commands in the same download, type `./smavg --help`. Typing `./smavgs classic --help` opens the same help through the Rust executable.

<details>
<summary>Verify the download before opening it</summary>

Download the adjacent `.sha256` file from **Assets** and put it beside its matching archive. Open Terminal in that download folder. Type `shasum -a 256 -c ` on Mac or `sha256sum -c ` on Linux, followed by the exact name of the checksum file. You can drag the checksum file into Terminal after the space. A valid pair prints the archive name followed by `OK`. If verification fails, download both files for the same platform and version again.

</details>

## Run your first check

On Mac you can double-click **First check.command** in Finder. It runs the combined scan and keeps the results visible until you press Return. For the same scan from Terminal, use `./smavgs scan`. For just the archive-and-restore exercise, paste the following line from the extracted folder.

~~~sh
./smavgs try
~~~

The command reads the four included Smavg revisions, creates a temporary archive, verifies its checksums, restores it, and compares every restored file with the input. It prints the numbers it just measured. Its temporary files are cleaned up when it finishes. The middle lines on our Intel Mac read as follows.

~~~text
Original: 32341 bytes
Archive:  4731 bytes
Storage: 6.84x compression, 85.37% saved.
Verified: 4 regular files restored byte for byte. Paths and link targets match.
~~~

“Original” is the sum of the input file sizes. “Archive” includes everything Smavgs needs to restore those files, including the manifest. Both tools are installed together. **One archive is enough** to pass files between them. [Inspect the four upstream revisions and file fingerprints](https://github.com/smavgs/smavgs/blob/main/examples/smavg-history.json)

![Use Smavgs to measure a folder or read one indexed file. Use original Smavg to keep a work session.](https://raw.githubusercontent.com/smavgs/smavgs/main/assets/choose-a-command.png)

## Measure your own folder

Start with a folder of ordinary files you recognize. On Mac, type `./smavgs try ` with its trailing space, drag that folder into Terminal, and press Return. On Linux, type the command followed by the quoted folder path. For a second copyable check that uses the files already on your computer, run this from the extracted package.

~~~sh
./smavgs try ./docs
~~~

Look for **Storage** and **Verified**. Similar revisions often compress well. A tiny file or a folder of compressed photos can grow once the archive includes checksums and filenames. The command reports that growth. Give it space for a temporary archive and a restored copy.

## Keep an archive and open it with either command

Stay in the extracted folder. This exercise writes to a fresh temporary workspace. Keep the same Terminal window open so it remembers the variable `scratch`. If you want to save an archive permanently, copy the verified `.smavg` file to a folder you keep.

**1. Make a workspace and create an archive.**

~~~sh
scratch=$(mktemp -d)
./smavgs pack ./examples/smavg-history --out "$scratch/history.smavg"
~~~

**2. Have original Smavg verify and restore the Rust archive.**

~~~sh
./smavg verify "$scratch/history.smavg"
./smavg restore "$scratch/history.smavg" "$scratch/restored"
diff -qr ./examples/smavg-history "$scratch/restored" && printf 'All 4 files match.\n'
~~~

The final line prints **All 4 files match.** after the comparison succeeds. Your originals are still in `examples/smavg-history`. To see a human-readable archive report and the folder containing the files you created, run these commands.

~~~sh
./smavg report "$scratch/history.smavg"
printf 'Your files are in %s\n' "$scratch"
~~~

**3. Try the other direction.** The original command writes a second archive. Rust verifies and restores it. Notice that the Rust restore command uses `--out`.

~~~sh
./smavg pack ./examples/smavg-history --out "$scratch/classic.smavg"
./smavgs verify "$scratch/classic.smavg"
./smavgs restore "$scratch/classic.smavg" --out "$scratch/from-classic"
diff -qr ./examples/smavg-history "$scratch/from-classic" && printf 'Both tools restored the same files.\n'
~~~

To keep a single file from an archive, use its path inside the archive. The file below is the earliest revision in the included set.

~~~sh
./smavgs extract "$scratch/history.smavg" 01-01ab2acb92ad.md --out "$scratch/one-readme.md"
~~~

## Measure the reading payload on your folder

The scan packs and restores the full directory, then counts eligible text in the restored snapshot. Original Smavg verifies the archive a second time in the published kit. Token counts use the bundled `cl100k_base` vocabulary offline. The baseline is the sum of the separately tokenized UTF-8 text files up to 8 MiB. The receipt names the number of files counted. Binary files and the index’s excluded generated directories still participate in the archive check.

~~~sh
./smavgs scan ./examples/smavg-history --json
./smavgs scan ./examples/smavg-history --expand 04-45936f7a40bd.md --json
~~~

Compare `storage_bytes` with `reading.payload_tokens`. The sample’s initial reading payload is **8,401 → 86 tokens** (**97.69×, 98.98% fewer**). Including the complete latest revision gives **8,401 → 2,153** (**3.90×, 74.37% fewer**). The second receipt includes the exact text it counted. JSON labels, prompts, reasoning and model output add their own costs. An empty or larger result is shown in the receipt. [First-run receipts](https://github.com/smavgs/smavgs/blob/main/benchmarks/first-scan.json)

## Give an agent one exact file

An agent often needs one answer from a project. A **brief** is a short map of its files. An **index** records paths and fingerprints for later use. **Search** finds a filename. **Expand** checks the file against that fingerprint and writes its exact bytes. The original source folder must still be available for expansion.

Paste this block from the package folder. It creates its own workspace, indexes the included revision history and finds the earliest README by filename.

~~~sh
reading=$(mktemp -d)
./smavgs brief ./examples/smavg-history --budget 140 --out "$reading/map.md"
cat "$reading/map.md"
./smavgs index ./examples/smavg-history --out "$reading/index.json"
./smavgs search "$reading/index.json" 01ab2acb --limit 1
./smavgs expand "$reading/index.json" 01-01ab2acb92ad.md --root ./examples/smavg-history --out "$reading/exact.md"
cmp ./examples/smavg-history/01-01ab2acb92ad.md "$reading/exact.md" && printf 'Exact file verified.\n'
~~~

You should see the matching path and SHA-256 in the search result, followed by **Exact file verified.** If a source changes after indexing, build a fresh index to read the new version. Keep the index and output outside the input folder.

## Connect an agent

**With a shell-capable agent**, give it the absolute paths to the binary and the folder it can read. From the package folder, print the paths for this exercise.

~~~sh
printf 'Program: %s/smavgs\nFolder: %s/examples/smavg-history\n' "$PWD" "$PWD"
~~~

Paste those paths into your agent together with this request.

> Use the Smavgs program to make a short map of this folder. Find the file with 01ab2acb in its name, expand that file using the recorded fingerprint, and tell me its first heading.

**With an MCP-compatible agent**, open its local server configuration and register the command below. MCP stands for Model Context Protocol. Replace the two sample paths with the two actual paths printed above, save, and reconnect the client. The second path limits the native file tools to the chosen project. Configuration locations and permissions depend on the client.

~~~json
{
  "mcpServers": {
    "smavgs": {
      "command": "/absolute/path/to/smavgs",
      "args": ["mcp", "--root", "/absolute/path/to/your/folder"]
    }
  }
}
~~~

A connected client can run the combined check with `smavgs_scan`. To read files, it can call `smavgs_brief`, `smavgs_search` and `smavgs_expand`. Expansion takes the path and SHA-256 from search. For an existing original Smavg agent workflow, select the **`smavg-mcp`** executable alongside `smavgs`, with no arguments. It exposes the original workflow and storage tools. Both servers are in the download. [Shell, JSON, TOML and localhost setup](https://github.com/smavgs/smavgs/blob/main/docs/AGENTS.md)

## Choose how your agent connects

- **CLI** · Use `./smavgs scan` for the combined verified check, `./smavg scan FOLDER` for the original repetition inventory, and `./smavg report` or `./smavg status` to inspect the original tool’s saved activity.
- **MCP** · `./smavgs mcp --root FOLDER` serves the native scan, brief, search and expansion tools. The sibling `./smavg-mcp` serves the original Work Mode, storage, daemon and plugin tools. Your client launches the server it registers.
- **Skill** · Give a shell-capable agent the included `share/smavgs/SKILL.md` to teach it what “Smavg Scan” means, which counters to report and how to open an exact file. [Read the combined skill](https://github.com/smavgs/smavgs/blob/main/runtime/SKILL.md)
- **Plugin** · Original Smavg can build a package of instructions and MCP configuration for an agent host. The exercise below builds and verifies it in a temporary directory.
- **Daemon** · An optional background helper keeps scan reports. You can run a single pass and read its status first. The one-command scan works immediately on its own.

<details>
<summary>Try the original daemon and plugin once on the public sample</summary>

In the extracted folder, paste this block. The daemon writes a report for the four included files. The plugin records the executable paths of this installation. It prints the number of checks that passed. If you move the kit, rebuild the plugin with its new paths.

~~~sh
agent_work=$(mktemp -d)
./smavg daemon once --root "$PWD/examples/smavg-history" --daemon-dir "$agent_work/daemon" --max-depth 0 --max-dirs 2 --no-surfaces --no-workflows
./smavg daemon status --daemon-dir "$agent_work/daemon"
./smavg plugin build --out-dir "$agent_work/plugin" --smavg-command "$PWD/smavg" --python "$PWD/libexec/python/bin/python3"
./smavg plugin verify --path "$agent_work/plugin"
~~~

</details>

## Use original Smavg Work Mode

Work Mode keeps a receipt of what Smavg supplied to a task. This example uses its own temporary records and prints the paths so you can inspect them. Run it from the extracted folder.

~~~sh
session_dir=$(mktemp -d)
./smavg work start --source ./examples/smavg-history --task "Read the earliest Smavg README" --id first-read --budget 240 --work-dir "$session_dir/work" --tasks-dir "$session_dir/tasks"
./smavg work expand 01-01ab2acb92ad.md --work-id first-read --work-dir "$session_dir/work" --out "$session_dir/earliest.md"
cmp ./examples/smavg-history/01-01ab2acb92ad.md "$session_dir/earliest.md" && printf 'Work Mode retrieved the original bytes.\n'
./smavg work end --work-id first-read --work-dir "$session_dir/work" --ledger "$session_dir/benefits.jsonl" --out "$session_dir/report.md"
cat "$session_dir/report.md"
~~~

Read the final report for this session’s setup and expansion estimates. Your agent’s full conversation and the provider’s billing are separate measurements. The original offline user manual, CLI reference, MCP guide and plugin instructions ship in `share/smavg/`.

## Measured results

![Archive bytes retained on three real inputs. The Smavg README history saved 85.37%, Rust source saved 75.01%, and three guides saved 44.15%.](https://raw.githubusercontent.com/smavgs/smavgs/main/assets/archive-savings.png)

![Verified measurements table. The accessible values and units are available immediately below.](https://raw.githubusercontent.com/smavgs/smavgs/main/assets/measured-results.png)

<details>
<summary>Read or copy the results as text</summary>

| Workload | Unit | Before | After | Ratio | Saved |
| --- | --- | ---: | ---: | ---: | ---: |
| 4 Smavg README revisions | Archive bytes | 32,341 | 4,731 | 6.84× | 85.37% |
| 11 Smavgs Rust files | Archive bytes | 87,025 | 21,747 | 4.00× | 75.01% |
| Three Smavgs technical guides | Archive bytes | 8,592 | 4,799 | 1.79× | 44.15% |
| Find and open one Rust file | MCP tool-result tokens | 25,307 | 1,967 | 12.87× | 92.23% |
| Discover one of 31 methods | MCP result bytes | 8,102 | 2,703 | 3.00× | 66.64% |

</details>

**What the upgrade saved on the same input.** Original Smavg took the four revisions from 32,341 to **14,650 bytes** (54.70% saved). Rust Smavgs packed those same files into **4,731 bytes**. That archive was **67.71% smaller than the original Smavg archive** (3.10×), and **85.37% smaller than the source files** (6.84×). ZIP used 13,964 bytes and tar.xz used 3,948 bytes. Both Smavg implementations restored all four files exactly. The original encoder records the source path and timestamp, so its size can vary slightly between runs.

**What the agent actually received.** Opening all 11 source files returned **25,307 tokens**. The brief used 199, the filename search used 60, and the complete verified `contract.rs` used 1,708. Together that was **1,967 tokens**. A caller that already has the path and fingerprint can fetch the file directly for 1,708. These are counts of MCP tool-result text with `cl100k_base`. The measurements exclude request overhead, other messages, model replies and billing.

**Where an archive grows.** The original Python package’s real 62-byte `__init__.py` took 547 bytes in its own Smavgs archive. The manifest and checksums cost more than that file. The benchmark includes the full archive, ZIP, tar.xz, the original encoder, machine-readable receipts and a runnable measurement script. [Benchmark method and all comparisons](https://github.com/smavgs/smavgs/blob/main/benchmarks/README.md) · [Exact measurements](https://github.com/smavgs/smavgs/blob/main/benchmarks/proof.json)

## Call a Python function

The download includes an example electricity tariff function. You can expose just one reviewed method to a caller. The example charges 0.24 per kWh. At 250 kWh the returned total is 60.0.

~~~sh
module_dir=$(mktemp -d)
./smavgs expose ./examples/energy.py --root ./examples --only Energy.bill_for --out "$module_dir/energy.json"
./smavgs describe "$module_dir/energy.json" Energy.bill_for
./smavgs call "$module_dir/energy.json" Energy.bill_for --root ./examples --args '{"kwh":250}'
~~~

The reply contains `{"kwh":250.0,"total":60.0}`. Generate a typed Python client or a Node client with TypeScript declarations using `./smavgs clients`. The file tools and server are native Rust. Callable Python code runs locally with the caller’s permissions. Choose functions you trust. [Callable modules, generated clients, HTTP, WebSocket and zstd](https://github.com/smavgs/smavgs/blob/main/docs/MODULES.md)

## If something looks wrong

- **“No such file” after typing `./smavgs`** — run `pwd` and `ls`. Open the extracted folder that contains both executables and `libexec`, then try again.
- **“Bad CPU type” or “Exec format error”** — compare the chip or `uname -m` result with the four download links above.
- **A system download warning appears** — confirm the release source and its SHA-256. On managed computers, follow your administrator’s policy for downloaded command-line programs.
- **An output already exists** — start with a fresh `mktemp -d` workspace or choose a new destination. Keep the original file for comparison.
- **Smavg cannot start its bundled interpreter** — extract the whole platform archive. Moving just one command loses its adjacent runtime and manuals.
- **Storage grew, or your percentage differs** — inspect the original and archive sizes printed for your input. Unrelated files, compression already inside a file, and archive metadata all affect the result.

## Technology stack

![Rust and Cargo, Python and SQLite, Node.js and TypeScript, MCP and JSON, Tokio and Zstandard, Git and GitHub Actions.](https://raw.githubusercontent.com/smavgs/smavgs/main/assets/technology-stack.png)

**Inside the download.** Rust implements the archive and file tools. CPython runs original Smavg and the optional callable Python modules. Original Smavg uses SQLite for its local store. The native service uses Tokio and Axum for local HTTP and WebSocket calls. It supports JSON-RPC, MCP, and Zstandard for compressed message bodies. The archive implementation uses XZ, DEFLATE and SHA-256. The combined scan counts tokens offline with tiktoken-rs and the embedded cl100k_base vocabulary.

**For integrations and contributors.** Smavgs generates Python clients and JavaScript clients with TypeScript declarations for Node.js. Cargo builds the native executable. Git pins the original Smavg revision, and GitHub Actions builds and tests each platform package. [Dependencies](https://github.com/smavgs/smavgs/blob/main/Cargo.toml) · [Official marks and sources](https://github.com/smavgs/smavgs/blob/main/docs/TECHNOLOGIES.md)

## Engineering reference

- **Archive and restore** · `pack`, `verify`, `extract` and `restore` use the original `SMAVG001` container. The Rust reader handles v2, v3 and v4 history families. The reference explains paths, symlinks, modes and limits. [Archive format](https://github.com/smavgs/smavgs/blob/main/docs/FORMAT.md)
- **File access** · `brief` produces a budgeted map. `index`, `search` and `expand` give callers verified file access. [Agent interfaces](https://github.com/smavgs/smavgs/blob/main/docs/AGENTS.md)
- **Serving and clients** · `mcp` uses standard input and output. `serve` runs a loopback service in user space. `expose`, `describe`, `call` and `clients` work with a source-pinned contract. [Module guide](https://github.com/smavgs/smavgs/blob/main/docs/MODULES.md)
- **Original workflows** · `./smavg --help` lists snapshots, the persistent store, Work Mode, daemon, plugin and agent workflows. The standard-library core ships with the kit. Optional semantic-model dependencies and Linux FUSE support have their own system and dependency requirements. [Upstream feature and dependency reference](https://github.com/aegiswizard/smavg/blob/45936f7a40bdf55fa76e9806367e1ca63ca31f90/pyproject.toml)

<details>
<summary>Build both tools from source and run the release checks</summary>

Use stable Rust with a C compiler, Git, Python 3.12+ and Node 22+ for the integration suite. Clone with submodules to fetch the exact original Smavg implementation. The packaging command verifies the CPython download and puts both executables, both MCP entry points and their resources in one archive.

~~~sh
git clone --branch v0.3.0 --recurse-submodules https://github.com/smavgs/smavgs.git
cd smavgs
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
python3 scripts/integration.py --bin target/release/smavgs
python3 scripts/compatibility.py --bin target/release/smavgs
host=$(rustc -vV | awk '/^host:/ {print $2}')
python3 scripts/package.py --bin target/release/smavgs --target "$host" --out dist
python3 scripts/check_bundle.py "dist/smavgs-0.3.0-$host.tar.gz"
~~~

The final check extracts and moves the archive, uses a clean home and a PATH without a system Python, runs both archive directions, and calls both MCP servers and a typed Python receiver. Add `--original-tests compat/smavg/tests` to run the 100 original Smavg tests with the bundled Python. [Release build and tests](https://github.com/smavgs/smavgs/actions/workflows/release.yml)

</details>

## Project policies

Use the license to check the required credit, the contributing guide to propose a change, the code of conduct when participating, and the security policy to report a vulnerability privately. [License](https://github.com/smavgs/smavgs/blob/main/LICENSE) · [Contributing](https://github.com/smavgs/smavgs/blob/main/CONTRIBUTING.md) · [Code of conduct](https://github.com/smavgs/smavgs/blob/main/CODE_OF_CONDUCT.md) · [Security](https://github.com/smavgs/smavgs/blob/main/SECURITY.md)

## Credit and reuse

You can use, modify, host and redistribute Smavgs under the Smavgs Attribution License 1.0. Keep the required credit visible from first use in help, About or documentation. Personal and internal use can retain the built-in credit or accompanying notice. The original Smavg code, Super ii materials and bundled dependencies carry their own notices. Run `./smavgs credits` to display the project and creator. [License](https://github.com/smavgs/smavgs/blob/main/LICENSE) · [Upstream notices](https://github.com/smavgs/smavgs/blob/main/NOTICE)

**Smavgs by Super ii · [superii.site](https://www.superii.site) · Created by [Avi](https://x.com/XTeamPal)**

## Call Smavgs from Graftcode, gRPC or Apache Thrift

**Your gateway can call Smavgs.** At demo day, ask a client for the latest of four Smavg README revisions. In our Graftcode run, Graftcode Gateway hosted `ProjectContext`. Its receiver called native Smavgs, original Smavg independently verified the archive, and the client retrieved the exact latest README by SHA-256. We ran the same request through generated clients for Google-origin gRPC and Apache Thrift, originally developed at Facebook.

![Result tokens for Graftcode Gateway, gRPC and Apache Thrift. Counts and baselines are given below.](https://raw.githubusercontent.com/smavgs/smavgs/main/assets/inbound-results.png)

<details>
<summary>Read the caller measurements as text</summary>

| Local caller | Open all four files | Scan + search + one exact file | Ratio | Fewer result tokens |
| --- | ---: | ---: | ---: | ---: |
| Graftcode Gateway 1.5.2 via MCP | 22,184 | 6,315 | 3.51× | 71.53% |
| gRPC 1.76.0 generated client | 9,646 | 2,725 | 3.54× | 71.75% |
| Apache Thrift 0.22.0 generated client | 9,646 | 2,725 | 3.54× | 71.75% |

</details>

Each row compares two ways to answer the same request through that caller. The Graftcode count includes the complete serialized MCP result, including its structured copy. The gRPC and Thrift counts cover the returned text field. All three include the verified scan receipt, search result and full selected file. These local interoperability runs measure response payloads with `cl100k_base`. Transport headers, model replies and API invoices are outside the measurement. [Run the three integrations step by step](https://github.com/smavgs/smavgs/blob/main/docs/INTEGRATIONS.md) · [Measured results](https://github.com/smavgs/smavgs/blob/main/benchmarks/inbound.json)

## Original Smavg

The original Python project published a Luau code-history run with **171,156,036 → 277,293 archive bytes** (617.24×, 99.84% saved) and a Kimi catalog with **6,394,079 → 4,685 estimated initial-brief tokens** (1,364.80×, 99.93% fewer before expansion). These are historical upstream measurements on different inputs. [Original archive report](https://github.com/aegiswizard/smavg/blob/45936f7a40bdf55fa76e9806367e1ca63ca31f90/benchmarks/2026-05-11-history-pack-v4.md) · [Original context report](https://github.com/aegiswizard/smavg/blob/45936f7a40bdf55fa76e9806367e1ca63ca31f90/benchmarks/2026-05-11-reliability-pass-v1.md)

Original Smavg is already inside this release. For its standalone source, complete history and original documentation, visit **[github.com/aegiswizard/smavg](https://github.com/aegiswizard/smavg)**.

<p align="center"><a href="https://x.com/XTeamPal"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/smavgs/smavgs/main/assets/tech/x-white.png"><img src="https://raw.githubusercontent.com/smavgs/smavgs/main/assets/tech/x-black.png" width="26" height="26" alt="Avi on X"></picture></a><br><a href="https://x.com/XTeamPal">Avi · @XTeamPal</a></p>
