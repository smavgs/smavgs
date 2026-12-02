"""Standard-library receiver for explicitly selected, local Python code."""
import ast
import base64
import contextlib
import dataclasses
import inspect
import json
import keyword
import math
import os
from pathlib import Path
import sys
import types

SAFE_INT = (1 << 53) - 1
PRIMITIVES = {
    "str": {"type": "string"}, "int": {"type": "integer", "minimum": -SAFE_INT, "maximum": SAFE_INT},
    "float": {"type": "number"}, "bool": {"type": "boolean"}, "None": {"type": "null"},
    "bytes": {"type": "string", "contentEncoding": "base64"},
}


def name_of(node):
    if isinstance(node, ast.Name):
        return node.id
    if isinstance(node, ast.Constant) and node.value is None:
        return "None"
    return ""


def portable(node, models, ancestry=()):
    if isinstance(node, ast.Constant) and isinstance(node.value, str):
        node = ast.parse(node.value, mode="eval").body
    name = name_of(node)
    if name in PRIMITIVES:
        return PRIMITIVES[name]
    if isinstance(node, ast.Subscript) and name_of(node.value) in ("list", "List"):
        return {"type": "array", "items": portable(node.slice, models, ancestry)}
    if name in models:
        if name in ancestry:
            raise ValueError("recursive models are unsupported: " + name)
        fields = {s.target.id: portable(s.annotation, models, ancestry + (name,))
                  for s in models[name].body if isinstance(s, ast.AnnAssign) and isinstance(s.target, ast.Name)}
        if fields:
            return {"type": "object", "x-smavgs-model": name, "properties": fields,
                    "required": list(fields), "additionalProperties": False}
    label = ast.unparse(node) if node is not None else "missing annotation"
    raise ValueError(f"unsupported type {label}; use a primitive, bytes, list[T], or an annotated dataclass")


def analyze(source, selected):
    tree = ast.parse(source)
    classes = {n.name: n for n in tree.body if isinstance(n, ast.ClassDef)}
    models = {name: n for name, n in classes.items() if any(name_of(d) == "dataclass" for d in n.decorator_list)}
    functions = {n.name: n for n in tree.body if isinstance(n, (ast.FunctionDef, ast.AsyncFunctionDef))}
    for cls, n in classes.items():
        for f in n.body:
            if isinstance(f, (ast.FunctionDef, ast.AsyncFunctionDef)):
                functions[cls + "." + f.name] = f
    methods = []
    if not selected or len(set(selected)) != len(selected):
        raise ValueError("select one or more distinct public functions with --only")
    for name in sorted(selected):
        if any(part.startswith("_") or not part.isidentifier() or keyword.iskeyword(part) for part in name.split(".")):
            raise ValueError("select a public function: " + name)
        f = functions.get(name)
        if f is None:
            raise ValueError("unknown function: " + name)
        if isinstance(f, ast.AsyncFunctionDef) or any(isinstance(n, (ast.Yield, ast.YieldFrom)) for n in ast.walk(f)):
            raise ValueError(name + ": async and generators are unsupported")
        decorators = [name_of(d) for d in f.decorator_list]
        if decorators != (["staticmethod"] if "." in name else []):
            raise ValueError(name + ": select a plain function or a @staticmethod")
        a = f.args
        if a.vararg or a.kwarg or a.posonlyargs or a.defaults or any(v is not None for v in a.kw_defaults):
            raise ValueError(name + ": use explicit, required named parameters")
        try:
            props = {p.arg: portable(p.annotation, models) for p in a.args + a.kwonlyargs}
            returns = portable(f.returns, models)
        except ValueError as exc:
            raise ValueError(name + ": " + str(exc)) from exc
        inputs = {"type": "object", "properties": props, "required": list(props), "additionalProperties": False}
        methods.append({"name": name, "description": (ast.get_docstring(f) or name).splitlines()[0][:512],
                        "inputSchema": inputs, "returns": returns})
    return methods


def convert(value, schema, module, encode=False):
    t = schema["type"]
    if schema.get("contentEncoding") == "base64":
        if encode and type(value) is bytes:
            return base64.b64encode(value).decode("ascii")
        if not encode and type(value) is str:
            return base64.b64decode(value, validate=True)
    elif t == "object":
        model = schema.get("x-smavgs-model")
        if model and encode:
            if not isinstance(value, getattr(module, model)):
                raise ValueError("receiver returned the wrong model")
            value = {k: getattr(value, k) for k in schema["properties"]}
        if type(value) is not dict or set(value) != set(schema["properties"]):
            raise ValueError("expected object fields: " + ", ".join(schema["properties"]))
        fields = {k: convert(value[k], v, module, encode) for k, v in schema["properties"].items()}
        return getattr(module, model)(**fields) if model and not encode else fields
    elif t == "array" and type(value) is list:
        return [convert(v, schema["items"], module, encode) for v in value]
    elif t == "null" and value is None or t == "string" and type(value) is str or t == "boolean" and type(value) is bool:
        return value
    elif t == "integer" and type(value) is int and abs(value) <= SAFE_INT:
        return value
    elif t == "number" and type(value) in (int, float) and math.isfinite(value):
        return float(value)
    raise ValueError("value is incompatible with " + t)


def prepare(source, methods, path):
    mod = types.ModuleType("_smavgs_receiver")
    mod.__file__ = str(path)
    sys.modules[mod.__name__] = mod
    sys.path.insert(0, str(path.parent))
    with contextlib.redirect_stdout(sys.stderr):
        exec(compile(source, str(path), "exec"), mod.__dict__)
    return mod, {m["name"]: m for m in methods}


def invoke(prepared, payload):
    mod, methods = prepared
    method = methods[payload["method"]]
    with contextlib.redirect_stdout(sys.stderr):
        func = mod
        for part in method["name"].split("."):
            func = getattr(func, part)
        args = convert(payload["arguments"], method["inputSchema"], mod)
        return convert(func(**args), method["returns"], mod, encode=True)


def handle(payload):
    source = base64.b64decode(payload["source"], validate=True)
    methods = analyze(source, payload["only"])
    if payload["op"] == "analyze":
        return methods
    return invoke(prepare(source, methods, Path(payload["filename"])), payload)


def worker(channel):
    prepared = None
    for line in sys.stdin:
        try:
            request = json.loads(line)
            if prepared is None:
                data = base64.b64decode(request["source"], validate=True)
                prepared = prepare(data, analyze(data, request["only"]), Path(request["filename"]))
                response = {"ready": True}
            else:
                response = {"value": invoke(prepared, request)}
        except Exception as exc:
            response = {"error": f"{type(exc).__name__}: {exc}"}
        channel.write(json.dumps(response, ensure_ascii=True, allow_nan=False) + "\n")
        channel.flush()


if __name__ == "__main__":
    try:
        # Keep the JSON channel private even if an owned receiver writes directly to fd 1.
        channel = os.fdopen(os.dup(1), "w", encoding="utf-8")
        os.dup2(2, 1)
        if sys.argv[1:] == ["--worker"]:
            worker(channel)
        else:
            json.dump(handle(json.load(sys.stdin)), channel, ensure_ascii=True, allow_nan=False)
        channel.close()
    except Exception as exc:
        print(f"{type(exc).__name__}: {exc}", file=sys.stderr)
        sys.exit(1)
