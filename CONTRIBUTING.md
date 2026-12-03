# Contributing to Smavg + Smavgs

For a documentation improvement, start with the [first-run guide](README.md). Try its commands from an extracted release and describe where the instructions could be clearer. For a bug, open an issue with your OS, architecture, release or commit, command, expected result and observed result. Use small files you have permission to share. [Open an issue](https://github.com/smavgs/smavgs/issues) · [Report a security issue privately](SECURITY.md)

## Build and check a change

Clone with the original Smavg submodule. The combined release uses stable Rust, a C compiler, Git, Python 3.12+ and Node.js 22+ for the integration checks.

~~~sh
git clone --recurse-submodules https://github.com/smavgs/smavgs.git
cd smavgs
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
python3 scripts/integration.py --bin target/release/smavgs
python3 scripts/compatibility.py --bin target/release/smavgs
~~~

For packaging changes, run the full package and clean-install check from the guide. It moves the extracted kit, runs both CLIs and both MCP servers, and checks that each implementation restores the other’s archives. Pass `--original-tests compat/smavg/tests` to include the original test suite.

For changes to external callers, run the real gRPC and Apache Thrift clients and compare the exact returned file with its public fingerprint. The integration guide gives the Graftcode Gateway command and the same workload for all three callers. [Caller checks](docs/INTEGRATIONS.md)

## Send a pull request

Explain the user-visible change and the checks you ran. For a storage or token claim, include the exact input revision, what you counted, the comparison baseline and the restore or expansion result. Include cases where the output grows. Keep source and generated archive paths separate. [Measurement procedure](benchmarks/README.md)

Submit work you have the right to contribute. Preserve project and upstream notices, including the license for original Smavg and the ownership of brand artwork. Contributions to this distribution follow its license. Changes intended for the original project can be sent upstream under its contribution terms. [Project license](LICENSE) · [Original contribution guide](https://github.com/aegiswizard/smavg/blob/45936f7a40bdf55fa76e9806367e1ca63ca31f90/CONTRIBUTING.md) · [Code of conduct](CODE_OF_CONDUCT.md)
