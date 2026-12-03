# Calling a module

With the distribution on your PATH, from its folder or the repository root, expose exactly the methods another program may call:

~~~sh
smavgs expose examples/energy.py --root . \
  --only Energy.bill_for,Energy.calculate_bill,echo_bytes --out energy.json
smavgs describe energy.json Energy.bill_for
smavgs clients energy.json --lang node --out node-client
smavgs clients energy.json --lang python --out python_client
~~~

Discovery parses Python source without importing it. `call` executes the selected, trusted Python code in a fresh interpreter. A running MCP or HTTP server starts its interpreter on the first call and keeps it available. Calls to that receiver are serialized, module state persists, and the Rust host rechecks the source SHA-256 on every invocation. If the worker exits during a call, that call fails once. A later request can start a fresh interpreter. Both generated clients check their embedded contract digest; the receiver checks the source bytes before execution. If the reviewed module changes, generate a new contract and regenerate clients. Imported dependencies follow the receiver’s Python environment and require their own version pins.

~~~js
import {connect} from './node-client/client.mjs';
const energy = connect('.', 'energy.json');
console.log(await energy.Energy.bill_for({kwh: 250}));
~~~

~~~python
from python_client.client import connect
energy = connect(".", "energy.json")
print(energy.Energy.bill_for(250))  # Bill(kwh=250.0, total=60.0)
~~~

`SMAVGS_BIN` selects the executable used by generated clients. The combined package uses its bundled interpreter. Set `SMAVGS_PYTHON` to an absolute path to use another environment for your receiver’s dependencies. The Python client uses a subprocess and the same pinned entry point as Node. Portable values include strings, booleans, safe integers, finite floats, null, homogeneous lists, bytes, and annotated dataclasses. JSON transports encode bytes as base64. Explicit required named parameters, ordinary functions and static methods define the callable surface. Unsupported annotations, instance methods, generators and async methods fail discovery with the method name.

## Serve a contract

~~~sh
smavgs serve --root . --module energy.json --port 7433 --ledger ../smavgs-calls.jsonl
~~~

| Route | Protocol |
| --- | --- |
| `GET /status` | Liveness, count of registered contracts and indexed files |
| `GET /brief` | Compact list of selected method names and the contract digest |
| `POST /rpc` | JSON-RPC methods `smavgs`, `contract` and `call` |
| `GET /rpc` with WebSocket upgrade | Text JSON-RPC or zstd-compressed binary JSON-RPC |
| `POST /mcp` | MCP tools over HTTP |

~~~sh
curl -sS http://127.0.0.1:7433/rpc -H 'content-type: application/json' \
  -d '{"jsonrpc":"2.0","id":1,"method":"call","params":{"method":"Energy.bill_for","arguments":{"kwh":250}}}'
~~~

The server binds the IPv4 loopback interface and accepts same-origin browser requests. Local processes with access to the port can call the registered methods. Choose trusted, bounded receiver functions. HTTP clients can set `Content-Encoding: zstd` for compressed requests and `Accept-Encoding: zstd` for compressed responses. Text remains the default for general-purpose clients. `smavgs ledger ../smavgs-calls.jsonl` summarizes successes, failures, and JSON payload byte counts. The separate wire totals count encoded HTTP or WebSocket message bodies, including any negotiated zstd compression. Protocol headers and packet framing are excluded.

## Python without an executable

From a source checkout, a trusted Python application can call the same contract directly. This path uses the standard library and rechecks both digests before executing the receiver. Use it from a single-threaded interpreter or isolate concurrent calls in separate processes.

~~~python
from runtime.direct import call
bill = call("energy.json", ".", "Energy.bill_for", {"kwh": 250})
~~~
