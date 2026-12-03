"""A consumer-owned receiver for the Smavg + Smavgs kit. Set SMAVGS_BIN and SMAVGS_ROOT."""

import json as _json
import os as _os
import subprocess as _process


def _call(name, arguments):
    # Each request reads the current folder. Expansion must match the caller's prior SHA-256.
    messages = [
        {
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {
                "protocolVersion": "2025-06-18",
                "capabilities": {},
                "clientInfo": {"name": "project-context", "version": "1"},
            },
        },
        {"jsonrpc": "2.0", "method": "notifications/initialized"},
        {
            "jsonrpc": "2.0",
            "id": 2,
            "method": "tools/call",
            "params": {"name": name, "arguments": arguments},
        },
    ]
    reply = _process.run(
        [_os.environ["SMAVGS_BIN"], "mcp", "--root", _os.environ["SMAVGS_ROOT"]],
        input="".join(_json.dumps(m) + "\n" for m in messages),
        text=True,
        capture_output=True,
        timeout=120,
        check=True,
    )
    result = next(
        m for m in map(_json.loads, reply.stdout.splitlines()) if m.get("id") == 2
    )
    if "error" in result:
        raise ValueError(result["error"]["message"])
    body = result["result"]
    if body.get("isError"):
        raise ValueError(body["content"][0]["text"])
    return body["content"][0]["text"]


class ProjectContext:
    @staticmethod
    def scan(budget: int) -> str:
        """Return a verified storage and token receipt with a project brief."""
        return _call("smavgs_scan", {"budget": budget})

    @staticmethod
    def search(query: str) -> str:
        """Find one matching path and its SHA-256."""
        return _call("smavgs_search", {"query": query, "limit": 1})

    @staticmethod
    def expand(path: str, sha256: str) -> str:
        """Return a file only when its SHA-256 matches the caller's pin."""
        return _call("smavgs_expand", {"path": path, "sha256": sha256})
