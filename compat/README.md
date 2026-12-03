# Original Smavg in the combined kit

The `smavg` submodule pins the original implementation. Release packaging embeds it in a private CPython runtime and applies `portable-profiles.patch` so its workflow inventory runs on a clean machine. The new `smavgs scan` invokes this bundled implementation to verify the archive built by Rust. [Original Smavg](https://github.com/aegiswizard/smavg) · [Release packaging](../scripts/package.py)
