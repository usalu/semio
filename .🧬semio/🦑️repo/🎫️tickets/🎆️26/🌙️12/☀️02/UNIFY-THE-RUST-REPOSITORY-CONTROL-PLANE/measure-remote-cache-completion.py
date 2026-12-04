"""⏱️ Measures process completion against the retained status presenter and enrolled checkout."""
import http.server
import json
import os
from pathlib import Path
import signal
import statistics
import subprocess
import sys
import tempfile
import threading
import time

checkout=Path.cwd()
ticket=Path(__file__).resolve().parent
generated=ticket/"🗑️generated"
native, retained, installed=(Path(arg).resolve() for arg in sys.argv[1:4])
fixture_only="--fixture-only" in sys.argv[4:]
enrolled_only="--enrolled-only" in sys.argv[4:]
native_only="--native-only" in sys.argv[4:]
build=checkout/"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build"
server_bytes=(build/"🌐️remote-cache/📊️status/🧪️tests/🔣️server.json").read_bytes()
credential="timing-fixture-bearer-19"

class Cache(http.server.BaseHTTPRequestHandler):
    def log_message(self,*_): pass

    def do_GET(self):
        self.server.arrivals.append(time.perf_counter())
        status=401 if self.headers.get("Authorization")!="Bearer "+credential else 200 if self.path=="/status" else 404
        payload=server_bytes if status==200 else b""
        self.send_response(status)
        self.send_header("Content-Length",str(len(payload)))
        self.end_headers()
        if payload: self.wfile.write(payload)
        self.server.replies.append(time.perf_counter())

def millis(seconds): return round(seconds*1000,2)

def run(command, environment, cwd, httpd=None, profile=False):
    if httpd is not None: httpd.arrivals.clear();httpd.replies.clear()
    begin=time.perf_counter()
    process=subprocess.Popen(command,cwd=cwd,env=dict(environment,**({"SEMIO_REPO_PROFILE":"json"} if profile else {})),
                             stdout=subprocess.PIPE,stderr=subprocess.PIPE)
    try:
        stdout,stderr=process.communicate(timeout=40)
    except subprocess.TimeoutExpired:
        wall=millis(time.perf_counter()-begin)
        process.send_signal(signal.SIGINT)
        stdout,stderr=process.communicate(timeout=8)
        return {"timeout":True,"wallMs":wall,"cancellationExit":process.returncode}
    end=time.perf_counter()
    record={"exit":process.returncode,"wallMs":millis(end-begin)}
    if httpd is not None and httpd.replies and httpd.arrivals:
        record.update(firstRequestMs=millis(httpd.arrivals[0]-begin),wireMs=millis(httpd.replies[-1]-httpd.arrivals[0]),
                      afterLastReplyMs=millis(end-httpd.replies[-1]),requests=len(httpd.replies))
    for line in stderr.splitlines():
        try: row=json.loads(line)
        except ValueError: continue
        if isinstance(row,dict):
            record.setdefault("profileKeys",[]).extend(row.keys())
            if "events" in row or "rows" in row:
                record["stages"]=[{key:item[key] for key in ("name","phase","start","duration","milliseconds","at","offsetMs","durationMs","count","detail") if key in item}
                                  for item in row.get("events",row.get("rows",[])) if isinstance(item,dict) and str(item.get("name",item.get("phase",""))).startswith(("remote-cache","cli.native","door.","bootstrap.","selection."))]
    try:
        doc=json.loads(stdout)
        record.update(configured=doc["configured"],facts=doc["resolution"]["factsState"] if doc["resolution"] else None,
                      credentialSource=(doc["resolution"] or {}).get("tokenFrom"),server=doc["server"] is not None,fault=(doc["serverFault"] or {}).get("reason"),
                      authorized=(doc["remote"] or {}).get("authorised"))
    except (ValueError,TypeError,KeyError):
        record.update(result="no closed status")
    return record

def medians(rows):
    return {key:round(statistics.median(row[key] for row in rows if key in row),2)
            for key in ("wallMs","firstRequestMs","wireMs","afterLastReplyMs") if any(key in row for row in rows)}

with tempfile.TemporaryDirectory(prefix="rc-timing-",dir=generated) as scratch:
    root=Path(scratch)
    (root/"🧰️framework").symlink_to(checkout/"🧰️framework",target_is_directory=True)
    (root/"package.json").write_text('{"workspaces":["p/core"]}')
    (root/"📋️project.json").write_text("{}")
    (root/"p/core").mkdir(parents=True)
    (root/"p/core/package.json").write_text('{"name":"@private/cache-timing-fixture","type":"module"}')
    env={key:value for key,value in os.environ.items() if not key.startswith(("SEMIO_REMOTE_CACHE_","SEMIO_FLEET_","SEMIO_REPO_PROFILE"))}
    env.update(SEMIO_WORKSPACE_ROOT=str(root),REPO_ROOT=str(root),SEMIO_FLEET_FETCH="off",SEMIO_LANGUAGE="en",
               SEMIO_REMOTE_CACHE_TEST_SOURCE=str(checkout),SEMIO_RUNTIME_CACHE=str(checkout/".cache/b/t/m"))
    programs={"native":[native,"--repo",root,"remote-cache","status"],"releasedPresenter":[retained,ticket/"verify-remote-cache-reference.ts"],
              "installed":[installed,"remote-cache","status"]}
    if fixture_only: del programs["installed"]
    if native_only: programs={"native":programs["native"]}
    with http.server.ThreadingHTTPServer(("127.0.0.1",0),Cache) as httpd:
        httpd.arrivals=[];httpd.replies=[]
        thread=threading.Thread(target=httpd.serve_forever,daemon=True);thread.start()
        report={}
        try:
            configured=dict(env,SEMIO_REMOTE_CACHE_ENDPOINT=f"http://127.0.0.1:{httpd.server_port}",SEMIO_REMOTE_CACHE_TOKEN=credential,SEMIO_REMOTE_CACHE_TIMEOUT_SECONDS="2")
            for label,local_env in (() if enrolled_only else (("unconfigured",env),("local",configured))):
                report[label]={}
                for name,command in programs.items():
                    rows=[run(command,local_env,root,httpd,profile=sample==0) for sample in range(3)]
                    report[label][name]={"median":medians(rows),"samples":rows}
        finally:
            httpd.shutdown();thread.join()
    real_env=dict(os.environ,SEMIO_WORKSPACE_ROOT=str(checkout),REPO_ROOT=str(checkout),SEMIO_LANGUAGE="en")
    real_env.pop("SEMIO_REPO_PROFILE",None)
    if not fixture_only:
        report["enrolled"]={}
        for name,binary in ((("native",native),) if native_only else (("native",native),("installed",installed))):
            rows=[run([binary,"remote-cache","status"],real_env,checkout,profile=True) for _ in range(1 if enrolled_only else 3)]
            report["enrolled"][name]={"median":medians(rows),"samples":rows}
    print(json.dumps(report,indent=2))
