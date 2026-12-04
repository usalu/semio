"""🌐️ Run signed CAD browser acceptance after each native preflight completes."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import signal
import subprocess
import time
from watch_priority_owners import process_state

TICKET=Path(__file__).resolve().parent
GENERATED=TICKET / "🗑️generated"
WORKERS={"g1-m04":("linux-x64","linux"),"g1-m05":("win32-x64","windows")}
TEST="🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/📐️cad-managed-browser/🟦️.ts"

def gate(row,platform,preflight):
    """🛂 Require actual ready and the existing preflight terminal record."""
    if not isinstance(row,dict) or row.get("ready") is not True or row.get("platform") != platform:
        return "wait"
    matches=re.findall(r"^Fleet preflight exited (-?\d+)$",preflight,re.MULTILINE)
    return "wait" if not matches else "run" if len(matches)==1 and matches[0]=="0" else "failed"

def resume_state(text):
    """🔎 Classify one retired browser log without accepting ambiguous submissions."""
    lines=text.splitlines();submissions=sum(line.startswith("Submitting signed browser test: ") for line in lines)
    if submissions==0 and lines and lines[-1]=="Readiness/preflight wait ended; no browser submitted":return "pending",None
    if submissions==1 and lines:
        start=next(i for i,line in enumerate(lines) if line.startswith("Submitting signed browser test: "))
        terminals=[i for i,line in enumerate(lines) if line.startswith("Fleet browser operation exited ")]
        terminal=re.fullmatch(r"Fleet browser operation exited (-?\d+); inspect signed result and test counts for browser verdict",lines[-1])
        if terminal and terminals==[len(lines)-1] and start<len(lines)-1 and not any(line=="Readiness/preflight wait ended; no browser submitted" for line in lines[start+1:]):
            code=int(terminal.group(1));return "completed",128-code if code<0 else code
    return "invalid",None

def resume_selection(logs, interrupted=frozenset()):
    """🛂 Select expired unsubmitted platforms, retaining exact completed exits."""
    pending=set();completed={}
    for worker,text in logs.items():
        if worker in interrupted:
            pending.add(worker)
            continue
        state,code=resume_state(text)
        if state=="pending":pending.add(worker)
        elif state=="completed":completed[worker]=code
        else:raise ValueError("Ambiguous browser submission or terminal for "+worker)
    if not pending:raise ValueError("No unsubmitted expired platform to resume")
    return pending,completed

def waiting_line(worker):
    """🕰️ Return the stable wait marker emitted before any browser submission."""
    return f"Waiting for {worker} native readiness and successful existing preflight; no browser submitted"

def claim_interrupted_wait(paths, histories, owners):
    """🪪️ Resume exact unsubmitted logs after both former owners retire."""
    if len(owners) != 2 or len(set(owners)) != 2 or any(process_state(pid) != "absent" for pid in owners):
        raise ValueError("Both former platform watcher processes must be absent")
    retired = set()
    for worker, history in histories.items():
        lines = history.splitlines()
        if (
            lines[-1:] == [waiting_line(worker)]
            and not any(line.startswith(("Submitting signed browser test: ", "Fleet browser operation exited ", "Existing preflight failed;")) for line in lines)
        ):
            retired.add(worker)
    if not retired:
        raise ValueError("No retired platform watcher waiting without a submission")
    selection = resume_selection(histories, retired)
    name = "cad-browser-interrupted-" + "-".join(map(str, sorted(owners))) + ".owner"
    with (GENERATED / name).open("x", encoding="utf-8") as claim:
        json.dump({"pid":os.getpid(),"retired":owners,"logs":{worker:hashlib.sha256(text.encode()).hexdigest() for worker,text in histories.items()}},claim)
        claim.flush()
        os.fsync(claim.fileno())
    if any(process_state(pid) != "absent" for pid in owners) or any(path.read_text(encoding="utf-8") != histories[worker] for worker,path in paths.items()):
        raise ValueError("Interrupted owner or browser logs changed after the claim")
    return selection

def claim_expired_wait(paths, histories, resume=resume_selection):
    """🔒️ Claim one unchanged set of expired browser histories before appending."""
    selection = resume(histories)
    if any(path.read_text(encoding="utf-8") != histories[worker] for worker, path in paths.items()):
        raise ValueError("Browser history changed before expiry renewal")
    digest = hashlib.sha256(json.dumps(histories, sort_keys=True).encode()).hexdigest()
    name = GENERATED / f"cad-browser-expiry-{digest[:32]}.owner"
    with name.open("x", encoding="utf-8") as claim:
        json.dump({"pid": os.getpid(), "historiesSha256": digest}, claim)
        claim.flush()
        os.fsync(claim.fileno())
    if any(path.read_text(encoding="utf-8") != histories[worker] for worker, path in paths.items()):
        name.unlink()
        raise ValueError("Browser history changed after expiry renewal")
    return selection


def fleet_seconds(suite,policy,fleet):
    """⏱️ Includes both phases, capacity wait and cleanup under the fleet cap."""
    seconds=(suite["preparationMs"]+suite["budgetMs"]+policy["capacityWaitMs"]+policy["elapsedSlackMs"]+999)//1000
    if seconds>fleet["maximumSeconds"]:raise ValueError("Combined CAD phase, capacity and cleanup bounds exceed the remote operation policy")
    return seconds

def main(resume=resume_selection):
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--origins",type=Path,required=True)
    parser.add_argument("--wait",type=int,default=21600)
    parser.add_argument("--resume-unsubmitted",action="store_true")
    parser.add_argument("--retired-owner",type=int,action="append",default=[])
    args=parser.parse_args()
    if args.retired_owner and not args.resume_unsubmitted:
        parser.error("--retired-owner requires --resume-unsubmitted")
    if not args.origins.is_dir() or args.wait<=0 or not Path(TEST).is_file():parser.error("Valid origins, positive wait, and CAD suite source required")
    suite=json.loads(Path("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🗂️suites/🔣️.json").read_text(encoding="utf-8"))["suites"][0]
    policy=json.loads(Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🔣️.json").read_text(encoding="utf-8"))
    fleet=json.loads(Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧬️schema/🔣️.json").read_text(encoding="utf-8"))["policy"]["budget"]
    try:seconds=fleet_seconds(suite,policy,fleet)
    except ValueError as error:parser.error(str(error))
    pending=set(WORKERS);outcomes={}
    paths={worker:GENERATED/f"cad-platform-{platform}-fleet-browser.log" for worker,(platform,_) in WORKERS.items()}
    if args.resume_unsubmitted:
        try:
            histories={worker:path.read_text(encoding="utf-8") for worker,path in paths.items()}
            pending,outcomes=claim_interrupted_wait(paths,histories,args.retired_owner) if args.retired_owner else claim_expired_wait(paths,histories,resume)
        except (OSError,ValueError) as error:
            parser.error(str(error))
    logs={};processes={};deadline=time.monotonic()+args.wait
    try:
        for worker,(platform,_) in WORKERS.items():
            if worker not in pending:continue
            logs[worker]=paths[worker].open("a" if args.resume_unsubmitted else "x",encoding="utf-8",buffering=1)
            print(waiting_line(worker),file=logs[worker])
        while len(outcomes)<len(WORKERS):
            for worker,(platform,native) in WORKERS.items():
                if worker in outcomes:continue
                log=logs[worker]
                if worker in processes:
                    status=processes[worker].poll()
                    if status is not None:outcomes[worker]=128-status if status<0 else status;print(f"Fleet browser operation exited {status}; inspect signed result and test counts for browser verdict",file=log)
                    continue
                try:row=json.loads((args.origins/worker/"ready.json").read_text(encoding="utf-8"));preflight=(GENERATED/f"cad-platform-{platform}-fleet-preflight.log").read_text(encoding="utf-8")
                except (OSError,json.JSONDecodeError):row=None;preflight=""
                state=gate(row,native,preflight)
                if state=="failed":outcomes[worker]=1;print("Existing preflight failed; no browser submitted",file=log)
                elif state=="run":
                    command=["repo","fleet","run","--on",worker,f"--platform={platform}","--capability=test","--memory=3072",f"--seconds={seconds}","test-file","--json",TEST]
                    print("Submitting signed browser test: "+json.dumps(command,ensure_ascii=False),file=log)
                    processes[worker]=subprocess.Popen(command,env={**os.environ,"SEMIO_LANGUAGE":"en","SEMIO_FLEET_RUN_WIRE":"1"},stdout=log,stderr=subprocess.STDOUT)
                elif time.monotonic()>=deadline:outcomes[worker]=3;print("Readiness/preflight wait ended; no browser submitted",file=log)
            if len(outcomes)<len(WORKERS):time.sleep(10)
        return max(outcomes.values())
    finally:
        for process in processes.values():
            if process.poll() is None:
                process.terminate()
                try:process.wait(timeout=20)
                except subprocess.TimeoutExpired:process.kill();process.wait()
        for log in logs.values():log.close()

def terminate(_signum,_frame):
    """🛑 Retire only child fleet commands owned by this watcher."""
    raise KeyboardInterrupt

if __name__=="__main__":
    signal.signal(signal.SIGTERM,terminate)
    try:raise SystemExit(main())
    except KeyboardInterrupt:raise SystemExit(130)
