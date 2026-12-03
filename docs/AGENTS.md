# Using 🐲 Smavgs from an agent

The combined download contains both servers. For a first connection, choose the native `smavgs mcp --root PATH` to map and read one project. The original `smavg-mcp` is included for existing Smavg workflows. Register the server your workflow uses. The CLI and both stdio servers work offline.

## One-call scan

Ask the native server for `smavgs_scan` with `{"budget":140}`. It checks its configured root, returns a compact file map and reports native storage, original Smavg verification and counted cl100k_base reading payloads. It uses temporary disk for an archive and restored copy. A client can search for a path and expand it by SHA-256 afterward. The equivalent shell command is `smavgs scan PATH --json`. Select `--expand RELATIVE_PATH` to include an exact text file in the CLI receipt. To retain a v0.2-style index, `smavgs scan PATH --out index.json` and `smavgs index PATH --out index.json` still produce the same file.

A first-time shell agent can follow the versioned installer in the main README. A host can read the combined skill at `share/smavgs/SKILL.md` in the kit. Original Smavg’s separate MCP server, plugin builder and daemon are included. [Combined guide](https://github.com/smavgs/smavgs#choose-how-your-agent-connects)

## Files

~~~sh
smavgs index examples --out context.json
smavgs search context.json energy.py
smavgs expand context.json energy.py --root examples --out exact-energy.py
~~~

A saved index pins relative paths, sizes and SHA-256 digests. If a source changes after discovery, expansion fails before it publishes the output. Write indexes, receipts and archives outside the source folder. Indexing skips symlinks and generated directories named `.git`, `.smavgs`, `target`, `node_modules` and `__pycache__`. Text estimates cover UTF-8 files up to 8 MiB. The index still hashes other regular files. Archive packing includes the complete selected tree.

## Shell

Use the executable from any harness with process access. Pass ordinary argv, parse stdout as JSON, check the exit code, and display stderr on failure. `brief --out FILE` writes the text alone. `expand` and `extract` accept a destination for the exact bytes. `credits` and `--help` are human-readable.

## MCP

For a stdio harness, register these process settings using paths on its own machine:

~~~json
{
  "mcpServers": {
    "smavgs": {
      "command": "/absolute/path/to/smavgs",
      "args": ["mcp", "--root", "/absolute/path/to/project"]
    }
  }
}
~~~

A TOML-based host can use the same executable and arguments:

~~~toml
[mcp_servers.smavgs]
command = "/absolute/path/to/smavgs"
args = ["mcp", "--root", "/absolute/path/to/project"]
~~~

A shell-only agent can run the same workflow with `smavgs brief`, `search` and `expand`. Stdio clients negotiate MCP and send JSON-RPC, one message per line. Network clients may launch `smavgs serve --root ./examples --port 7433` and connect to `http://127.0.0.1:7433/mcp`. This transport accepts JSON responses and returns HTTP 202 for notifications. Use a dedicated root containing material the agent should read. An attached receiver runs with the operator’s permissions.

| Tool | What to pass |
| --- | --- |
| `smavgs_brief` | Optional `budget` of 64–8,192 estimated tokens |
| `smavgs_search` | `query` and optional `limit` |
| `smavgs_expand` | `path` and `sha256` from search, up to 1 MiB per MCP response |
| `smavgs_verify` | A relative path to a `.smavg` archive |
| `smavgs_catalog` | Empty object, when a module is registered |
| `smavgs_describe` | One selected `method` |
| `smavgs_call` | `method` and named `arguments` |

Attach a reviewed contract with `--module energy.json`. Compact discovery registers the last three tools. `--discovery full` advertises each callable method with its own input schema. The server indexes its root at startup. Restart it after intentional changes to refresh that map. Pass `--ledger PATH` for append-only successful and failed call records.

Origin credit: **Smavgs by Super ii · superii.site · Created by Avi**.
