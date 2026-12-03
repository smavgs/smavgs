# Archive compatibility

Smavgs writes the original `SMAVG001` container. Its fixed-size header carries index and payload lengths plus SHA-256 digests. The manifest describes history families, fallback records, names, and ordinary permissions. Related files can share a v4 history group with XZ-compressed checkpoints and line deltas. Individual files use DEFLATE when that measured representation is smaller. A full verification pass runs before a new archive becomes visible.

The native reader supports v2, v3 and v4 history families and `full_zlib` fallback files. `scripts/compatibility.py` uses the pinned Python implementation to build and consume genuine fixtures. The four main native operations are `pack`, `verify`, `restore` and `extract`. Filenames must be portable UTF-8 relative paths. Linux and macOS publish completed directories with an atomic no-replace rename. Internal relative symlinks and ordinary Unix mode bits are preserved on Unix. Timestamps, ownership, ACLs, hard-link identity, device nodes and extended attributes are outside this format’s restore contract. The v1 Rust release bounds index sizes, in-memory history chunks, and MCP expansions. Whole-tree disk requirements still depend on the source data.

## Use the two implementations together

The portable download includes the native `smavgs`, the original `smavg` and its `smavg-mcp` server. All three run from the extracted folder. The original CLI and the Rust CLI read each other’s archives. For example, use `./smavgs pack notes --out notes.smavg` followed by `./smavg restore notes.smavg restored-notes`. The original command takes the restore destination as a positional argument. Rust takes `--out`.

The original Work Mode, persistent store, daemon, workflow profiles and plugins are included at revision `45936f7a40bdf55fa76e9806367e1ca63ca31f90`. Read the original manuals offline inside `share/smavg`. Source builders can initialize the matching code with `git submodule update --init compat/smavg`. [Original project and credits](https://github.com/aegiswizard/smavg)

The portable distribution applies [a compatibility patch](../compat/portable-profiles.patch) to the original surface inventory. Known workflow profiles are still listed. Exact-file checks run for workflows with source files in the selected home directory, so an unconfigured machine can check its installed workflows accurately. The original archive codecs are unmodified.
