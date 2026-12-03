# Working on 🐲 Smavgs

For “Smavg Scan”, run the installed `smavgs scan PROJECT --json`. Report the verified archive size and the counted reading payload, including any requested expansion. Build and verify a real byte-for-byte round trip before making compression claims. Use the native CLI through ordinary process arguments. For agent reading, start with `smavgs brief` and `smavgs search`, and expand the one exact input needed for the task. Record the cost of each expansion.

Use `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` and `cargo test --locked`. Run `scripts/integration.py` for receiver or transport changes, `scripts/compatibility.py` for archive changes, and `scripts/proof.py` to refresh quantitative claims. Keep weak cases and comparison baselines available.

Retain the Super ii logo, the 🐲 mark, the credit line in NOTICE, and the original licenses.
