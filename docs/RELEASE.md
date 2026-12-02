**Smavgs by Super ii · [superii.site](https://www.superii.site) · Created by [Aegis Wizard (Roman Mataru)](https://x.com/XTeamPal)**

This first Rust release includes verified Smavg archives, bounded context maps, compact MCP discovery, a loopback HTTP/WebSocket server, and typed Python and Node clients.

* All seven public Graftcode rule files restored exactly after packing 130,217 bytes into 8,758 bytes. The original Python archive occupied 55,414 bytes on that corpus. The 31-method discovery example transferred 2,425 bytes to list tools and retrieve one schema, compared with 7,824 bytes for full discovery.
* The original Python reader restored the Rust archive. Rust restored all 16 files in fixtures produced by the Python v2, v3 and v4 family encoders.
* On Intel macOS, 10,000 warm loopback calls to a pinned Python receiver measured 0.636 ms median and 0.775 ms p95. The first call took 302.8 ms.
* A Node client successfully called the real Graftcode Gateway v1.5.2, which invoked the Python receiver and returned a Rust-generated brief.

Download the archive for your processor and OS and verify its accompanying SHA-256 before extraction. Each package contains the executable and license notices. For a source build, clone the repository and run `cargo install --locked --path .`. The original Python project is available with `git submodule update --init`.

[Quick start](https://github.com/smavgs/smavgs#try-it-on-your-own-folder) · [Agent setup](https://github.com/smavgs/smavgs/blob/main/docs/AGENTS.md) · [Measurement and baselines](https://github.com/smavgs/smavgs/blob/main/benchmarks/README.md) · [Graftcode demo](https://github.com/smavgs/smavgs/tree/main/examples/graftcode)
