"""⏳️ Run the source-bound shell cancellation law once after priority work."""
import hashlib
import json
import os
from pathlib import Path
import re
import runpy
import subprocess
import time
from watch_priority_owners import alive, confirmed_alive, owners, parse_watch_args

TICKET=Path(__file__).resolve().parent
ROOT=TICKET.parents[6]
OUT=TICKET/"🗑️generated"
OWNER=runpy.run_path(str(TICKET/"watch-cad-cargo-lock-proof.py"))
BASE=Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine")
TEST=BASE/"🧪️tests/💾️natural-scope/🟦️.tsx"
SOURCES=[TEST,TEST.with_name("🔣️.json"),BASE/"🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx",Path("🧰️framework/🔨️modules/🧾️app-channel/🧳️archive-transfer/🟦️.ts")]
WAIT_SECONDS=28800
RUN_SECONDS=1800

def exact_vitest_pass(doc):
    """✅️ Requires actual positive passing Vitest work with no failing cases."""
    if not isinstance(doc,dict) or doc.get("version")!=1 or doc.get("status")!="passed":return False
    rows=doc.get("files")
    if not isinstance(rows,list) or len(rows)!=1 or not isinstance(rows[0],dict):return False
    row=rows[0];passed=row.get("pass");failed=row.get("fail")
    return row.get("file")==str(TEST) and row.get("mode")=="vitest" and row.get("status")=="passed" and not row.get("unverified") and type(passed) is int and passed>0 and type(failed) is int and failed==0


def main():
    args=parse_watch_args()
    priority=owners(args)
    log_path=OUT/("cad-shell-cancellation-law-watch-"+args.label+".log")
    with log_path.open("x",encoding="utf-8",buffering=1) as log:
        def say(line): print(line,file=log,flush=True)
        hashes={p:hashlib.sha256((ROOT/p).read_bytes()).hexdigest() for p in SOURCES}
        say("Owner PID %d; awaiting %s; source hashes %s"%(os.getpid(),json.dumps(priority),json.dumps({str(p):h for p,h in hashes.items()},ensure_ascii=False)))
        query=["repo","tools","exec","--light","bun","--","-e","const p=require(\"./🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts\");process.stdout.write(p.hostWardenDirectoryV1())"]
        try: directory=Path(subprocess.run(query,cwd=ROOT,check=True,capture_output=True,text=True,timeout=30).stdout.strip())
        except (OSError,subprocess.SubprocessError) as error: say("SKIPPED: warden path unavailable: "+str(error)); return 2
        pending=dict(priority); deadline=time.monotonic()+WAIT_SECONDS
        while time.monotonic()<deadline:
            for name,pid in list(pending.items()):
                if not alive(pid): say("Priority %s PID %d ended"%(name,pid)); del pending[name]
            if not pending:
                try:
                    state=json.loads((directory/"state.json").read_text());age=time.time()*1000-state["atMs"]
                    if state.get("mode")=="enforce" and state.get("hold") is False and 0<=age<15000 and confirmed_alive(state["pid"]): break
                except (OSError,ValueError,TypeError,KeyError): pass
            time.sleep(10)
        else: say("SKIPPED: priority owners or clear fresh warden unavailable: "+str(pending)); return 124
        if any(hashlib.sha256((ROOT/p).read_bytes()).hexdigest()!=h for p,h in hashes.items()): say("SKIPPED: checked sources changed while waiting"); return 2
        cmd=["repo","test-file","--json","--",str(TEST)];say("Starting once: "+json.dumps(cmd,ensure_ascii=False))
        result=OUT/("cad-shell-cancellation-law-result-"+args.label+".json");diagnostics=OUT/("cad-shell-cancellation-law-stderr-"+args.label+".log")
        with result.open("x",encoding="utf-8") as stdout,diagnostics.open("x",encoding="utf-8") as stderr:
            child=subprocess.Popen(cmd,cwd=ROOT,stdout=stdout,stderr=stderr)
            try: code=child.wait(timeout=RUN_SECONDS)
            except subprocess.TimeoutExpired:
                child.terminate()
                try:child.wait(timeout=30)
                except subprocess.TimeoutExpired:child.kill();child.wait()
                say("REFUSED: test-file owner deadline elapsed");return 124
        text=diagnostics.read_text(encoding="utf-8",errors="replace")+"\n"+result.read_text(encoding="utf-8",errors="replace")
        match=re.search(r"Source snapshot (sha256:[a-f0-9]{12,64})\b",text)
        proof=OWNER["witness"](match.group(1),hashes) if match else None
        try:
            doc=json.loads(result.read_text());passed=exact_vitest_pass(doc)
        except (OSError,ValueError,TypeError,AttributeError):passed=False
        if proof:(OUT/("cad-shell-cancellation-law-source-"+args.label+".json")).write_text(json.dumps(proof,ensure_ascii=False,indent=2)+"\n")
        ok=code==0 and passed and proof is not None;say("%s: exit=%d, exact-owner=%s, source=%s"%("PASS" if ok else "REFUSED",code,passed,"verified" if proof else "unverified"));return 0 if ok else 2

if __name__=="__main__":raise SystemExit(main())
