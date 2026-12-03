# Technologies in Smavg + Smavgs

The technology illustration uses original marks from the projects listed below. The marks identify the software used by this distribution. The projects and their owners retain their respective rights.

| Technology | Role | Source of artwork |
| --- | --- | --- |
| Rust | Native executable, archive and file operations | [Official gear logo](https://rust-lang.org/logos/rust-logo-blk.svg) |
| Python | The kit includes CPython for original Smavg and callable functions | [Python Software Foundation mark](https://www.python.org/static/favicon.ico) · [Logo usage](https://www.python.org/community/logos/) |
| SQLite | Original Smavg keeps its local store metadata in SQLite | [SQLite project logo](https://sqlite.org/images/sqlite370_banner.svg) |
| Model Context Protocol | The kit provides native and original Smavg MCP servers | [Protocol project mark](https://github.com/modelcontextprotocol/modelcontextprotocol/blob/a9a45238191648195b4ebff61afe88d9dfdc0a8b/docs/favicon.svg) |
| Node.js | The generated JavaScript client runs on Node.js | [Node.js project icon](https://github.com/nodejs/nodejs.org/blob/01d7a76cb8f154e5b1ee2ce206e3c3bd806b552d/apps/site/public/static/logos/jsIconGreen.svg) |
| TypeScript | The JavaScript client ships with typed declarations | [Microsoft’s TypeScript artwork](https://github.com/microsoft/TypeScript-Website/blob/bfee36f956e2f15cc48b5a10516dfd857a1607ba/packages/typescriptlang-org/static/branding/ts-logo-128.svg) · [Brand guidance](https://www.typescriptlang.org/branding/) |
| Tokio | The native HTTP and WebSocket service runs on Tokio and Axum | [Tokio project mark](https://github.com/tokio-rs/website/blob/71cdb3858fbb943843e8cf0e8baf547fe22180f7/public/img/icons/tokio.svg) |
| JSON | Contracts and JSON-RPC messages use JSON | [JSON.org mark](https://www.json.org/img/json160.gif) |
| Zstandard | Clients can negotiate compressed service message bodies | [Zstandard project artwork](https://github.com/facebook/zstd/blob/f8ebfae68b2658320d7be249a695ad8795afacbd/doc/images/zstd_logo86.png) |
| Cargo | Builds the Rust executable and runs the native tests | [Cargo book artwork](https://github.com/rust-lang/cargo/blob/6689a7ea0f0ec976dafd608b3ed1628b9fc04200/doc/book/src/images/Cargo-Logo-Small.png) |
| Git | Records source history and pins the original Smavg submodule | [Official Git icon](https://github.com/git/git-scm.com/blob/7c14bc13eee3f1dc165e928e5c2781e5391702a6/static/images/logos/downloads/Git-Icon-1788C.svg) |
| GitHub | GitHub Actions runs the release workflow on four native runners | [GitHub Invertocat artwork](https://brand.github.com/GitHub_Logos.zip) |

The Rust Foundation owns the Rust and Cargo artwork and publishes it under Creative Commons Attribution. Jason Long designed the Git logo and licensed it under Creative Commons Attribution 3.0 Unported. The guide scales the original marks to fit their tiles. [Rust artwork and trademark policy](https://rustfoundation.org/policy/rust-trademark-policy/) · [Git artwork credit](https://git-scm.com/community/logos) · [Git artwork license](https://creativecommons.org/licenses/by/3.0/)

The cover shows the original Super ii mark. The X icon at the end of the guide links to Avi’s profile and comes from the official X brand download. [Super ii mark](https://github.com/smavgs/super-ii/blob/main/public/brand/super-ii-logo.png) · [X brand toolkit](https://about.x.com/en/who-we-are/brand-toolkit)

The Rust dependency list, original Python store and build workflow show where the technologies appear in the project. [Rust dependencies](../Cargo.toml) · [Original SQLite store](https://github.com/aegiswizard/smavg/blob/45936f7a40bdf55fa76e9806367e1ca63ca31f90/src/smavg/store.py) · [Native release builds](https://github.com/smavgs/smavgs/actions/workflows/release.yml)

The native scan uses tiktoken-rs with embedded cl100k_base data. The optional integration checks exercise Graftcode Gateway, gRPC and Apache Thrift as callers. [Tokenizer notices](../licenses/TOKENIZER.txt) · [Integration guide](INTEGRATIONS.md)
