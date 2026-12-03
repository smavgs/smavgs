# 🐲 Smavg + Smavgs 0.3.0

**Smavgs by Super ii · [superii.site](https://www.superii.site) · Created by [Avi](https://x.com/XTeamPal)**

Choose one archive under **Assets** for your Mac or GNU/Linux machine. Extract it, open Terminal in the extracted folder, and run `./smavgs scan`. The same folder contains original `smavg`, Rust `smavgs`, `smavg-mcp`, a private CPython runtime and four published revisions of the original Smavg README used for the first measurement.

- Four README revisions occupied **32,341 bytes**. Rust packed them into **4,731 bytes** (**6.84×, 85.37% saved**) and restored each one exactly. Original Smavg used 14,650 bytes in this run. tar.xz used 3,948 bytes.
- The new one-command scan runs both implementations and counts a real initial brief with the offline cl100k_base tokenizer. The four files counted 8,401 tokens in full, 86 as an initial brief and 2,153 with the latest file expanded.
- An official local Graftcode Gateway called the kit and returned the latest README exactly. The full result comparison was 22,184 → 6,315 tokens (71.53% fewer). Generated gRPC and Apache Thrift clients returned 9,646 → 2,725 tokens (71.75% fewer). [Reproduce the inbound calls](https://github.com/smavgs/smavgs/blob/main/docs/INTEGRATIONS.md)
- Both archive directions are checked. Rust restores original Smavg archives and original Smavg restores the Rust archive.
- A real MCP read of one Rust source file used **1,967 tool-result tokens** with a brief, search and exact expansion. Reading all eleven files used **25,307 tokens**. That is **12.87×**, or **92.23% fewer tool-result tokens**.
- Each platform build extracts and moves its own archive, uses an empty home and a PATH without a system Python, and exercises both CLIs, both MCP servers, exact expansion and a typed function call.

[First-run guide and all four downloads](https://github.com/smavgs/smavgs#download-both-tools) · [Results, baselines and runner](https://github.com/smavgs/smavgs/blob/main/benchmarks/README.md) · [Exact original Smavg repository](https://github.com/aegiswizard/smavg)
