# Release measurements · December 2, 2026

The [raw JSON receipt](2026-12-02.json) and [runner](../scripts/proof.py) are published with the code. The [Graftcode integration receipt](../examples/graftcode/receipt.json) captures a separate live Node → Gateway → Python → Rust call.

## Reproduce

~~~sh
cargo build --release --locked
python3 scripts/proof.py --bin target/release/smavgs
~~~

The runner fetches seven public rules at a pinned revision and verifies every SHA-256. For an offline repeat, pass `--corpus PATH` to a previously verified folder. It builds each archive, restores the Smavgs output, compares all seven originals, performs a real index search and exact expansion, negotiates discovery through the stdio tool dispatcher, and executes `sqrt(81)`. [Pinned upstream tree](https://github.com/grft-dev/graftcode/tree/222320e695a95100e3b153f9c2fed0085a547d82/rules)

## Storage

| Representation | Complete bytes | How it was produced |
| --- | ---: | --- |
| Original files | 130,217 | Sum of seven original byte lengths |
| Smavgs | 8,758 | Native archive including path index, metadata and checksums |
| ZIP | 55,081 | One DEFLATE level-9 record per file |
| tar.xz | **7,944** | One deterministic USTAR stream compressed with XZ preset 6 |
| Independent 15-byte note | 496 | Whole Smavgs archive, a 481-byte increase |

The related corpus shrank by **93.27%** versus original bytes. tar.xz produced the smallest archive on this input. Smavgs adds the ability to inspect, verify, extract and reuse that material through the same local agent tool.

## Context and tool discovery

For the file experiment, an agent needs the exact Claude rules at the end. The text estimator counts contiguous alphanumeric-or-underscore runs and each other non-whitespace character. A 160-token budget produced a 148-token map. The verified file costs 4,795 estimated tokens; all seven source texts total 33,754.

For discovery, the 31 methods wrap distinct operations in Python’s standard `math` library. The entire full catalog cost 7,824 minified UTF-8 result bytes. Compact discovery cost 1,669 bytes for the bootstrap tools, 456 for the method catalog and 300 for the selected `sqrt` schema. **2,425 bytes total, a 69.01% reduction for this lookup.** Asking for more schemas changes the result. The benchmark includes all four ordinary file tools in both catalogs.

| Context the baseline would actually read | Eager files + full tools | Map, expand + full tools | Eager files + compact tools | Map, expand + compact tools |
| --- | ---: | ---: | ---: | ---: |
| Cross-editor audit, seven variants | 36,501 | 7,690 | 34,747 | **5,936** |
| Ordinary agent, one editor | 7,542 | 7,690 | **5,788** | 5,936 |

All four cells use the same local text estimator on file text and discovery result objects. Search receipts, requests, final call results, message framing, provider tokenization and caching are outside the table. The two combined task comparisons yielded **83.74%** and **21.29%** less estimated context respectively. On the one-editor case the map itself adds 148 estimated tokens. A harness that already knows the file can skip it.

## Wire body and executable size

The formatted callable contract was 14,053 UTF-8 bytes. A real zstd level-3 body was 1,054 bytes and decompressed to the original SHA-256. Headers and packet framing add overhead. This measurement is independent of prompt tokens and archive size.

The tested Intel macOS release executable was 3,080,700 bytes. The vendor’s Intel Gateway executable measured 134,346,784 bytes and hosts additional language runtimes and services. These are bare executable sizes. The Rust receiver path also requires a Python interpreter when invoking Python. The receipt records 25 local CLI-startup observations and the binary’s exact size; timing varies by system.

## Earlier Smavg evidence

Original Smavg published separate measurements for code histories, context, repeat tasks and tool catalogs. Its private-fleet totals used different inputs and access patterns. Compare release receipts with the same corpus, requested file and discovery strategy. [Original benchmark report](https://github.com/aegiswizard/smavg/blob/45936f7a40bdf55fa76e9806367e1ca63ca31f90/BENCHMARKS.md)
