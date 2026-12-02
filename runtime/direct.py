"""Call a reviewed Smavgs contract in a trusted local Python process."""
import base64
import hashlib
import json
from pathlib import Path

try:
    from .python_host import handle
except ImportError:
    from python_host import handle


def call(contract_path, root, method, arguments, expected_contract=None):
    """Run one contracted function and return its portable JSON representation."""
    contract = json.loads(Path(contract_path).read_bytes())
    surface = contract["surface"]
    # The Rust writer serializes struct fields in declaration order and nested
    # JSON schema maps in lexical order. Recreate that canonical representation.
    canonical = {"source": surface["source"], "source_sha256": surface["source_sha256"], "methods": []}
    for m in surface["methods"]:
        canonical["methods"].append({"name": m["name"], "description": m["description"],
                                     "inputSchema": json.loads(json.dumps(m["inputSchema"], sort_keys=True)),
                                     "returns": json.loads(json.dumps(m["returns"], sort_keys=True))})
    raw = json.dumps(canonical, separators=(",", ":"), ensure_ascii=False).encode()
    pin = hashlib.sha256(raw).hexdigest()
    if contract["format"] != "smavgs-contract" or contract["version"] != 1 or pin != contract["sha256"]:
        raise ValueError("contract integrity check failed")
    if expected_contract is not None and pin != expected_contract:
        raise ValueError("client and contract pins differ")
    base = Path(root).resolve(strict=True)
    relative = surface["source"]
    if any(v in ("", ".", "..") or "\\" in v or ":" in v for v in relative.split("/")):
        raise ValueError("invalid receiver path")
    path = (base / relative).resolve(strict=True)
    path.relative_to(base)
    data = path.read_bytes()
    if hashlib.sha256(data).hexdigest() != surface["source_sha256"]:
        raise ValueError("receiver source changed; review it and run smavgs expose again")
    names = [m["name"] for m in surface["methods"]]
    if method not in names:
        raise ValueError("method is absent from the registered contract")
    # The Python caller deliberately executes its own trusted module in-process.
    import sys
    old_path = sys.path[:]
    previous = sys.modules.get("_smavgs_receiver")
    try:
        return handle({"source": base64.b64encode(data).decode(), "op": "call", "only": names,
                       "filename": str(path), "method": method, "arguments": arguments})
    finally:
        sys.path[:] = old_path
        if previous is None:
            sys.modules.pop("_smavgs_receiver", None)
        else:
            sys.modules["_smavgs_receiver"] = previous
