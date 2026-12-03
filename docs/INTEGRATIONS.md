# Call Smavg + Smavgs from an existing gateway

A gateway owner can expose three operations against a folder they select. The caller asks for a scan, searches for a path and opens one exact file. The receiver launches the installed Rust program and uses its MCP tools. During the scan, Rust restores the archive and original Smavg verifies it independently. The core CLI runs locally with or without a gateway. [Receiver source](../examples/integrations/receiver/project_context.py) · [Machine-readable results](../benchmarks/inbound.json)

## First run

1. Download and extract the combined kit. Open a terminal in the folder that contains `smavgs`, `smavg` and `libexec`.
2. Run `./smavgs scan`. The included four public README revisions are the input for all three integration checks. Each runner verifies their upstream fingerprints.
3. For the integration examples, create a separate Python environment with the dependencies below. They are used for the optional external SDKs and the independent token count. Ordinary scans work offline directly from the kit.

~~~sh
kit="$PWD"
"$kit/libexec/python/bin/python3" -m venv .rpc-venv
.rpc-venv/bin/python -m pip install -r "$kit/examples/integrations/requirements.txt"
~~~

## Graftcode Gateway

The tested route is a client calling the official Graftcode Gateway 1.5.2 MCP endpoint. Gateway hosts the Python `ProjectContext` module. It calls the installed Smavgs executable on the fixed folder. The example uses Gateway’s local module support. [Graftcode local Gateway guide](https://docs.graftcode.com/how-to-guides/run-gateway-locally) · [Gateway 1.5.2 release](https://github.com/grft-dev/graftcode-gateway/releases/tag/v1.5.2)

**1. Start your Gateway.** Install the official `gg` command for the host, then paste this from the extracted kit. Use a local development host. The test used the library inside the combined kit on an Intel Mac. The Gateway process can find it from the variables below. Model publication and Vision are disabled in this example. Gateway’s listeners and access controls follow its own configuration.

~~~sh
kit="$PWD"
python_home="$kit/libexec/python"
library=$("$python_home/bin/python3" -I -c 'import sysconfig; print(sysconfig.get_config_var("LDLIBRARY"))')
library="$python_home/lib/$library"
SMAVGS_BIN="$kit/smavgs" SMAVGS_ROOT="$kit/examples/smavg-history" \
PYTHONHOME="$python_home" HYPERTUBE_PYTHON_RUNTIME_PATH="$library" PYTHONDONTWRITEBYTECODE=1 \
gg --runtime python --modules "$kit/examples/integrations/receiver" \
  --port 19733 --httpPort 19734 --tcpPort 19735 --http2Port 19736 --GSMU=false --GV=false
~~~

**2. Make the calls.** Leave Gateway running. Open another terminal in the same kit folder and use the environment created above. This client negotiates an MCP session, discovers the three methods and calls them through Gateway. If you changed the port, pass the matching URL. Stop the Gateway you started with Control-C afterward.

~~~sh
.rpc-venv/bin/python examples/integrations/check.py graftcode --bin "$PWD/smavgs" --endpoint http://127.0.0.1:19733/mcp
~~~

The pinned run counted 22,184 tokens for four exact file results. The alternative included 689 tokens for the full scan result with its map, 181 for the search and 5,445 for the verified file. Total **6,315 tokens, 3.51×, 71.53% fewer**. The counter includes both copies when Gateway supplies text and structured content.

## gRPC and Apache Thrift

These two US-origin projects offer cross-language remote procedures and generated clients. gRPC originated at Google. Apache Thrift originated at Facebook. The smoke runs use generated Python clients on loopback, with the same receiver, data and SHA-256 checks. Projects in other supported languages can generate clients from the supplied interfaces. [gRPC project](https://grpc.io/about/) · [gRPC code generation](https://grpc.io/docs/languages/python/quickstart/) · [Apache Thrift origins](https://thrift.apache.org/about) · [Apache Thrift Python tutorial](https://thrift.apache.org/tutorial/py.html)

**gRPC.** The runner generates a client and service from `context.proto`, starts a local server on an available port, makes all seven calls and closes the server. The protocol compiler is included in the example’s Python dependencies.

~~~sh
.rpc-venv/bin/python examples/integrations/check.py grpc --bin "$PWD/smavgs"
~~~

**Apache Thrift.** Install the Apache Thrift compiler for your development machine. The Python runtime is in the example dependencies. We tested compiler and runtime 0.22.0. The runner generates the client, opens a real local TCP connection and calls the binary-protocol service. For a compiler outside PATH, add `--thrift-compiler /absolute/path/to/thrift`.

~~~sh
.rpc-venv/bin/python examples/integrations/check.py thrift --bin "$PWD/smavgs"
~~~

Each SDK returned **9,646 → 2,725 tokens** across its text fields. The guided run included 282 tokens for the scan receipt, 69 for search and 2,374 for the full verified file. Both used the same strings and achieved **3.54×, 71.75% fewer result tokens**. [Protocol Buffers interface](../examples/integrations/context.proto) · [Thrift interface](../examples/integrations/context.thrift)

## Use your own project

Set `SMAVGS_BIN` to the absolute path of the installed Rust command and `SMAVGS_ROOT` to the project the service should read. The operator chooses both. A remote method accepts only a brief budget, a search query or a relative path and fingerprint. Native MCP expansion is limited to 1 MiB per file. Use the CLI for a larger exact file.

Use `scan(140)` for a verified map and receipt. Use `search("filename")` to obtain a path and SHA-256. Pass both to `expand(path, sha256)`. The example opens a fresh native stdio process per request. For a long-lived local application, the native server also supports Streamable HTTP on loopback. [Agent transports](AGENTS.md)

The seven-call benchmark uses an intentionally fixed public sample. It reads all four files for its baseline, then runs the three guided calls for comparison. Every expansion must match the original bytes before a result is recorded. These tests establish working interoperability in this project. The measurements cover the returned application data and exclude protocol headers, model output and provider prices. [Reproducible runner](../examples/integrations/check.py)
