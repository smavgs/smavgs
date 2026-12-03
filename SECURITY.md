# Security policy

Report a suspected security issue privately to **smavg@myyahoo.com**, the security contact published by the original Smavg project. Include the version or commit, operating system, affected command or interface, expected behavior and a minimal example you are authorized to share. Omit credentials, private archives and unrelated user data. [Original security contact](https://github.com/aegiswizard/smavg/blob/45936f7a40bdf55fa76e9806367e1ca63ca31f90/SECURITY.md)

## Scope

Reports about archive extraction, integrity checks, source and destination paths, symlinks, receiver source pins, bundled dependencies, release integrity and MCP/HTTP boundaries are welcome. Include the relevant archive format or transport when known. The current combined distribution and its published checksums are available on the releases page. Identify older versions explicitly in your report. [Releases](https://github.com/smavgs/smavgs/releases)

## Running the tools

Verify a downloaded archive against its matching SHA-256 file. Choose a separate, new directory for restoration. Scope the native MCP server to the folder the agent should read. A callable Python module executes with the local user’s permissions. Register only code you trust and review changes to the module before updating its contract. The native network server binds to loopback. [Archive behavior](docs/FORMAT.md) · [MCP setup](docs/AGENTS.md) · [Callable modules](docs/MODULES.md)
