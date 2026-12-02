"""Run the end-to-end CLI, generated client, MCP, and loopback transport checks."""
import argparse
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import urllib.request
import urllib.error

REPO = Path(__file__).resolve().parents[1]


def run(binary, tmp):
    source = tmp / "energy.py"
    shutil.copyfile(REPO / "examples/energy.py",source)
    root = tmp
    contract, ledger = tmp / "energy.json", tmp / "calls.jsonl"
    env = dict(os.environ, SMAVGS_BIN=str(binary))
    def proc(*args, check=True, **kw):
        return subprocess.run([str(binary), *map(str,args)],text=True,check=check,capture_output=True,env=env,**kw)
    def cli(*args):
        return json.loads(proc(*args).stdout)

    result = cli("expose",source,"--root",root,"--only","Energy.calculate_bill,Energy.bill_for,echo_bytes","-o",contract)
    assert len(result["surface"]["methods"]) == 3
    assert cli("call",contract,"Energy.calculate_bill","--root",root,"--args",'{"kwh":250}',"--ledger",ledger)==60.0
    assert proc("call",contract,"Energy.calculate_bill","--root",root,"--args",'{"kwh":-1}',"--ledger",ledger,check=False).returncode!=0
    sys.path.insert(0, str(REPO))
    from runtime.direct import call as direct
    assert direct(contract, root, "Energy.bill_for", {"kwh":250}, result["sha256"]) == {"kwh":250.0,"total":60.0}
    summary = cli("ledger",ledger)
    assert (summary["successful_calls"],summary["failed_calls"])==(1,1)

    for lang in ("node","python"):
        proc("clients",contract,"--lang",lang,"-o",tmp/lang)
    js = """
      import assert from 'node:assert/strict';
      import {connect} from './node/client.mjs';
      const api = connect(process.cwd(), 'energy.json');
      assert.deepEqual(await api.Energy.bill_for({kwh:250}), {kwh:250,total:60});
      assert.deepEqual(await api.echo_bytes({payload:new Uint8Array([0,255])}),new Uint8Array([0,255]));
    """
    subprocess.run(["node","--input-type=module","-e",js],cwd=tmp,env=env,check=True)
    spec=importlib.util.spec_from_file_location("smavgs_test_client",tmp/"python/client.py")
    mod=importlib.util.module_from_spec(spec)
    sys.modules[mod.__name__]=mod
    spec.loader.exec_module(mod)
    api=mod.connect(str(root),str(contract),str(binary))
    assert api.Energy.bill_for(250)==mod.Bill(250,60)
    assert api.echo_bytes(b"\0\xff")==b"\0\xff"

    def req(i,method,p):
        return {"jsonrpc":"2.0","id":i,"method":method,"params":p}
    messages=[req(1,"initialize",{"protocolVersion":"2025-11-25"}),{"jsonrpc":"2.0","method":"notifications/initialized"},
              req(2,"tools/list",{}),req(3,"tools/call",{"name":"smavgs_search","arguments":{"query":"energy.py"}}),
              req(4,"tools/call",{"name":"smavgs_expand","arguments":{"path":"energy.py","sha256":hashlib.sha256(source.read_bytes()).hexdigest()}}),
              req(5,"tools/call",{"name":"smavgs_call","arguments":{"method":"Energy.calculate_bill","arguments":{"kwh":250}}})]
    replies=[json.loads(s) for s in proc("mcp","--root",root,"--module",contract,input="".join(json.dumps(m)+"\n" for m in messages)).stdout.splitlines()]
    assert [r["id"] for r in replies]==[1,2,3,4,5]
    assert json.loads(replies[3]["result"]["content"][0]["text"])["content"]==source.read_text()
    assert json.loads(replies[4]["result"]["content"][0]["text"])==60.0
    child=subprocess.Popen([str(binary),"serve","--root",str(root),"--module",str(contract),"--port","0","--ledger",str(ledger)],stderr=subprocess.PIPE,text=True,env=env)
    try:
        endpoint=child.stderr.readline().strip().split()[-1]
        assert endpoint.startswith("http://127.0.0.1:")
        assert json.load(urllib.request.urlopen(endpoint+"/status",timeout=5))["ready"]
        def post(path,data,**headers):
            h={"Content-Type":"application/json",**headers}
            with urllib.request.urlopen(urllib.request.Request(endpoint+path,data=data,headers=h),timeout=6) as resp:
                return resp.read(),resp.headers
        request=json.dumps(req(1,"call",{"method":"Energy.bill_for","arguments":{"kwh":250}})).encode()
        assert json.loads(post("/rpc",request)[0])["result"]["total"]==60
        assert "tools" in json.loads(post("/mcp",json.dumps(messages[2]).encode())[0])["result"]
        try:post("/rpc",request,Origin="https://example.test")
        except urllib.error.HTTPError as e:assert e.code==403
        else:raise AssertionError("cross-origin request was accepted")
        if shutil.which("zstd"):
            packed=subprocess.check_output(["zstd","-q","-c"],input=request)
            output,headers=post("/rpc",packed,**{"Content-Encoding":"zstd","Accept-Encoding":"zstd"})
            assert headers["Content-Encoding"]=="zstd"
            assert json.loads(subprocess.check_output(["zstd","-qdc"],input=output))["result"]["total"]==60
        bad=json.dumps(req(6,"call",{"method":"Energy.calculate_bill","arguments":{"kwh":-1}})).encode()
        assert "error" in json.loads(post("/rpc",bad)[0])
        assert json.loads(post("/rpc",request)[0])["result"]["total"] == 60
        original=source.read_bytes()
        source.write_bytes(original+b"\n# changed while serving\n")
        assert "source changed" in json.loads(post("/rpc",request)[0])["error"]["message"]
        source.write_bytes(original)
        ws = """
          const ws = new WebSocket(process.argv[1]);
          const timeout = setTimeout(() => process.exit(2), 5000);
          ws.onopen = () => ws.send(process.argv[2]);
          ws.onmessage = e => { if(JSON.parse(e.data).result.total !== 60) process.exit(1); clearTimeout(timeout); ws.close(); };
          ws.onerror = e => { console.error(e.message || e.error); process.exit(1); };
        """
        subprocess.run(["node","-e",ws,endpoint.replace("http:","ws:")+"/rpc",request.decode()],check=True,timeout=10)
    finally:
        child.terminate()
        child.wait(5)
    wire = cli("ledger", ledger)["wire"]
    assert wire["successful_responses"] >= 3 and wire["successful_response_body_bytes"] > 0 and wire["failed_responses"] == 2
    source.write_text(source.read_text()+"\n# source updated\n")
    assert proc("call",contract,"Energy.bill_for","--root",root,"--args",'{"kwh":250}',check=False).returncode
    fails=tmp/"refuse.py"
    fails.write_text("raise RuntimeError('must never run at discovery')\n\ndef unsupported(v: dict) -> str:\n    return str(v)\n")
    invalid=proc("expose",fails,"--root",root,"--only","unsupported","-o",tmp/"invalid.json",check=False)
    assert invalid.returncode and "unsupported type dict" in invalid.stderr and not (tmp/"invalid.json").exists()


if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--bin",default="smavgs")
    args=p.parse_args()
    binary=Path(shutil.which(args.bin) or args.bin).resolve(strict=True)
    with tempfile.TemporaryDirectory() as t:run(binary,Path(t))
    print("Passed: native CLI, typed Node and Python clients, model and byte conversion, MCP, HTTP, WebSocket, drift, ledger, static exposure.")
