"""Emit readable, contract-pinned clients; this generator uses only the stdlib."""
import json
import sys


def typename(schema, js=False):
    t = schema["type"]
    if "x-smavgs-model" in schema:
        return schema["x-smavgs-model"]
    if "contentEncoding" in schema:
        return "Uint8Array" if js else "bytes"
    if t == "array":
        inner = typename(schema["items"], js)
        return f"Array<{inner}>" if js else f"list[{inner}]"
    return ({"string": "string", "number": "number", "integer": "number", "boolean": "boolean", "null": "null"} if js
            else {"string": "str", "number": "float", "integer": "int", "boolean": "bool", "null": "None"})[t]


def groups_and_models(methods):
    groups, models = {}, {}
    def collect(s):
        for v in s.get("properties", {}).values():
            collect(v)
        if "items" in s:
            collect(s["items"])
        if "x-smavgs-model" in s:
            models[s["x-smavgs-model"]] = s
    for method in methods:
        group, _, name = method["name"].rpartition(".")
        groups.setdefault(group, []).append((name, method))
        collect(method["inputSchema"])
        collect(method["returns"])
    return groups, models


JS = """
import { execFile } from 'node:child_process';
import { Buffer } from 'node:buffer';

function transform(s, value, encode) {
  if (s.contentEncoding === 'base64') return encode ? Buffer.from(value).toString('base64') : Uint8Array.from(Buffer.from(value, 'base64'));
  if (s.type === 'array') return value.map(v => transform(s.items, v, encode));
  if (s.type === 'object') {
    if (Object.keys(value).length !== Object.keys(s.properties).length) throw new TypeError('unexpected argument fields');
    return Object.fromEntries(Object.entries(s.properties).map(([k, v]) => {
      if (!Object.hasOwn(value, k)) throw new TypeError('missing ' + k);
      return [k, transform(v, value[k], encode)];
    }));
  }
  return value;
}

export function connect(root, contract, binary = process.env.SMAVGS_BIN || 'smavgs') {
  const api = Object.create(null);
  for (const m of methods) {
    const parts = m.name.split('.');
    let group = api;
    if (parts.length === 2) group = api[parts[0]] ||= Object.create(null);
    group[parts.at(-1)] = async (args = {}) => {
      const body = JSON.stringify(transform(m.inputSchema, args, true));
      const argv = ['call', contract, m.name, '--root', root, '--expect-contract', pin, '--args', '-'];
      const out = await new Promise((resolve, reject) => {
        const child = execFile(binary, argv, { maxBuffer: 8 * 1024 * 1024 }, (err, stdout) => err ? reject(err) : resolve(stdout));
        child.stdin.on('error', err => { if (err.code !== 'EPIPE') reject(err); });
        child.stdin.end(body);
      });
      return transform(m.returns, JSON.parse(out), false);
    };
  }
  return api;
}
"""

PY = """
from __future__ import annotations
import base64
import json
import os
import subprocess
from dataclasses import dataclass


def _convert(s, value, encode):
    if s.get('contentEncoding') == 'base64':
        return base64.b64encode(value).decode('ascii') if encode else base64.b64decode(value, validate=True)
    if s['type'] == 'array':
        return [_convert(s['items'], v, encode) for v in value]
    if s['type'] == 'object':
        model = s.get('x-smavgs-model')
        if model and encode:
            value = {k: getattr(value, k) for k in s['properties']}
        fields = {k: _convert(v, value[k], encode) for k, v in s['properties'].items()}
        return globals()[model](**fields) if model and not encode else fields
    return value


class _Service:
    def __init__(self, run):
        self._run = run
"""


def emit(req):
    contract = req["contract"]
    methods = contract["surface"]["methods"]
    groups, models = groups_and_models(methods)
    if req["lang"] == "node":
        decl = []
        for name, schema in models.items():
            fields = "; ".join(json.dumps(k) + ": " + typename(v, True) for k, v in schema["properties"].items())
            decl.append("export interface " + name + " { " + fields + " }")
        decl.append("export function connect(root: string, contract: string, binary?: string): {")
        for group, members in groups.items():
            if group:
                decl.append("  " + json.dumps(group) + ": {")
            for name, m in members:
                props = "; ".join(json.dumps(k) + ": " + typename(v, True) for k, v in m["inputSchema"]["properties"].items())
                decl.append("    " + json.dumps(name) + "(args" + ("" if props else "?") + ": {" + props + "}): Promise<" + typename(m["returns"], True) + ">;")
            if group:
                decl.append("  };")
        decl.append("};")
        code = JS + "\nconst pin = " + json.dumps(contract["sha256"]) + ";\nconst methods = " + json.dumps(methods, indent=2, ensure_ascii=True) + ";\n"
        return {"client.mjs": code.lstrip(), "client.d.mts": "\n".join(decl) + "\n"}
    lines = [PY.lstrip(), "_PIN = " + repr(contract["sha256"]), "_METHODS = " + repr({m["name"]: m for m in methods})]
    for name, schema in models.items():
        if name in ("Client", "_Service", "list", "bytes"):
            raise ValueError("generated client name conflict: " + name)
        lines.extend(["", "@dataclass", "class " + name + ":"])
        for k, v in schema["properties"].items():
            lines.append(f"    {k}: {typename(v)}")
    for group, members in sorted(groups.items(), key=lambda kv: not bool(kv[0])):
        lines.extend(["", "class " + ("_Group_" + group if group else "Client") + "(_Service):"])
        for name, m in members:
            p = m["inputSchema"]["properties"]
            receiver = "_client"
            while receiver in p:
                receiver += "_"
            # Required params are named; keep positional order from the original annotation.
            keys = m["inputSchema"]["required"]
            params = "".join(", " + k + ": " + typename(p[k]) for k in keys)
            lines.append("    def " + name + "(" + receiver + params + ") -> " + typename(m["returns"]) + ":")
            fields = ", ".join(repr(k) + ": " + k for k in keys)
            lines.append(f"        return {receiver}._run({m['name']!r}, {{{fields}}})")
    if "" not in groups:
        lines.extend(["", "class Client(_Service):", "    pass"])
    lines.extend(["", "def connect(root: str, contract: str, binary: str = '') -> Client:",
                  "    def run(name, args):", "        m = _METHODS[name]",
                  "        argv = [binary or os.environ.get('SMAVGS_BIN', 'smavgs'), 'call', contract, name, '--root', root, '--expect-contract', _PIN, '--args', '-']",
                  "        body = json.dumps(_convert(m['inputSchema'], args, True), allow_nan=False)",
                  "        result = subprocess.run(argv, input=body, text=True, stdout=subprocess.PIPE, check=True)",
                  "        return _convert(m['returns'], json.loads(result.stdout), False)",
                  "    api = Client(run)"])
    for group in groups:
        if group:
            lines.append("    api." + group + " = _Group_" + group + "(run)")
    lines.append("    return api")
    return {"client.py": "\n".join(lines) + "\n"}


if __name__ == "__main__":
    print(json.dumps(emit(json.load(sys.stdin))))
