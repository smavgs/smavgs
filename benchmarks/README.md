# Reproduce the Smavg + Smavgs measurements

The v0.3.0 runner measures complete files and actual tool replies. Each archive case verifies all paths and bytes after restoration. It also has each bundled implementation read the other’s archive. [Raw measurements](proof.json) · [Runner](../scripts/proof.py) · [Upstream revision hashes](../examples/smavg-history.json)

## Storage

![Complete archive sizes for four real inputs. The data are also available as text below.](https://raw.githubusercontent.com/smavgs/smavgs/main/assets/archive-comparison.png)

<details>
<summary>Read or copy the archive sizes in bytes</summary>

| Input | Files | Original bytes | Original Smavg | Rust Smavgs | ZIP level 9 | tar.xz level 6 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Published Smavg README history | 4 | 32,341 | 14,650 | 4,731 | 13,964 | 3,948 |
| Smavgs Rust source | 11 | 87,025 | 29,320 | 21,747 | 28,473 | 20,968 |
| Smavgs technical guides | 3 | 8,592 | 5,421 | 4,799 | 4,682 | 4,040 |
| Original Smavg package initializer | 1 | 62 | 804 | 547 | 184 | 220 |

</details>

The first input is four distinct published versions of the original Smavg README, from `01ab2acb` through `45936f7a`, ordered oldest first. Each revision has its own upstream commit, byte count and SHA-256. The next inputs are the complete `src/` folder and the three technical guides `AGENTS.md`, `FORMAT.md` and `MODULES.md` from Smavgs commit `634cabac`. The small file is `src/smavg/__init__.py` in the bundled original. [Smavg README history](https://github.com/aegiswizard/smavg/commits/45936f7a40bdf55fa76e9806367e1ca63ca31f90/README.md) · [Pinned Rust source](https://github.com/smavgs/smavgs/tree/634cabac3b47465f5ecd7884c59d48675ae1bdfd/src) · [Pinned original Smavg file](https://github.com/aegiswizard/smavg/blob/45936f7a40bdf55fa76e9806367e1ca63ca31f90/src/smavg/__init__.py)

The runner materializes ordinary files with mode 0644, compares the complete Smavgs archive to the sum of the original byte lengths, and checks restored paths and bytes. ZIP uses per-file DEFLATE at level 9. tar.xz uses a deterministic USTAR stream and XZ preset 6. Original Smavg records its source path and creation time, so its exact archive length can vary slightly on a rerun. Rust’s receipt includes the SHA-256 of the complete archive.

The three Rust archive savings were **85.37%**, **75.01%** and **44.15%**. On the same original inputs, the Rust archives occupied **67.71%**, **25.83%** and **11.47%** less space than the original Smavg archives in this run. tar.xz produced the smallest archive for the first three workloads. A single 62-byte input grew to 547 bytes with Smavgs.

## Agent reading and tool discovery

The task locates the Rust function that verifies the receiver source. The eager path opens all 11 files. The guided path requests a 140-token-budget map, searches for `contract.rs` once, then expands the matching file in full using its SHA-256. Every expansion is checked against the original bytes. The runner counts each MCP result’s `content[0].text` using tiktoken 0.12.0 and `cl100k_base`.

- All expansions returned **25,307 tokens**. The map, search and verified file returned **199 + 60 + 1,708 = 1,967 tokens**. That is **12.87×**, or **92.23% fewer tool-result tokens**. A caller with the exact path and fingerprint can skip discovery. Additional searches and expansions increase the total.
- For a separate 31-method math module, listing every schema used **8,102 compact UTF-8 result bytes**. Compact listing, the catalog and the selected schema used **1,947 + 456 + 300 = 2,703 bytes**, **3.00×** or **66.64% fewer**. The runner called the selected square-root method with 81 and checked the returned 9.
- The serialized contract occupied **14,053 bytes**. zstd level 3 produced **1,054 bytes** and the native CLI verified the decoded body, **13.33×** or **92.50% less**. This measures one body before transport headers.

Each percentage has its own denominator. Tool-result counts exclude the rest of a conversation, request framing, model output and provider pricing.

The native scan on the four README revisions counts plain UTF-8 text with embedded `cl100k_base`. It reports both the initial brief and the cost of opening an exact file. The inbound integration receipts count the actual result representation returned by each caller. [Combined scan receipts](first-scan.json) · [Inbound caller receipts](inbound.json) · [Run the gateway checks](../docs/INTEGRATIONS.md)

Version 0.2.0 listed a smaller native tool catalog. Its full versus selected method-discovery comparison was 7,824 → 2,425 MCP result bytes (3.23×, 69.01% fewer). Version 0.3.0 adds the scan tool to both discovery paths. [Earlier receipt](https://github.com/smavgs/smavgs/blob/v0.2.0/benchmarks/proof.json)

## Reproduce

For the storage check people can run directly, open the extracted kit and run `./smavgs try`. For the full comparison, clone this source repository with its submodule and history, and have the combined kit extracted locally. The following commands are for measurement contributors. Enter the **source checkout** first. Substitute the real path to the extracted `smavgs` executable on the final line.

~~~sh
python3 -m venv .bench-venv
.bench-venv/bin/python -m pip install 'tiktoken==0.12.0'
.bench-venv/bin/python scripts/proof.py --bin /absolute/path/to/kit/smavgs --checkout .
~~~

The default run validates the four included snapshots against their pinned checksums. Add `--fetch` to retrieve and verify the published README bytes from the original Smavg repository. The tokenizer may fetch its vocabulary on first use. Repeat counts use a cached vocabulary. The checkout supplies the pinned Rust files and original initializer. [Tokenizer implementation](https://github.com/openai/tiktoken)

## Local call latency

The release build on one Intel Mac completed 10,000 warm loopback calls to `Energy.calculate_bill`. Its median was **0.639 ms** and its p95 was **0.817 ms**. The first call, including receiver startup, was **395.0 ms**. Direct Python measured 0.975 microseconds median. A persistent plain Python HTTP receiver measured 0.544 ms median. These timings depend on the host and workload. [Latency receipt](latency-macos-intel.json) · [Latency runner](../scripts/latency.py)
