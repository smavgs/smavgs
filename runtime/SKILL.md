---
name: smavgs
description: Run a verified local file and reading-payload check when someone asks for Smavg Scan or wants an exact file from a project.
---

# Smavg Scan

Use the complete Smavg + Smavgs release for this machine. If the user asks to get the kit, follow the verified download instructions in the repository. Keep the kit folder together. [Download and setup](https://github.com/smavgs/smavgs#download-both-tools)

- For a first run, invoke `smavgs scan --json` in the installed kit. Its default input is the included public Smavg README history.
- When a user supplies a folder, pass that folder to `smavgs scan PATH --json`. A registered native MCP server can call `smavgs_scan` on its configured root. The scan creates and removes a temporary archive and restored copy.
- Read `storage_bytes`, `archive.verified` and `original_smavg_verified`. Report the actual input and archive sizes. Positive savings describe the verified archive. The source files stay in place.
- Read `reading.payload_tokens`, `reading.encoding` and the text-file count. The initial brief is one stage. Use `--expand RELATIVE_PATH` to include an exact text file in the same CLI receipt, or use MCP search and expansion with its recorded SHA-256. Count additional responses when reporting a whole task.
- Report growth, an empty baseline or a verification error as it occurred. Provider billing, other messages and model output require separate evidence.
- For the original Smavg inventory, Work Mode, daemon or plugin, use the sibling `smavg` executable. Select the user's project or the public sample for an exercise.
