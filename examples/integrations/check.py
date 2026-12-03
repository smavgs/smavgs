"""Exercise a real gateway on the four published Smavg README revisions."""

import argparse
import hashlib
import json
import os
import subprocess
import sys
import tempfile
import threading
import urllib.request
from concurrent.futures import ThreadPoolExecutor
from contextlib import contextmanager
from pathlib import Path

from receiver.project_context import ProjectContext

HERE = Path(__file__).resolve().parent


def compact(value):
    return json.dumps(value, ensure_ascii=False, separators=(",", ":"))


def decoded(value):
    return json.loads(value), value


@contextmanager
def graftcode(endpoint):
    session, version = {}, {}

    def rpc(number, method, params):
        message = {"jsonrpc": "2.0", "method": method, "params": params}
        if number is not None:
            message["id"] = number
        headers = {
            "Content-Type": "application/json",
            "Accept": "application/json, text/event-stream",
            **session,
            **version,
        }
        req = urllib.request.Request(endpoint, compact(message).encode(), headers)
        with urllib.request.urlopen(req, timeout=135) as response:
            if sid := response.headers.get("Mcp-Session-Id"):
                session["Mcp-Session-Id"] = sid
            text = response.read().decode()
        if number is None:
            return None
        event = next(
            (
                line[5:].strip()
                for line in text.splitlines()
                if line.startswith("data:")
            ),
            text,
        )
        reply = json.loads(event)
        if "error" in reply or reply["result"].get("isError"):
            raise RuntimeError(reply)
        return reply["result"]

    init = rpc(
        1,
        "initialize",
        {
            "protocolVersion": "2025-06-18",
            "capabilities": {},
            "clientInfo": {"name": "smavgs-inbound-check", "version": "0.3.0"},
        },
    )
    version["MCP-Protocol-Version"] = init["protocolVersion"]
    rpc(None, "notifications/initialized", {})
    listed = rpc(2, "tools/list", {})["tools"]
    names = {}
    for op in ("scan", "search", "expand"):
        matches = [
            t["name"] for t in listed if t["name"].rsplit(".", 1)[-1].lower() == op
        ]
        if len(matches) != 1:
            raise ValueError(
                f"Expected one {op} method. Gateway listed {[t['name'] for t in listed]}"
            )
        names[op] = matches[0]
    number = 2

    def call(op, args):
        nonlocal number
        number += 1
        result = rpc(number, "tools/call", {"name": names[op], "arguments": args})
        value = result.get("structuredContent", {}).get("value")
        if value is None:
            value = json.loads(result["content"][0]["text"])
        return json.loads(value), compact(result)

    yield call


@contextmanager
def grpc_client(generated):
    import grpc
    from grpc_tools import protoc

    code = protoc.main(
        [
            "protoc",
            f"-I{HERE}",
            f"--python_out={generated}",
            f"--grpc_python_out={generated}",
            str(HERE / "context.proto"),
        ]
    )
    if code:
        raise RuntimeError("gRPC client generation failed")
    import context_pb2 as pb
    import context_pb2_grpc as rpc

    class Service(rpc.ProjectContextServicer):
        def Scan(self, request, context):
            return pb.TextReply(text=ProjectContext.scan(request.budget))

        def Search(self, request, context):
            return pb.TextReply(text=ProjectContext.search(request.query))

        def Expand(self, request, context):
            return pb.TextReply(
                text=ProjectContext.expand(request.path, request.sha256)
            )

    with ThreadPoolExecutor(max_workers=2) as pool:
        server = grpc.server(pool)
        rpc.add_ProjectContextServicer_to_server(Service(), server)
        port = server.add_insecure_port("127.0.0.1:0")
        server.start()
        try:
            with grpc.insecure_channel(f"127.0.0.1:{port}") as channel:
                stub = rpc.ProjectContextStub(channel)
                routes = {
                    "scan": (stub.Scan, pb.ScanRequest),
                    "search": (stub.Search, pb.SearchRequest),
                    "expand": (stub.Expand, pb.FileRequest),
                }

                def call(op, args):
                    method, request = routes[op]
                    return decoded(method(request(**args), timeout=135).text)

                yield call
        finally:
            server.stop(0).wait()


@contextmanager
def thrift_client(generated, compiler):
    from thrift.protocol import TBinaryProtocol
    from thrift.transport import TSocket, TTransport

    subprocess.run(
        [compiler, "--gen", "py", "-out", str(generated), str(HERE / "context.thrift")],
        check=True,
    )
    from smavgs_rpc import ProjectContext as rpc

    listener = TSocket.TServerSocket(host="127.0.0.1", port=0)
    listener.listen()
    port = listener.handle.getsockname()[1]

    def serve():
        connection = listener.accept()
        stream = TTransport.TBufferedTransport(connection)
        protocol = TBinaryProtocol.TBinaryProtocol(stream)
        try:
            processor = rpc.Processor(ProjectContext())
            while True:
                processor.process(protocol, protocol)
        except TTransport.TTransportException as error:
            if error.type != TTransport.TTransportException.END_OF_FILE:
                raise
        finally:
            stream.close()

    worker = threading.Thread(target=serve, daemon=True)
    worker.start()
    sock = TSocket.TSocket("127.0.0.1", port)
    sock.setTimeout(135000)
    stream = TTransport.TBufferedTransport(sock)
    try:
        stream.open()
        client = rpc.Client(TBinaryProtocol.TBinaryProtocol(stream))
        yield lambda op, args: decoded(getattr(client, op)(**args))
    finally:
        stream.close()
        listener.close()
        worker.join(timeout=5)


def measure(call, corpus, transport):
    import tiktoken

    enc = tiktoken.get_encoding("cl100k_base")
    manifest = json.loads((corpus.parent / "smavg-history.json").read_text())[
        "revisions"
    ]
    files = sorted(corpus.glob("*.md"))
    assert len(files) == len(manifest) == 4
    pins = {file.name: hashlib.sha256(file.read_bytes()).hexdigest() for file in files}
    assert list(pins.values()) == [row["sha256"] for row in manifest]
    last = files[-1]

    def expand(p, pin):
        result, payload = call("expand", {"path": p.name, "sha256": pin})
        assert result["path"] == p.name and result["sha256"] == pin
        assert (
            result["encoding"] == "utf-8"
            and result["content"].encode() == p.read_bytes()
        )
        return payload

    eager = [expand(file, pins[file.name]) for file in files]
    scan, scan_payload = call("scan", {"budget": 140})
    assert (
        scan["original_smavg_verified"]
        and scan["archive"]["verified"]
        and scan["archive"]["files"] == 4
    )
    found, search_payload = call("search", {"query": last.name})
    (hit,) = found["files"]
    assert hit["path"] == last.name and hit["sha256"] == pins[last.name]
    chosen = expand(last, hit["sha256"])
    counts = lambda payloads: [len(enc.encode_ordinary(p)) for p in payloads]
    eager_counts = counts(eager)
    guided_counts = counts([scan_payload, search_payload, chosen])
    before, after = sum(eager_counts), sum(guided_counts)
    return {
        "transport": transport,
        "tokenizer": "cl100k_base",
        "target": last.name,
        "target_sha256": pins[last.name],
        "counted_representation": (
            "complete compact JSON MCP result including structuredContent"
            if transport == "graftcode"
            else "returned UTF-8 text field"
        ),
        "eager_call_tokens": eager_counts,
        "guided_call_tokens": dict(zip(("scan", "search", "expand"), guided_counts)),
        "before_tokens": before,
        "after_tokens": after,
        "ratio": round(before / after, 4),
        "percent_saved": round(100 * (1 - after / before), 4),
        "verified_eager_expansions": len(eager),
        "verified_guided_expansions": 1,
        "archive_bytes": scan["archive"]["archive_bytes"],
        "original_bytes": scan["archive"]["logical_bytes"],
        "original_smavg_verified": True,
    }


def main():
    if not __debug__:
        raise RuntimeError("Run this benchmark with Python assertions enabled.")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("transport", choices=["graftcode", "grpc", "thrift"])
    parser.add_argument(
        "--bin", type=Path, required=True, help="smavgs in the complete release kit"
    )
    parser.add_argument(
        "--endpoint",
        default="http://127.0.0.1:19733/mcp",
        help="running Graftcode Gateway MCP endpoint",
    )
    parser.add_argument("--thrift-compiler", default="thrift")
    args = parser.parse_args()
    kit = args.bin.resolve().parent
    corpus = kit / "examples/smavg-history"
    os.environ.update(SMAVGS_BIN=str(args.bin.resolve()), SMAVGS_ROOT=str(corpus))
    with tempfile.TemporaryDirectory() as tmp:
        sys.path.insert(0, tmp)
        if args.transport == "grpc":
            session = grpc_client(Path(tmp))
        elif args.transport == "thrift":
            session = thrift_client(Path(tmp), args.thrift_compiler)
        else:
            session = graftcode(args.endpoint)
        with session as call:
            print(json.dumps(measure(call, corpus, args.transport), indent=2))


if __name__ == "__main__":
    main()
