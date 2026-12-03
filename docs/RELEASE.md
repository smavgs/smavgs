# 🐲 Smavg + Smavgs 0.2.0

**Smavgs by Super ii · [superii.site](https://www.superii.site) · Created by [Aegis Wizard (Roman Mataru)](https://x.com/XTeamPal)**

Choose one archive under **Assets** for your Mac or GNU/Linux machine. Extract it, open Terminal in the extracted folder, and run `./smavgs try`. The same folder contains original `smavg`, Rust `smavgs`, `smavg-mcp`, a private CPython runtime and the twelve public Super ii README revisions used for the first measurement.

- Twelve README revisions occupied **133,029 bytes**. Rust packed them into **9,888 bytes**, a **13.45× ratio and 92.57% saving**, and restored every file exactly. tar.xz used 9,104 bytes on the same input.
- Both archive directions are checked. Rust restores original Smavg archives and original Smavg restores the Rust archive.
- A real MCP read of one Rust source file used **1,967 tool-result tokens** with a brief, search and exact expansion. Reading all eleven files used **25,307 tokens**. That is **12.87×**, or **92.23% fewer tool-result tokens**.
- Each platform build extracts and moves its own archive, uses an empty home and a PATH without a system Python, and exercises both CLIs, both MCP servers, exact expansion and a typed function call.

[First-run guide and all four downloads](https://github.com/smavgs/smavgs/tree/main/guide#download-both-tools) · [Results, baselines and runner](https://github.com/smavgs/smavgs/blob/main/benchmarks/README.md) · [Exact original Smavg repository](https://github.com/aegiswizard/smavg)
