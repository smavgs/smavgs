# 🐲 Smavgs through the Graftcode Gateway

The Node example opens an MCP session on the official Graftcode Gateway, discovers the receiver’s method name, and requests a 100-token context brief. The Gateway calls a typed Python facade, which runs the real Rust executable on a folder chosen by the operator. The demonstration uses the public Graftcode rules corpus itself.

~~~sh
# From the Smavgs checkout, with smavgs, Node 22+ and the official gg on PATH
python3 scripts/fetch_demo.py ../smavgs-rules
export SMAVGS_DEMO_ROOT="$(cd ../smavgs-rules && pwd)"
export SMAVGS_BIN="$(command -v smavgs)"
gg --runtime python --modules ./examples/graftcode/receiver \
  --port 19733 --httpPort 19734 --tcpPort 19735 --http2Port 19736 --GSMU=false
~~~

From a second terminal:

~~~sh
node examples/graftcode/call.mjs http://127.0.0.1:19733/mcp
~~~

The verified response starts with “7 files, 130217 bytes.” The receipt records the discovered tool, generated interface and returned text. Graftcode’s model upload was disabled for this run. A generated Graftcode cloud SDK is a separate integration path. [Gateway receipt](receipt.json) · [Official Gateway v1.5.2](https://github.com/grft-dev/graftcode-gateway/releases/tag/v1.5.2)

On an Intel Mac with a separately installed Python, set `HYPERTUBE_PYTHON_RUNTIME_PATH` to the full path to the matching `libpython3.x.dylib` and, if needed, `PYTHONHOME` to that interpreter’s installation prefix for the Gateway process. Use the port printed by your Gateway. [Graftcode runtime-path reference](https://docs.graftcode.com/reference/environment-variable-reference)

For the full compression and discovery comparison, run `python3 scripts/proof.py --corpus ../smavgs-rules`. Each file’s upstream revision, path, digest and length are in [corpus.json](corpus.json).
