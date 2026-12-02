"""Compare one direct call, a minimal Python HTTP route, and the Smavgs RPC path."""
import argparse
import http.client
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
from pathlib import Path
import platform
import shutil
import statistics
import subprocess
import sys
import tempfile
import threading
import time

REPO = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(REPO / "examples"))
from energy import Energy


class Baseline(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def do_POST(self):
        if self.path != "/calculate_bill":
            self.send_error(404)
            return
        args = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        data = json.dumps(Energy.calculate_bill(**args)).encode()
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def log_message(self, *args):
        pass


def measure(action, samples):
    assert action() == 60.0
    times = []
    for _ in range(samples):
        start = time.perf_counter_ns()
        result = action()
        times.append((time.perf_counter_ns() - start) / 1000)
        assert result == 60.0
    times.sort()
    return {"samples": samples, "p50_us": round(statistics.median(times),3),
            "p95_us": round(times[(95*samples+99)//100-1],3)}


def run(binary, samples, tmp):
    contract = tmp / "energy.json"
    subprocess.run([binary,"expose",str(REPO/"examples/energy.py"),"--root",str(REPO/"examples"),
                    "--only","Energy.calculate_bill","-o",str(contract)],check=True,stdout=subprocess.DEVNULL)
    plain = ThreadingHTTPServer(("127.0.0.1",0),Baseline)
    thread = threading.Thread(target=plain.serve_forever,daemon=True)
    thread.start()
    app = subprocess.Popen([binary,"serve","--root",str(REPO/"examples"),"--module",str(contract),"--port","0"],
                           stderr=subprocess.PIPE,text=True)
    raw = http.client.HTTPConnection("127.0.0.1",plain.server_port,timeout=5)
    rpc = None
    try:
        endpoint = app.stderr.readline().strip().split()[-1]
        rpc = http.client.HTTPConnection("127.0.0.1",int(endpoint.rsplit(":",1)[1]),timeout=5)
        def post(connection,path,obj):
            connection.request("POST",path,json.dumps(obj),{"Content-Type":"application/json"})
            response = connection.getresponse()
            assert response.status == 200
            return json.load(response)
        request = {"jsonrpc":"2.0","id":1,"method":"call","params":{"method":"Energy.calculate_bill","arguments":{"kwh":250}}}
        start = time.perf_counter_ns()
        assert post(rpc,"/rpc",request)["result"] == 60.0
        first = round((time.perf_counter_ns() - start)/1000,3)
        return {"platform":platform.system()+" "+platform.machine(),"unit":"microseconds per completed call",
                "first_smavgs_http_call_us":first,
                "direct_python":measure(lambda:Energy.calculate_bill(250),samples),
                "persistent_python_http":measure(lambda:post(raw,"/calculate_bill",{"kwh":250}),samples),
                "smavgs_http_python_receiver":measure(lambda:post(rpc,"/rpc",request)["result"],samples)}
    finally:
        raw.close()
        if rpc:rpc.close()
        app.terminate()
        app.wait(5)
        plain.shutdown()
        plain.server_close()
        thread.join()


if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--bin",default="smavgs")
    p.add_argument("--samples",type=int,default=100)
    p.add_argument("--out",type=Path)
    args=p.parse_args()
    if args.samples<1:p.error("samples must be positive")
    binary=str(Path(shutil.which(args.bin) or args.bin).resolve(strict=True))
    with tempfile.TemporaryDirectory() as t:data=run(binary,args.samples,Path(t))
    report=json.dumps(data,indent=2)+"\n"
    if args.out:
        with args.out.open("x") as out:out.write(report)
    print(report,end="")
