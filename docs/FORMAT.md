# Archive compatibility

Smavgs writes the original `SMAVG001` container. Its fixed-size header carries index and payload lengths plus SHA-256 digests. The manifest describes history families, fallback records, names, and ordinary permissions. Related files can share a v4 history group with XZ-compressed checkpoints and line deltas. Individual files use DEFLATE when that measured representation is smaller. A full verification pass runs before a new archive becomes visible.

The native reader supports v2, v3 and v4 history families and `full_zlib` fallback files. `scripts/compatibility.py` uses the pinned Python implementation to build and consume genuine fixtures. The four main native operations are `pack`, `verify`, `restore` and `extract`. Filenames must be portable UTF-8 relative paths. Linux and macOS publish completed directories with an atomic no-replace rename. Internal relative symlinks and ordinary Unix mode bits are preserved on Unix. Timestamps, ownership, ACLs, hard-link identity, device nodes and extended attributes are outside this format’s restore contract. The v1 Rust release bounds index sizes, in-memory history chunks, and MCP expansions. Whole-tree disk requirements still depend on the source data.

## The original Smavg

The `compat/smavg` submodule points to public revision `45936f7a40bdf55fa76e9806367e1ca63ca31f90`. It contains the original Work Mode, persistent store, daemon, workflow profiles, plugins, CLI, manuals and tests. Use Python 3.10+ for this reference checkout. To install its original `smavg` and `smavg-mcp` entry points into your own environment:

~~~sh
git submodule update --init compat/smavg
python3 -m venv .venv-smavg
.venv-smavg/bin/pip install ./compat/smavg
.venv-smavg/bin/smavg --help
~~~

The Rust executable is `smavgs`. The original Python command is `smavg`. Both can be installed side by side. [Original project and credits](https://github.com/aegiswizard/smavg).
