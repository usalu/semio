"""⏳️ Run the exact non-CAD editor owners serially after priority work."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import runpy
import subprocess
import sys
import time
import tomllib
sys.dont_write_bytecode=True
from watch_priority_owners import alive, confirmed_alive, owners, parse_watch_args, positive_pid

TICKET=Path(__file__).resolve().parent
ROOT=TICKET.parents[6]
BASE=TICKET/"🗑️generated"
HELPER=runpy.run_path(str(TICKET/"watch-cad-cargo-lock-proof.py"))
GENERATORS=[("puzzle-3d","@semio-tech/puzzle-3d-rs:graph-generate",Path("✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🤖️generated/📇️registry/🦀️.rs")),("jack","@semio-tech/trinity-jack-rs:graph-generate",Path("✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/🔌️jack/🤖️generated/🏢️nakagin/🦀️.rs"))]
PREREQUISITES={"puzzle":"puzzle-3d","jack":"jack"}
TAGGED_SOURCE=Path("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🦀️.rs")
ISSUED_CALLER_SOURCE=Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧭️invocation/🟦️.ts")
WAIT_SECONDS=28800
SWEEP_SECONDS=129600
STEP_SECONDS=10800

def recovery_phases(receipts,summary):
    """🧾 Select only exact failed generators and predecessor-skipped dependents."""
    for (name,target,_),code in zip(GENERATORS,(124,1)):
        row=receipts.get(name,{})
        if row.get("name")!="generate-"+name or row.get("status")!="failed" or row.get("exitCode")!=code or row.get("command")!=["repo","run",target,"--configuration=prototype"]:raise ValueError("prior generator receipt mismatch")
    if summary.get("version")!=1 or not isinstance(summary.get("results"),list):raise ValueError("prior sweep summary required")
    for row in receipts.values():
        if [item for item in summary["results"] if item.get("name")==row["name"]]!=[row]:raise ValueError("prior summary and receipt disagree")
    for name,reason in (("check-puzzle","generator-failed"),("check-jack","generator-failed"),("runtime-puzzle","check-not-passed")):
        found=[row for row in summary["results"] if row.get("name")==name]
        if len(found)!=1 or found[0].get("status")!="skipped" or found[0].get("reason")!=reason:raise ValueError("dependent phase was not uniquely skipped: "+name)
    return {"puzzle","jack"}

def prior_evidence():
    """🔒 Bind the two observed failure receipts and their original logs."""
    previous=BASE/"menu-owner-deferred-sweep-fresh-wasm-priority"
    files=[previous/("generate-"+name+suffix) for name,_,_ in GENERATORS for suffix in (".receipt.json",".log")]
    if any(p.is_symlink() or not p.is_file() for p in files):raise ValueError("regular prior evidence required")
    data={p.name:p.read_bytes() for p in files}
    receipts={name:json.loads(data["generate-"+name+".receipt.json"]) for name,_,_ in GENERATORS}
    if any(row.get("log")!="generate-"+name+".log" for name,row in receipts.items()):raise ValueError("prior log reference mismatch")
    if b"Reading the project graph slice" not in data["generate-puzzle-3d.log"] or b"waiting for a free slice worker" not in data["generate-puzzle-3d.log"] or b"e5c869bf" not in data["generate-jack.log"] or b"Declared repository runtime entry required" not in data["generate-jack.log"]:raise ValueError("prior failure evidence mismatch")
    return receipts,{name:hashlib.sha256(value).hexdigest() for name,value in data.items()}

def census():
    command=["repo","tools","exec","--light","bun","--",str(TICKET/"cad-component-census.ts")]
    result=subprocess.run(command,cwd=ROOT,check=True,capture_output=True,text=True,timeout=40)
    rows=json.loads(result.stdout)
    if not isinstance(rows,list) or not rows or len({row["pid"] for row in rows})!=len(rows):raise ValueError("invalid process census")
    return {row["pid"]:row for row in rows}

def main():
    if any(arg.split("=",1)[0] in {"--recover-from","--check-only","--prove-owner"} for arg in sys.argv[1:]):
        parser=argparse.ArgumentParser(description=__doc__)
        mode=parser.add_mutually_exclusive_group(required=True)
        mode.add_argument("--recover-from",choices=["fresh-wasm-priority"])
        mode.add_argument("--check-only",choices=["dag"])
        mode.add_argument("--prove-owner",choices=["procedural2d","flow",*PREREQUISITES])
        parser.add_argument("--prior-pid",type=positive_pid)
        parser.add_argument("--wait-pid",type=positive_pid,action="append",required=True)
        parser.add_argument("--label",required=True)
        args=parser.parse_args()
        if not re.fullmatch(r"[a-z0-9]+(?:-[a-z0-9]+)*",args.label) or len(args.label)>32 or args.label==args.recover_from or len(set(args.wait_pid))!=len(args.wait_pid):parser.error("fresh bounded label and distinct priority PIDs required")
        if bool(args.prior_pid)!=bool(args.recover_from):parser.error("--prior-pid is required for predecessor recovery")
    else:args=parse_watch_args()
    recovery=getattr(args,"recover_from",None)
    check_only=getattr(args,"check_only",None)
    prove_owner=getattr(args,"prove_owner",None)
    selected_owner=check_only or prove_owner
    tracked_source={"dag":TAGGED_SOURCE,"procedural2d":ISSUED_CALLER_SOURCE}.get(selected_owner)
    priority=owners(args)
    log_path=BASE/("menu-owner-deferred-watch-"+args.label+".log")
    sweep_dir=BASE/("menu-owner-deferred-sweep-"+args.label)
    with log_path.open("x",encoding="utf-8",buffering=1) as log:
        def say(line):print(line,file=log,flush=True)
        scopes=json.loads((TICKET/"menu-sweep-scopes.json").read_text())["scopes"]
        if len(scopes)!=10 or len({row["package"] for row in scopes})!=10:raise ValueError("exact ten distinct menu scopes required")
        if selected_owner:
            scopes=[row for row in scopes if row["name"]==selected_owner]
            if len(scopes)!=1 or prove_owner and not (scopes[0]["runtimeContextMenu"] or prove_owner in PREREQUISITES):raise ValueError("unique owner scope required")
        if recovery:
            prior_watch=BASE/("menu-owner-deferred-watch-"+recovery+".log")
            if prior_watch.is_symlink() or not prior_watch.is_file() or not prior_watch.read_text().startswith("Owner PID %d; awaiting " % args.prior_pid):raise ValueError("prior owner log mismatch")
            receipts,proof=prior_evidence()
            prior_text=prior_watch.read_text()
            for name,target,_ in GENERATORS:
                started="Starting generate-"+name+": "+json.dumps(["repo","run",target,"--configuration=prototype"],ensure_ascii=False)
                terminal="generate-"+name+" failed exit="+str(receipts[name].get("exitCode"))+" matched=0"
                if prior_text.splitlines().count(started)!=1 or prior_text.splitlines().count(terminal)!=1 or prior_text.index(started)>prior_text.index(terminal):raise ValueError("prior generator owner log mismatch")
            row=census().get(args.prior_pid)
            if not row or "watch-menu-owner-sweep.py" not in row["command"] or not re.search(r"(?:^|\s)--label(?:=|\s+)fresh-wasm-priority(?:\s|$)",row["command"]):raise ValueError("prior owner must be positively live at arming")
            birth=row["started"]
            claim=BASE/"menu-owner-fresh-wasm-priority-recovery.claim"
            with claim.open("x",encoding="utf8") as output:json.dump({"pid":os.getpid(),"label":args.label,"priorPid":args.prior_pid,"priorBirth":birth,"evidence":proof},output);output.flush();os.fsync(output.fileno())
            say("Recovery armed for prior birth "+json.dumps({"pid":args.prior_pid,"started":birth,"evidence":proof}))
        say("Owner PID %d; awaiting %s"%(os.getpid(),json.dumps(priority)))
        query=["repo","tools","exec","--light","bun","--","-e","const p=require(\"./🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts\");process.stdout.write(p.hostWardenDirectoryV1())"]
        try:directory=Path(subprocess.run(query,cwd=ROOT,check=True,capture_output=True,text=True,timeout=30).stdout.strip())
        except (OSError,subprocess.SubprocessError) as error:say("SKIPPED: warden path unavailable: "+str(error));return 2
        pending=dict(priority);deadline=time.monotonic()+WAIT_SECONDS
        while time.monotonic()<deadline:
            for name,pid in list(pending.items()):
                if not alive(pid):say("Priority %s PID %d ended"%(name,pid));del pending[name]
            if not pending:
                try:
                    prior_live=recovery and (row:=census().get(args.prior_pid)) is not None and row["started"]==birth
                    if not prior_live:
                        state=json.loads((directory/"state.json").read_text());age=time.time()*1000-state["atMs"]
                        if state.get("mode")=="enforce" and state.get("hold") is False and 0<=age<15000 and confirmed_alive(state["pid"]):break
                except subprocess.SubprocessError as error:say("Waiting for process census: "+str(error))
                except (OSError,ValueError,TypeError,KeyError):pass
            time.sleep(10)
        else:say("SKIPPED: priority owners or clear fresh warden unavailable: "+str(pending));return 124
        if recovery:
            current,now=prior_evidence()
            if now!=proof or current!=receipts or not prior_watch.read_text().startswith(prior_text):raise ValueError("prior evidence changed while waiting")
            summary_path=BASE/("menu-owner-deferred-sweep-"+recovery)/"summary.json"
            if summary_path.is_symlink() or not summary_path.is_file():raise ValueError("prior terminal summary required")
            selected=recovery_phases(receipts,json.loads(summary_path.read_text()))
            scopes=[row for row in scopes if row["name"] in selected]
            if len(scopes)!=2 or {row["name"] for row in scopes}!=selected or sum(bool(row["runtimeContextMenu"]) for row in scopes)!=1 or not next(row for row in scopes if row["name"]=="puzzle")["runtimeContextMenu"]:raise ValueError("dependent scope identity changed")
        sweep_dir.mkdir(exist_ok=False)
        stop=time.monotonic()+SWEEP_SECONDS;results=[]
        def run(name,cmd,manifest=None,match_tests=False):
            if time.monotonic()>=stop:
                result={"name":name,"status":"skipped","reason":"sweep-deadline"};results.append(result);return result
            path=sweep_dir/(name+".log");limits=sweep_dir/(name+".source-limits.log")
            sources=tuple(source for source in (manifest,tracked_source) if source is not None)
            expected={item:hashlib.sha256((ROOT/item).read_bytes()).hexdigest() for item in sources}
            say("Starting "+name+": "+json.dumps(cmd,ensure_ascii=False))
            with path.open("x",encoding="utf-8") as output:
                child=subprocess.Popen(cmd,cwd=ROOT,stdout=output,stderr=subprocess.STDOUT,env={**os.environ,"SEMIO_LANGUAGE":"en"})
                try:code=child.wait(timeout=min(STEP_SECONDS,max(1,stop-time.monotonic())))
                except subprocess.TimeoutExpired:
                    child.terminate()
                    try:child.wait(timeout=30)
                    except subprocess.TimeoutExpired:child.kill();child.wait()
                    code=124
            snapshot=None;observed=None;passed=[]
            with path.open(encoding="utf-8",errors="replace") as stream,limits.open("x",encoding="utf-8") as source:
                for line in stream:
                    m=re.search(r"Source snapshot (sha256:[a-f0-9]{12,64})\b",line)
                    if m:snapshot=m.group(1)
                    m=re.search(r"Recorded source digest (sha256:[a-f0-9]{12,64})\b",line)
                    if m:observed=m.group(1)
                    if "source-admission" in line.lower() or "source limit" in line.lower() or "source-limit" in line.lower():source.write(line)
                    if match_tests and re.search(r"^test .*context_menu.* \.\.\. ok\s*$",line):passed.append(line.strip())
            proof=HELPER["witness"](snapshot,expected) if snapshot else None
            status="passed" if code==0 and (not match_tests or passed) and (manifest is None or proof is not None) else "failed" if code!=0 else "unverified"
            result={"name":name,"status":status,"exitCode":code,"command":cmd,"snapshot":proof,"observedLiveDigest":observed,"tests":passed,"log":path.name,"sourceLimits":limits.name}
            (sweep_dir/(name+".receipt.json")).write_text(json.dumps(result,ensure_ascii=False,indent=2)+"\n")
            results.append(result);say(name+" "+status+" exit="+str(code)+" matched="+str(len(passed)));return result
        generated={}
        for name,target,generator_output in GENERATORS:
            if selected_owner and PREREQUISITES.get(selected_owner)!=name:continue
            result=run("generate-"+name,["repo","run",target,"--configuration=prototype"])
            if result["status"]=="passed" and (ROOT/generator_output).is_file():
                generated[name]=True;result["output"]={"path":str(generator_output),"sha256":hashlib.sha256((ROOT/generator_output).read_bytes()).hexdigest()};(sweep_dir/("generate-"+name+".receipt.json")).write_text(json.dumps(result,ensure_ascii=False,indent=2)+"\n")
            else:
                generated[name]=False
                if result["status"]=="passed":result["status"]="unverified";result["reason"]="expected-output-missing";(sweep_dir/("generate-"+name+".receipt.json")).write_text(json.dumps(result,ensure_ascii=False,indent=2)+"\n")
                say("Generator output unavailable or failed: "+name)
        checks={}
        for row in scopes:
            name=row["name"];manifest=Path(row["manifest"])
            if tomllib.loads((ROOT/manifest).read_text())["package"]["name"]!=row["package"]:raise ValueError("package identity changed: "+name)
            prerequisite=PREREQUISITES.get(name)
            if prerequisite and not generated[prerequisite]:
                checks[name]=False;results.append({"name":"check-"+name,"status":"skipped","reason":"generator-failed"});say("Skipping "+name+": generator failed");continue
            cmd=["repo","cargo","--store=shared","--configuration=prototype","--parallelism=1","--","check","--manifest-path",str(ROOT/manifest),"--tests","-p",row["package"]]
            checks[name]=run("check-"+name,cmd,manifest)["status"]=="passed"
        for row in (() if check_only else scopes):
            if not row["runtimeContextMenu"]:continue
            name=row["name"];manifest=Path(row["manifest"])
            if not checks.get(name):results.append({"name":"runtime-"+name,"status":"skipped","reason":"check-not-passed"});continue
            cmd=["repo","cargo","--store=shared","--configuration=prototype","--parallelism=1","--","test","--manifest-path",str(ROOT/manifest),"--tests","-p",row["package"],"context_menu","--","--test-threads=1"]
            run("runtime-"+name,cmd,manifest,True)
        (sweep_dir/"summary.json").write_text(json.dumps({"version":1,"results":results},ensure_ascii=False,indent=2)+"\n")
        expected=1 if check_only else 5 if recovery else 20
        if prove_owner:expected=1+int(prove_owner in PREREQUISITES)+int(scopes[0]["runtimeContextMenu"])
        ok=len(results)==expected and all(row["status"]=="passed" for row in results)
        if recovery:claim.unlink()
        say("Sweep "+("PASS" if ok else "INCOMPLETE")+"; per-owner receipts "+str(sweep_dir));return 0 if ok else 2

if __name__=="__main__":raise SystemExit(main())
