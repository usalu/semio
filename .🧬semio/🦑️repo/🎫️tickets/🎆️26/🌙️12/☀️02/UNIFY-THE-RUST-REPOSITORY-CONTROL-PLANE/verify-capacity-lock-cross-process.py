"""🔒️ Exercise isolated capacity-lock actors against a neutral interleaving corpus."""
import argparse
import json
import os
from pathlib import Path
import queue
import signal
import shutil
import subprocess
import sys
import tempfile
import threading

TICKET=Path(__file__).resolve().parent
VECTORS=json.loads((TICKET/"capacity-lock-conformance.json").read_text(encoding="utf-8"))

def lock(file):
    if os.name=="nt":
        import msvcrt
        file.seek(0)
        try: msvcrt.locking(file.fileno(),msvcrt.LK_NBLCK,1)
        except OSError: return False
    else:
        import fcntl
        try: fcntl.flock(file.fileno(),fcntl.LOCK_EX|fcntl.LOCK_NB)
        except BlockingIOError: return False
    return True

def unlock(file):
    if os.name=="nt":
        import msvcrt
        file.seek(0);msvcrt.locking(file.fileno(),msvcrt.LK_UNLCK,1)
    else:
        import fcntl
        fcntl.flock(file.fileno(),fcntl.LOCK_UN)

def initialize(root):
    root=Path(root)
    if root.exists():
        if json.loads((root/"contract.json").read_text())!={"version":1}: raise ValueError("unknown store")
        return
    root.mkdir();(root/"contract.json").write_text(json.dumps({"version":1}));(root/"lock").write_bytes(b"0");(root/"grants").mkdir()

def reference(root):
    root=Path(root);held=False;file=None
    try:
        if json.loads((root/"contract.json").read_text())!={"version":1}: raise ValueError("unknown store")
        file=(root/"lock").open("r+b",buffering=0)
        print(json.dumps({"ready":True}),flush=True)
    except (OSError,ValueError,json.JSONDecodeError):
        print(json.dumps({"ready":False,"error":"unknown-store"}),flush=True);return
    for line in sys.stdin:
        request=json.loads(line);op=request["op"]
        if op=="acquire":
            if held: result="already-held"
            elif lock(file): held=True;result="acquired"
            else: result="busy"
        elif op=="release":
            if held: unlock(file);held=False;result="released"
            else: result="not-held"
        elif op=="write":
            if not held: result="not-held"
            else: (root/"grants"/"test_grant.json").write_text(json.dumps({"id":"test_grant","revision":1,"operation":"command","jobs":1,"cpu":1,"reservedMegabytes":64,"observedMegabytes":0,"pid":os.getpid(),"startMs":1,"bootAtMs":0,"admittedAtMs":1,"label":request["value"]},ensure_ascii=False),encoding="utf-8");result="written"
        elif op=="holds": result="held" if held else "not-held"
        elif op=="exit": print(json.dumps({"result":"bye"}),flush=True);break
        else: result="invalid"
        print(json.dumps({"result":result}),flush=True)
    file.close()

class Actor:
    def __init__(self,command,root):
        self.process=subprocess.Popen([*command,str(root)],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True,bufsize=1)
        self.lines=queue.Queue()
        threading.Thread(target=lambda:[self.lines.put(line) for line in self.process.stdout],daemon=True).start()
        self.ready=self.read()
    def read(self):
        try: return json.loads(self.lines.get(timeout=10))
        except queue.Empty: raise AssertionError(("actor timeout",self.process.poll()))
    def call(self,op,**kwargs):
        self.process.stdin.write(json.dumps({"op":op,**kwargs},ensure_ascii=False)+"\n");self.process.stdin.flush()
        return self.read()["result"]
    def close(self):
        if self.ready.get("ready") is False:
            try: self.process.wait(timeout=5)
            except subprocess.TimeoutExpired: self.process.kill();self.process.wait(timeout=5)
            return
        if self.process.poll() is None:
            try: self.call("exit");self.process.wait(timeout=5)
            except Exception: self.process.kill();self.process.wait(timeout=5)

def run(command):
    records=[]
    with tempfile.TemporaryDirectory(prefix="cap-lock-",dir=TICKET/"🗑️generated") as temporary:
        root=Path(temporary)/"ledger"
        init=subprocess.run([*command,"--init",str(root)],capture_output=True,text=True,timeout=10)
        assert init.returncode==0,(init.returncode,init.stderr)
        again=subprocess.run([*command,"--init",str(root)],capture_output=True,text=True,timeout=10)
        assert again.returncode==0,(again.returncode,again.stderr)
        a=Actor(command,root);b=Actor(command,root)
        try:
            assert a.ready=={"ready":True} and b.ready=={"ready":True}
            assert a.call("acquire")=="acquired" and b.call("acquire")=="busy"
            assert a.call("release")=="released" and b.call("acquire")=="acquired"
            assert b.call("write",value=VECTORS["marker"])=="written"
            assert a.call("release")=="not-held" and b.call("holds")=="held" and a.call("acquire")=="busy"
            record=json.loads((root/"grants"/"test_grant.json").read_text(encoding="utf-8"))
            assert record["id"]=="test_grant" and record["label"]==VECTORS["marker"] and record["pid"]==b.process.pid and all(key in record for key in ("startMs","bootAtMs","admittedAtMs","operation","jobs","cpu","reservedMegabytes","observedMegabytes")),record
            bun=shutil.which("bun");assert bun,"Bun required for independent Ajv validation"
            checked=subprocess.run([bun,str(TICKET/"validate-capacity-grant-ajv.mjs")],input=json.dumps(record,ensure_ascii=False),capture_output=True,text=True,timeout=10)
            assert checked.returncode==0 and checked.stdout.strip()=="valid",(checked.returncode,checked.stdout,checked.stderr)
            assert b.call("release")=="released"
            records.extend(["cross-process-overlap","stale-release"])
            assert a.call("acquire")=="acquired"
            assert b.call("acquire")=="busy"
            if os.name!="nt":
                os.kill(a.process.pid,signal.SIGSTOP)
                _,state=os.waitpid(a.process.pid,os.WUNTRACED)
                assert os.WIFSTOPPED(state)
                assert b.call("acquire")=="busy"
            a.process.kill();a.process.wait(timeout=10)
            assert b.call("acquire")=="acquired" and b.call("release")=="released"
            records.append("crash-release")
            for _ in range(next(row["rounds"] for row in VECTORS["cases"] if row["id"]=="repeated-acquisition")):
                assert b.call("acquire")=="acquired" and b.call("release")=="released"
            records.append("repeated-acquisition")
        finally: a.close();b.close()
        unknown=Path(temporary)/"unknown";unknown.mkdir();(unknown/"foreign").write_bytes(b"unchanged")
        refused=subprocess.run([*command,"--init",str(unknown)],capture_output=True,text=True,timeout=10)
        assert refused.returncode!=0 and sorted(x.name for x in unknown.iterdir())==["foreign"]
        c=Actor(command,unknown)
        try:
            assert c.ready.get("ready") is False
            assert sorted(x.name for x in unknown.iterdir())==["foreign"] and (unknown/"foreign").read_bytes()==b"unchanged"
            records.append("unknown-store")
        finally: c.close()
    print(json.dumps({"version":1,"actor":command[0],"cases":records},ensure_ascii=False))

if __name__=="__main__":
    parser=argparse.ArgumentParser();parser.add_argument("--reference-worker",action="store_true");parser.add_argument("--init");parser.add_argument("--actor");parser.add_argument("root",nargs="?");args=parser.parse_args()
    if args.reference_worker and args.init: initialize(args.init)
    elif args.reference_worker: reference(args.root)
    else: run([args.actor] if args.actor else [sys.executable,str(Path(__file__).resolve()),"--reference-worker"])
