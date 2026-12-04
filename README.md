<h1 align="center">🐲 Smavg + Smavgs</h1>

<p align="center"><img src="https://raw.githubusercontent.com/smavgs/smavgs/main/assets/smavg-and-smavgs.webp" alt="Smavg + Smavgs by Super ii, with the Sii mark and a pixel dragon. Pack a folder, restore exact files and read less context." width="100%"></p>

**Smavgs by Super ii · [superii.site](https://www.superii.site) · Created by [Avi](https://x.com/XTeamPal)**

## 🐲 Smavg + Smavgs is live ▶️

I built Smavgs to make working with folders, files and AI agents simpler and more efficient.

When you give an agent a large folder to read, it doesn't always need every file straight away. With Smavgs, you can give it a short overview first, then let it retrieve the exact files it needs.

Here is a real example using the four README revisions included in this kit. Reading all four files would use **8,401 tokens**. The initial map used just **86 tokens**. When you also open the complete latest revision, the total comes to **2,153 tokens** — still **74.37% fewer** than reading all four files. You can run the same check on your own folders and see the actual results for yourself.

🔥 **Made for repeated work.** I designed Smavgs for folders you regularly work with, including code revisions, skills, logs, memories and reports. You can measure an archive, create it and restore your original files when you need them. Your source files stay where they are.

📉 **Some results from the original Smavg project.** In one Luau code-history test, the archive went from **171,156,036 to 277,293 bytes** (**617.24×, 99.84% less storage**). A Kimi MCP package catalog went from **6,394,079 estimated source tokens to a 4,685-token initial brief** (**1,364.80×, 99.93% fewer before expansion**). Each result belongs to its own workload. API charges depend on the model, its pricing and the other content you send. [Luau archive report](https://github.com/aegiswizard/smavg/blob/45936f7a40bdf55fa76e9806367e1ca63ca31f90/benchmarks/2026-05-11-history-pack-v4.md) · [Kimi catalog report](https://github.com/aegiswizard/smavg/blob/45936f7a40bdf55fa76e9806367e1ca63ca31f90/benchmarks/2026-05-11-reliability-pass-v1.md)

🤖 **Want to try it with an AI agent?** Give any shell-capable agent this instruction. You can use Codex, Claude Code, Gemini CLI, Kimi, OpenClaw, Hermes or another agent that can download and run local commands.

> Get Smavgs from https://github.com/smavgs/smavgs. Use its verified installer for my computer and run **Smavg Scan** on the included example. Tell me the archive sizes, whether both tools verified it, and how many tokens the brief used.

**Already have the kit?** Open its folder in Terminal and run `./smavgs scan`. You can also ask your agent **“Smavg Scan this folder”** and give it the folder path. When you’ve connected an MCP client, it can call `smavgs_scan` directly. [Connect an agent](#connect-an-agent) · [See the machine-readable receipt](https://github.com/smavgs/smavgs/blob/main/benchmarks/first-scan.json)

<details>
<summary>Install both tools and run the first scan from Terminal</summary>

Copy this line on a supported Mac or GNU/Linux computer with `curl`. My installer downloads the release for your computer, checks its SHA-256, installs both tools in your user data folder and runs the sample. It prints the kit’s path so you can find it again. Later runs reuse the installation. To scan your own folder, add its quoted path after `sh "$starter"`. [Read the installer](https://github.com/smavgs/smavgs/blob/v0.3.0/runtime/get-smavgs.sh)

~~~sh
starter=$(mktemp) && curl -fsSL https://raw.githubusercontent.com/smavgs/smavgs/v0.3.0/runtime/get-smavgs.sh -o "$starter" && sh "$starter"
~~~

</details>

**One download gives you both tools.** I bundled the newer Rust-based `smavgs` and the original `smavg` together so you don’t have to install them separately.

Use `smavgs` to measure how much space a folder saves, create an archive, or give an AI agent a smaller set of files to read. Use `smavg` for the original Work Mode, snapshots, store, daemon and plugins. Both tools work with the same `.smavg` archive format. I’ve also included the Python runtime and both agent servers.

On the four published revisions of the Smavg README, the Rust command stored **32,341 bytes in 4,731 bytes**. That’s **6.84× compression and 85.37% less storage**. I’ve included those exact four files in the download so you can repeat the measurement offline.

[Download both tools](#download-both-tools) · [Run your first check](#run-your-first-check) · [Try your own folder](#measure-your-own-folder) · [Connect an agent](#connect-an-agent) · [See the results](#measured-results)

## Download both tools

I've put both tools into one download, so you only need to choose the package that matches your computer.

**1. Choose your computer.** On a Mac, open **Apple menu → About This Mac** and look for **Chip** or **Processor**. If you see an Apple M-series chip, choose Apple silicon. If you see Intel, choose the Intel version. On Linux, open Terminal and type `uname -m`. Match its output to a download below.

- **Mac with an Apple M-series chip** · [Download for Apple silicon](https://github.com/smavgs/smavgs/releases/download/v0.3.0/smavgs-0.3.0-aarch64-apple-darwin.tar.gz)
- **Mac with an Intel processor** · [Download for Intel Mac](https://github.com/smavgs/smavgs/releases/download/v0.3.0/smavgs-0.3.0-x86_64-apple-darwin.tar.gz)
- **GNU/Linux showing `x86_64`** · [Download for Intel or AMD](https://github.com/smavgs/smavgs/releases/download/v0.3.0/smavgs-0.3.0-x86_64-unknown-linux-gnu.tar.gz)
- **GNU/Linux showing `aarch64`** · [Download for ARM64](https://github.com/smavgs/smavgs/releases/download/v0.3.0/smavgs-0.3.0-aarch64-unknown-linux-gnu.tar.gz)

I’ve included Rust Smavgs, the original Smavg, CPython, the example history files, an offline README and the required license notices. You can use the file tools without an account, API key, compiler or separate Python installation. GitHub’s **Assets** list shows the size of each download and its matching checksum. [Release and checksums](https://github.com/smavgs/smavgs/releases/tag/v0.3.0)

**2. Extract the download.** On Mac, double-click the downloaded `.tar.gz` file in Finder. On Linux, right-click the file and choose **Extract Here**. Some browsers extract downloaded archives automatically.

Open the resulting folder. You should find `smavgs`, `smavg`, `smavg-mcp` and `libexec` inside. Keep these together when you move the kit. The executables use the resources and runtime files alongside them.

**3. Open Terminal in the extracted folder.** On Mac, open Terminal, type `cd` followed by a space, drag the extracted folder into the Terminal window and press Return. On Linux, open the extracted folder and choose **Open in Terminal**.

Copy one command at a time, paste it into Terminal and press Return. The `./` at the beginning tells your computer to run the program from the folder you’re currently in.

~~~sh
./smavgs --version
~~~

You should see `smavgs 0.3.0`. That’s your first confirmation that the Rust executable is working. You can also explore the original commands with `./smavg --help`. To see the same help through the Rust executable, use `./smavgs classic --help`.

<details>
<summary>Verify the download before opening it</summary>

I provide a matching SHA-256 checksum for each release archive. Download the adjacent `.sha256` file from **Assets** and put it beside its matching archive. Open Terminal in that folder.

On Mac, type `shasum -a 256 -c` followed by a space. On Linux, type `sha256sum -c` followed by a space. Add the exact name of the checksum file and press Return. You can drag the file into Terminal to enter its name. A successful check prints the archive name followed by `OK`. If it fails, download the archive and checksum for the same platform and release again.

</details>

## Run your first check

I've included four real revisions of the Smavg README so you can test the archive tools without having to prepare your own files first.

On Mac, you can double-click **First check.command** in Finder. It runs the combined scan and keeps the results visible until you press Return. You can run the same scan from Terminal with this command.

~~~sh
./smavgs scan
~~~

If you’d like to try just the archive-and-restore exercise, run this instead.

~~~sh
./smavgs try
~~~

Smavgs reads the four included README revisions, creates a temporary archive, verifies its checksums, restores the files and compares every restored file against the original. When the exercise finishes, its temporary files are cleaned up automatically. On my Intel Mac, this part of the output looked like this.

~~~text
Original: 32341 bytes
Archive:  4731 bytes
Storage: 6.84x compression, 85.37% saved.
Verified: 4 regular files restored byte for byte. Paths and link targets match.
~~~

- **Original** is the combined size of the four input files.
- **Archive** includes the manifest and everything else needed to restore the files.
- **Storage** gives you the compression ratio and the percentage saved.
- **Verified** tells you all four files matched byte for byte after restoration. Smavgs also checked their paths and link targets.

You only need one archive to pass files between the Rust Smavgs command and the original Smavg command. [Inspect the four upstream revisions and file fingerprints](https://github.com/smavgs/smavgs/blob/main/examples/smavg-history.json)

![Use Smavgs to measure a folder or read one indexed file. Use original Smavg to keep a work session.](https://raw.githubusercontent.com/smavgs/smavgs/main/assets/choose-a-command.png)

## Measure your own folder

Choose a folder containing ordinary files that you recognize. It could be a project folder, a collection of code revisions, documentation, reports or another group of files.

On Mac, type `./smavgs try` followed by a space, drag your chosen folder into Terminal and press Return. On Linux, type the command followed by the quoted path to your folder. You can also try the documentation folder that came with the kit.

~~~sh
./smavgs try ./docs
~~~

**Storage** and **Verified** are the two things I recommend checking first. Storage tells you what happened to the archive size. Verified tells you whether the files could be restored correctly.

Similar files and successive revisions often compress well. A tiny file can grow once you include its filename, checksums and archive manifest. Already-compressed photos may barely change. I want you to see what happens with your actual data, including cases where the archive grows. Leave enough free space for the temporary archive and the restored copy.

## Keep an archive and open it with either command

I’ll show you how to create an archive with one tool, verify it with the other, and then reverse the process. We’ll use the four included README revisions so you can compare the restored files with the originals.

Stay in the extracted package folder. Keep the same Terminal window open because we’ll reuse the `scratch` variable. If you’d like to keep the archive, copy the verified `.smavg` file from that temporary workspace to a folder you normally use.

**1. Make a workspace and create an archive.**

~~~sh
scratch=$(mktemp -d)
./smavgs pack ./examples/smavg-history --out "$scratch/history.smavg"
~~~

Your new archive is `history.smavg` inside the temporary workspace.

**2. Have original Smavg verify and restore the Rust archive.**

~~~sh
./smavg verify "$scratch/history.smavg"
./smavg restore "$scratch/history.smavg" "$scratch/restored"
diff -qr ./examples/smavg-history "$scratch/restored" && printf 'All 4 files match.\n'
~~~

The final line should print **All 4 files match.** Your originals are still in `examples/smavg-history`. To get a human-readable report and see the path to your temporary workspace, run these commands.

~~~sh
./smavg report "$scratch/history.smavg"
printf 'Your files are in %s\n' "$scratch"
~~~

**3. Try the other direction.** This time, original Smavg creates the archive and Rust Smavgs verifies and restores it. Notice that the Rust restore command uses `--out`.

~~~sh
./smavg pack ./examples/smavg-history --out "$scratch/classic.smavg"
./smavgs verify "$scratch/classic.smavg"
./smavgs restore "$scratch/classic.smavg" --out "$scratch/from-classic"
diff -qr ./examples/smavg-history "$scratch/from-classic" && printf 'Both tools restored the same files.\n'
~~~

The final comparison should print **Both tools restored the same files.**

**4. Extract just one file.** Sometimes you only need one particular file. You can extract it directly using its path inside the archive. Here I’m retrieving the earliest README revision.

~~~sh
./smavgs extract "$scratch/history.smavg" 01-01ab2acb92ad.md --out "$scratch/one-readme.md"
~~~

You’ll find that single file at `"$scratch/one-readme.md"`.

## Measure the reading payload on your folder

Saving storage is one part of what I wanted to achieve with Smavgs. The other part is helping you avoid sending an entire collection of files to an AI agent when it only needs a small amount of information.

When you run a scan, Smavgs packs and restores the full directory, then counts the eligible text in the restored snapshot. In the published kit, original Smavg also verifies the archive a second time. The token counter works offline using the bundled `cl100k_base` vocabulary.

- The reading baseline adds up the token counts of eligible UTF-8 text files. Smavgs counts each file separately, up to 8 MiB per file.
- The receipt records how many files were included in the reading count.
- Binary files and the index’s excluded generated directories still take part in the archive check.

Run both lines. The first measures the initial map. The second also opens the complete latest revision.

~~~sh
./smavgs scan ./examples/smavg-history --json
./smavgs scan ./examples/smavg-history --expand 04-45936f7a40bd.md --json
~~~

When you inspect the JSON receipts, compare `storage_bytes` with `reading.payload_tokens`. The example goes from **8,401 to 86 tokens** for the map alone (**97.69×, 98.98% fewer**). With the complete latest file, the total is **2,153 tokens** (**3.90×, 74.37% fewer**). The second receipt includes the exact text it counted.

I prefer showing the actual measurement because every folder is different. The receipt also shows empty or larger results. JSON labels, prompts, reasoning and model output add their own costs to an AI conversation. [First-run receipts](https://github.com/smavgs/smavgs/blob/main/benchmarks/first-scan.json)

## Give an agent one exact file

Imagine asking an AI agent a question about a project containing hundreds of files. The agent might need only one particular document to answer you. You can start by giving it a short map of the folder. Smavgs calls this a **brief**.

An **index** records file paths and fingerprints. **Search** finds a filename. **Expand** retrieves its contents and checks them against the indexed fingerprint. Keep the original source folder available so Smavgs can read the file when you ask for it.

Let’s try the complete exercise using the included README history. Paste this block into Terminal from the extracted package folder.

~~~sh
reading=$(mktemp -d)
./smavgs brief ./examples/smavg-history --budget 140 --out "$reading/map.md"
cat "$reading/map.md"
./smavgs index ./examples/smavg-history --out "$reading/index.json"
./smavgs search "$reading/index.json" 01ab2acb --limit 1
./smavgs expand "$reading/index.json" 01-01ab2acb92ad.md --root ./examples/smavg-history --out "$reading/exact.md"
cmp ./examples/smavg-history/01-01ab2acb92ad.md "$reading/exact.md" && printf 'Exact file verified.\n'
~~~

The first command after `mktemp` writes the brief to `map.md` with a budget of 140. The next steps show the map, build `index.json` and search for the revision with `01ab2acb` in its name. You should see its path and SHA-256 fingerprint. The final comparison prints **Exact file verified.** after checking the retrieved bytes against the original.

If a source file changes, build a fresh index before retrieving the new version. Keep the index and your output outside the input folder.

## Connect an agent

You can give a shell-capable agent the two paths below, or connect an MCP-compatible client directly to the Smavgs server.

**With a shell-capable agent**, start by printing the full path to the executable and the folder you want it to read. Run this from the extracted package folder.

~~~sh
printf 'Program: %s/smavgs\nFolder: %s/examples/smavg-history\n' "$PWD" "$PWD"
~~~

Copy the two paths and paste them into your agent along with this request.

> Use the Smavgs program to make a short map of this folder. Find the file with 01ab2acb in its name, expand that file using the recorded fingerprint, and tell me its first heading.

Your agent needs access to the program and the folder you specify. Its permission settings depend on the host.

**With an MCP-compatible agent**, open its local server configuration and add the entry below. MCP stands for Model Context Protocol. It lets your client discover and call tools. Replace both example paths with the paths you printed, save and reconnect. The `--root` argument limits the native file tools to that project folder.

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

Once connected, you can ask the client to run `smavgs_scan` for the combined check. To retrieve one file, it can call `smavgs_brief` for a map, `smavgs_search` for a path and fingerprint, and `smavgs_expand` for the exact contents.

Already using an original Smavg workflow? Select the `smavg-mcp` executable alongside `smavgs` with no additional arguments. It exposes the original workflow and storage tools. I’ve included both MCP servers in the download. [Shell, JSON, TOML and localhost setup](https://github.com/smavgs/smavgs/blob/main/docs/AGENTS.md)

## Choose how your agent connects

I wanted to give you a few ways to integrate Smavgs, depending on what you’re already using.

- **CLI** · Start here to run the tools yourself. Use `./smavgs scan` for the combined check, `./smavg scan FOLDER` for the original repetition inventory, and `./smavg report` or `./smavg status` to inspect saved activity.
- **MCP** · Let your client launch `./smavgs mcp --root FOLDER` to call the native scan, brief, search and expansion tools. The sibling `./smavg-mcp` serves the original Work Mode, storage, daemon and plugin tools.
- **Skill** · I’ve included `share/smavgs/SKILL.md` so you can teach a shell-capable agent what “Smavg Scan” means, which counters to report and how to retrieve an exact file. [Read the combined skill](https://github.com/smavgs/smavgs/blob/main/runtime/SKILL.md)
- **Plugin** · Package original Smavg instructions and MCP configuration for an agent host. The exercise below builds and verifies a sample plugin.
- **Daemon** · Keep scan reports with the optional background helper. You can start with a single pass and inspect its status. The one-command scan also works on its own.

<details>
<summary>Try the original daemon and plugin once on the public sample</summary>

Paste this block from the extracted folder. The daemon runs once on the four included revisions and writes its report into a temporary workspace. The plugin records the paths to your installed Smavg command and bundled Python interpreter.

~~~sh
agent_work=$(mktemp -d)
./smavg daemon once --root "$PWD/examples/smavg-history" --daemon-dir "$agent_work/daemon" --max-depth 0 --max-dirs 2 --no-surfaces --no-workflows
./smavg daemon status --daemon-dir "$agent_work/daemon"
./smavg plugin build --out-dir "$agent_work/plugin" --smavg-command "$PWD/smavg" --python "$PWD/libexec/python/bin/python3"
./smavg plugin verify --path "$agent_work/plugin"
~~~

The last command reports how many plugin checks passed. If you move the kit, rebuild the plugin using its new paths.

</details>

## Use original Smavg Work Mode

I kept Work Mode in the combined release so you can control what an agent receives over the course of a task. Work Mode keeps a receipt of what Smavg supplied. You start a session with a source folder, a task and a budget, then expand files as the work progresses.

Let’s try that with the included README history. Run these commands from the extracted package folder.

~~~sh
session_dir=$(mktemp -d)
./smavg work start --source ./examples/smavg-history --task "Read the earliest Smavg README" --id first-read --budget 240 --work-dir "$session_dir/work" --tasks-dir "$session_dir/tasks"
./smavg work expand 01-01ab2acb92ad.md --work-id first-read --work-dir "$session_dir/work" --out "$session_dir/earliest.md"
cmp ./examples/smavg-history/01-01ab2acb92ad.md "$session_dir/earliest.md" && printf 'Work Mode retrieved the original bytes.\n'
./smavg work end --work-id first-read --work-dir "$session_dir/work" --ledger "$session_dir/benefits.jsonl" --out "$session_dir/report.md"
cat "$session_dir/report.md"
~~~

The first command after `mktemp` starts a session called `first-read` with a budget of 240. The next retrieves the earliest README, and `cmp` checks it against the original. Look for **Work Mode retrieved the original bytes.**

Ending the session writes its report and ledger into your temporary folder. The final `cat` displays the setup and expansion estimates. Your agent’s full conversation and your provider’s bill are separate measurements. I’ve also included the original offline user manual, CLI reference, MCP guide and plugin instructions in `share/smavg/`.

## Measured results

I’ve included measurements from several real workloads so you can inspect the inputs and repeat the comparisons. The first chart shows how much storage each archive used. The table also includes the amount of information returned to an agent.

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

### What the upgrade saved on the same input

Using the same four README revisions, original Smavg reduced the source from **32,341 to 14,650 bytes**, saving **54.70%**. Rust Smavgs packed those same files into **4,731 bytes**. The Rust archive used **67.71% less space than the original Smavg archive** (3.10×), saving **85.37%** against the source files (6.84×). Both implementations restored all four files exactly.

For comparison, ZIP used 13,964 bytes and tar.xz used 3,948 bytes. The original Smavg encoder records the source path and timestamp, so its archive size can vary slightly between runs. [Read all four archive comparisons as text](https://github.com/smavgs/smavgs/blob/main/benchmarks/README.md#storage)

![Complete archive sizes in bytes for Smavg README revisions, Rust source, technical guides and one small Python file. Columns compare the source, original Smavg, Rust Smavgs, ZIP and tar.xz.](https://raw.githubusercontent.com/smavgs/smavgs/main/assets/archive-comparison.png)

### What the agent actually received

I also measured how much text an agent needed to retrieve one specific Rust file. Opening all 11 source files returned **25,307 tokens**. The brief used 199, the filename search used 60, and the complete verified `contract.rs` used 1,708. Together, that’s **1,967 tokens**, or **92.23% fewer** (12.87×).

A caller that already knows the path and fingerprint can fetch the complete file directly for 1,708 tokens. I counted MCP tool-result text with `cl100k_base`. Request overhead, other messages, model replies and API billing are separate.

### Where an archive grows

In one test, a **62-byte** `__init__.py` file from the original Python package took **547 bytes** in its own Smavgs archive. The manifest and checksums took more space than the contents of the file.

That’s why I measure the complete archive. You can inspect the sizes for both Smavg implementations, ZIP and tar.xz, download the machine-readable results, and run the measurement script yourself. [Benchmark method and all comparisons](https://github.com/smavgs/smavgs/blob/main/benchmarks/README.md) · [Exact measurements](https://github.com/smavgs/smavgs/blob/main/benchmarks/proof.json)

## Call a Python function

I’ve included an example electricity tariff function to show how another application can call code through Smavgs. You can select just one method that you’ve reviewed and want to make available to a caller. In this example the function charges 0.24 per kWh, so 250 kWh comes to 60.0.

~~~sh
module_dir=$(mktemp -d)
./smavgs expose ./examples/energy.py --root ./examples --only Energy.bill_for --out "$module_dir/energy.json"
./smavgs describe "$module_dir/energy.json" Energy.bill_for
./smavgs call "$module_dir/energy.json" Energy.bill_for --root ./examples --args '{"kwh":250}'
~~~

The first command after `mktemp` creates a callable definition for `Energy.bill_for`. The next shows its contract, and the last calls it with your argument. The reply contains `{"kwh":250.0,"total":60.0}`.

You can also use `./smavgs clients` to generate a typed Python client or a Node.js client with TypeScript declarations. The file tools and server run in native Rust. Callable Python code runs locally with the caller’s permissions, so choose functions you understand and trust. [Callable modules, generated clients, HTTP, WebSocket and zstd](https://github.com/smavgs/smavgs/blob/main/docs/MODULES.md)

## If something looks wrong

My suggestion is to start with the included example whenever you’re troubleshooting. Once that works, try your own folder.

- **“No such file” after typing `./smavgs`** · Run `pwd` and `ls` to see where you are and which files are available. Open the extracted folder containing both executables and `libexec`, then try again.
- **“Bad CPU type” or “Exec format error”** · Check your Mac’s chip in **About This Mac**, or run `uname -m` on Linux. Match it to one of the four downloads above.
- **A system download warning appears** · Check that the archive came from the official release and verify its SHA-256. On a managed computer, follow your administrator’s rules for downloaded programs.
- **An output already exists** · Use a fresh `mktemp -d` workspace or a different destination. Keep the original file so you can compare the result.
- **Smavg cannot start its bundled interpreter** · Extract the complete platform archive. Both commands use the runtime and manuals alongside them.
- **Storage grew, or your percentage differs** · Check the original and archive sizes for your folder. Small files, unrelated content, existing compression and archive metadata all affect the result.

## Technology stack

![Rust and Cargo, Python and SQLite, Node.js and TypeScript, MCP and JSON, Tokio and Zstandard, Git and GitHub Actions.](https://raw.githubusercontent.com/smavgs/smavgs/main/assets/technology-stack.png)

**What’s inside the download?** I use Rust for the native Smavgs archive and file tools. CPython runs original Smavg and the optional callable Python modules. Original Smavg uses SQLite for its local store.

For the native service, I use Tokio and Axum for local HTTP and WebSocket calls. The service supports JSON-RPC, MCP and Zstandard for compressed message bodies. The archive implementation uses XZ, DEFLATE and SHA-256. The combined scan counts tokens offline with tiktoken-rs and the embedded `cl100k_base` vocabulary.

**For integrations and contributors.** Smavgs generates Python clients and JavaScript clients with TypeScript declarations for Node.js. Cargo builds the native executable. Git pins the original Smavg revision, and GitHub Actions builds and tests each platform package. [Dependencies](https://github.com/smavgs/smavgs/blob/main/Cargo.toml) · [Official marks and sources](https://github.com/smavgs/smavgs/blob/main/docs/TECHNOLOGIES.md)

## Engineering reference

If you’re building on Smavgs, I’ve grouped the technical references by the job you want to do.

- **Archive and restore** · `pack`, `verify`, `extract` and `restore` use the original `SMAVG001` container. The Rust reader handles v2, v3 and v4 history families. The reference explains paths, symlinks, modes and limits. [Archive format](https://github.com/smavgs/smavgs/blob/main/docs/FORMAT.md)
- **File access** · `brief` produces a budgeted map. `index`, `search` and `expand` give callers verified file access. [Agent interfaces](https://github.com/smavgs/smavgs/blob/main/docs/AGENTS.md)
- **Serving and clients** · `mcp` uses standard input and output. `serve` runs a loopback service in user space. `expose`, `describe`, `call` and `clients` work with a source-pinned contract. [Module guide](https://github.com/smavgs/smavgs/blob/main/docs/MODULES.md)
- **Original workflows** · `./smavg --help` lists snapshots, the persistent store, Work Mode, daemon, plugin and agent workflows. The standard-library core ships with the kit. Optional semantic-model dependencies and Linux FUSE support have their own system and dependency requirements. [Upstream feature and dependency reference](https://github.com/aegiswizard/smavg/blob/45936f7a40bdf55fa76e9806367e1ca63ca31f90/pyproject.toml)

<details>
<summary>Build both tools from source and run the release checks</summary>

If you’d like to build both tools yourself, you’ll need stable Rust, a C compiler, Git, Python 3.12+ and Node 22+ for the integration suite. Clone the repository with its submodules to fetch the exact original Smavg implementation. The packaging command verifies the CPython download and brings both executables, both MCP entry points and their resources together in one archive.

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

The final check extracts and moves the package, uses a clean home directory and a PATH without a system Python, runs both archive directions, and calls both MCP servers and a typed Python receiver. To run the 100 original Smavg tests with the bundled interpreter, add `--original-tests compat/smavg/tests` to that final command. [Release build and tests](https://github.com/smavgs/smavgs/actions/workflows/release.yml)

</details>

## Project policies

- Check the licensing terms and credit requirements before using, modifying or redistributing the project. [License](https://github.com/smavgs/smavgs/blob/main/LICENSE)
- If you’d like to propose a change or contribute code, start with the contributor guide. [Contributing](https://github.com/smavgs/smavgs/blob/main/CONTRIBUTING.md)
- Please follow the code of conduct when participating in the project community. [Code of conduct](https://github.com/smavgs/smavgs/blob/main/CODE_OF_CONDUCT.md)
- To report a vulnerability privately, use the contact route in the security policy. [Security](https://github.com/smavgs/smavgs/blob/main/SECURITY.md)

## Credit and reuse

I want you to be able to use Smavgs in your own projects, adapt it to your needs and share it with others. You can use, modify, host and redistribute Smavgs under the **Smavgs Attribution License 1.0**. Please keep the required credit visible from first use in your help output, About section or documentation. For personal and internal use, you can retain the built-in credit or the accompanying notice.

The original Smavg code, Super ii materials and bundled dependencies have their own notices and licensing terms. You can display the project and creator information at any time by running `./smavgs credits`. [License](https://github.com/smavgs/smavgs/blob/main/LICENSE) · [Upstream notices](https://github.com/smavgs/smavgs/blob/main/NOTICE)

**Smavgs by Super ii · [superii.site](https://www.superii.site) · Created by [Avi](https://x.com/XTeamPal)**

## Call Smavgs from Graftcode, gRPC or Apache Thrift

I wanted to see how well Smavgs would work when another application needed to retrieve one document from a folder. For all three tests, I gave the client the same task a demo-day visitor can try. **Get the latest of four Smavg README revisions and verify the exact file.**

### The Graftcode Gateway test

I used **Graftcode Gateway 1.5.2** to host a `ProjectContext` service. The client asked for the latest README. The gateway passed the request to its receiver, which called the native Smavgs tools to scan the folder, find the right revision and retrieve its contents. Original Smavg independently verified the archive during the scan. I checked the returned file against its SHA-256 fingerprint.

### Testing the same idea with gRPC and Apache Thrift

I then repeated the exercise with generated clients for gRPC, which originated at Google, and Apache Thrift, originally developed at Facebook. I kept the request and the four files the same so I could measure what each caller received.

![Result tokens for Graftcode Gateway, gRPC and Apache Thrift. Counts and baselines are given below.](https://raw.githubusercontent.com/smavgs/smavgs/main/assets/inbound-results.png)

<details>
<summary>Read the caller measurements as text</summary>

| Local caller | Open all four files | Scan + search + one exact file | Ratio | Fewer result tokens |
| --- | ---: | ---: | ---: | ---: |
| Graftcode Gateway 1.5.2 via MCP | 22,184 | 6,315 | 3.51× | 71.53% |
| gRPC 1.76.0 generated client | 9,646 | 2,725 | 3.54× | 71.75% |
| Apache Thrift 0.22.0 generated client | 9,646 | 2,725 | 3.54× | 71.75% |

</details>

**What do these numbers mean?** Each row compares opening all four files with asking the same caller for a scan, a search and one complete verified file. Graftcode Gateway returned **22,184 → 6,315 tokens** (**71.53% fewer**). gRPC and Apache Thrift each returned **9,646 → 2,725 tokens** (**71.75% fewer**).

I counted the complete serialized MCP result for Graftcode, including its structured copy. For gRPC and Thrift, I counted the returned text field. All three totals include the scan receipt, search result and complete selected file. These are `cl100k_base` counts of response content. Transport headers, model replies, other conversation messages and API invoices are outside that measurement.

You can use the same three operations from your own gateway or application. Your receiver finds and verifies the file, and your caller gets the exact document it asked for. I’ve included the integration steps, runnable examples and measured results so you can repeat the test. [Run the three integrations step by step](https://github.com/smavgs/smavgs/blob/main/docs/INTEGRATIONS.md) · [Measured results](https://github.com/smavgs/smavgs/blob/main/benchmarks/inbound.json)

## Original Smavg

I included original Smavg in this kit so you can keep using its tools and exploring its history. The original project also published two measurements on larger inputs.

- In a Luau code-history test, **171,156,036 bytes** became a **277,293-byte archive** (**617.24× compression, 99.84% less storage**). [Original archive report](https://github.com/aegiswizard/smavg/blob/45936f7a40bdf55fa76e9806367e1ca63ca31f90/benchmarks/2026-05-11-history-pack-v4.md)
- In a Kimi MCP package catalog, **6,394,079 estimated source tokens** became a **4,685-token initial brief** (**1,364.80×, 99.93% fewer before expansion**). [Original context report](https://github.com/aegiswizard/smavg/blob/45936f7a40bdf55fa76e9806367e1ca63ca31f90/benchmarks/2026-05-11-reliability-pass-v1.md)

If you’d like to use original Smavg on its own, you’ll find its standalone source, complete history and original documentation here. **[github.com/aegiswizard/smavg](https://github.com/aegiswizard/smavg)**

<p align="center"><a href="https://x.com/XTeamPal"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/smavgs/smavgs/main/assets/tech/x-white.png"><img src="https://raw.githubusercontent.com/smavgs/smavgs/main/assets/tech/x-black.png" width="26" height="26" alt="Avi on X"></picture></a><br><a href="https://x.com/XTeamPal">Avi · @XTeamPal</a></p>
