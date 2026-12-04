"""⏳ Admit one source-bound CAD producer and its verified private continuation."""
import argparse
import importlib.util
import json
import os
from pathlib import Path
import re
import signal
import shutil
import subprocess
import sys
import time

sys.dont_write_bytecode=True
HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[6]
OUT=HERE/"🗑️generated"
spec=importlib.util.spec_from_file_location("follower",HERE/"watch-cad-fresh-after-warden-137.py")
follower=importlib.util.module_from_spec(spec);spec.loader.exec_module(follower)
continuation=follower.continuation
WAIT=28800
BUILD=28800
PRIVATE=30000

def census():
    result=subprocess.run(["repo","tools","exec","--light","bun","--",str(HERE/"cad-component-census.ts")],cwd=ROOT,capture_output=True,text=True,check=True,timeout=40)
    rows=json.loads(result.stdout)
    if not isinstance(rows,list) or not rows or len({row["pid"] for row in rows})!=len(rows):raise ValueError("Invalid process census")
    return {row["pid"]:row for row in rows}

def busy(command):
    """🛑 Detect actual competing producer commands rather than watcher names."""
    return ("run-cad-fresh-component.py" in command or "run-cad-obj-component.py" in command or
            "semio-hub-cad-component" in command and "cargo" in command or
            "semio_hub_cad_component" in command and "rustc" in command)

def admission(priority, rows, state, now, available, minimum_available):
    """🛂 Require terminal captured births, enough disk, a clear live warden and no producer."""
    if available<minimum_available:return False
    if any(pid in rows and rows[pid]["started"]==birth for pid,birth in priority.values()):return False
    if any(busy(row["command"]) for row in rows.values()):return False
    pid=state.get("pid");at=state.get("atMs")
    return (type(pid) is int and pid in rows and type(at) in (int,float) and
            state.get("mode")=="enforce" and state.get("hold") is False and 0<=now-at<15000)

def disk_available(path):
    """💽️ Observe the existing ancestor Repo preflight will use for the cache root."""
    while not path.exists() and path.parent!=path:
        path=path.parent
    return shutil.disk_usage(path).free


def sources():
    return {str(p):continuation.owner.digest(ROOT/p) for p in continuation.owner.tracked_paths()}

def owned(command,log,timeout):
    return continuation.run_owned(command,log,timeout)

def preflight_sources(log, timeout):
    """🔏️ Capture the dispatch source cut and confirm the authoritative preflight held it."""
    expected=sources()
    if owned(["repo","preflight"],log,timeout)!=0:
        raise RuntimeError("Repo preflight refused")
    if sources()!=expected:
        raise ValueError("Tracked sources changed during Repo preflight")
    return expected


def dispatch_sources(log, ready, deadline):
    """🔄️ Retain a verified source cut through a transient host admission hold."""
    expected = None
    while time.monotonic() < deadline:
        if ready():
            if expected is None or sources() != expected:
                print("Running authoritative Repo preflight", file=log, flush=True)
                remaining = deadline - time.monotonic()
                if remaining <= 0:
                    return None
                expected = preflight_sources(log, remaining)
            if ready() and sources() == expected:
                return expected
            print("Admission or source changed before launch; waiting to recheck", file=log, flush=True)
        time.sleep(10)
    return None


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--label",required=True)
    parser.add_argument("--priority",action="append",required=True,metavar="NAME=PID")
    args=parser.parse_args()
    if not re.fullmatch(r"[a-z0-9]+(?:-[a-z0-9]+)*",args.label) or len(args.label)>32:parser.error("bounded unique lowercase label required")
    named={}
    for item in args.priority:
        match=re.fullmatch(r"([a-z][a-z0-9-]*)=([1-9][0-9]*)",item)
        if not match or match[1] in named or int(match[2])>2147483647:parser.error("distinct NAME=PID owners required")
        named[match[1]]=int(match[2])
    if len(set(named.values()))!=len(named):parser.error("distinct owner PIDs required")
    OUT.mkdir(exist_ok=True)
    logpath=OUT/f"cad-fresh-{args.label}-recovery.log"
    claim=OUT/"cad-component-recovery.claim"
    with logpath.open("x",encoding="utf8",buffering=1) as log:
        def say(message):print(message,file=log,flush=True)
        rows=census()
        if any(pid not in rows for pid in named.values()):raise ValueError("Every named priority owner must be positively live at arming")
        priority={name:(pid,rows[pid]["started"]) for name,pid in named.items()}
        query=["repo","tools","exec","--light","bun","--","-e","const w=require(\"./🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts\"),m=require(\"./🧰️framework/🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts\"),p=require(\"./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️preflight/🔣️policy.json\");process.stdout.write(JSON.stringify({warden:w.hostWardenDirectoryV1(),cache:m.machinePathV1(process.cwd(),\".cache\"),minimumAvailableBytes:p.platforms[process.platform].minimumAvailableBytes}))"]
        facts=json.loads(subprocess.run(query,cwd=ROOT,check=True,capture_output=True,text=True,timeout=30).stdout)
        warden,cache=Path(facts["warden"]),Path(facts["cache"])
        minimum_available=facts["minimumAvailableBytes"]
        if not warden.is_absolute() or not cache.is_absolute() or type(minimum_available) is not int or minimum_available<=0:
            raise ValueError("Absolute warden and cache directories and a positive disk floor are required")
        say("Armed "+json.dumps({"priority":priority},ensure_ascii=False))
        deadline=time.monotonic()+WAIT
        waiting_for_disk=False
        while time.monotonic()<deadline:
            try:
                available=disk_available(cache)
                if available<minimum_available:
                    if not waiting_for_disk:
                        say(f"Waiting for Repo preflight disk headroom: {available} available, {minimum_available} required")
                        waiting_for_disk=True
                else:
                    waiting_for_disk=False
                    rows=census();state=json.loads((warden/"state.json").read_text())
                    if admission(priority,rows,state,time.time()*1000,available,minimum_available):break
            except (OSError,ValueError,TypeError,KeyError,subprocess.SubprocessError):pass
            time.sleep(10)
        else:say("SKIPPED: priority, disk, producer or warden did not clear");return 124
        with claim.open("x",encoding="utf8") as entry:
            json.dump({"pid":os.getpid(),"label":args.label},entry);entry.flush();os.fsync(entry.fileno())
        release=True
        try:
            def ready():
                try:
                    state=json.loads((warden/"state.json").read_text())
                    return admission(priority,census(),state,time.time()*1000,disk_available(cache),minimum_available)
                except (OSError,ValueError,TypeError,KeyError,subprocess.SubprocessError):
                    return False
            expected=dispatch_sources(log,ready,deadline)
            if expected is None:
                say("SKIPPED: dispatch admission did not recover")
                return 124
            say("Verified source cut "+json.dumps(expected,ensure_ascii=False))
            for suffix in (".log","-driver.log","-source-witness.json","-receipt.json","-private-stage.log","-continuation.jsonl"):
                path=OUT/f"cad-fresh-{args.label}{suffix}"
                if path.exists() or path.is_symlink():raise ValueError("Attempt output already exists: "+str(path))
            driver=OUT/f"cad-fresh-{args.label}-driver.log"
            cmd=["repo","tools","exec","--light","python","--",str(HERE/"run-cad-fresh-component.py"),"--label",args.label]
            release=False
            say("Starting fresh producer")
            with driver.open("x",encoding="utf8") as output:code=owned(cmd,output,BUILD)
            say(f"Producer exit {code}")
            if code:release=True;return code
            lines=driver.read_text(encoding="utf8").splitlines()
            matches=[re.fullmatch(r"CAD fresh owner PID ([1-9][0-9]*); label "+re.escape(args.label),line) for line in lines if line.startswith("CAD fresh owner PID ")]
            if len(matches)!=1 or matches[0] is None:raise ValueError("Unique producer owner identity required")
            receipt,snapshot,digest=follower.producer_inputs(args.label,int(matches[0][1]))
            if json.loads(receipt.read_text()).get("trackedSources")!=expected:raise ValueError("Producer source changed")
            continuation.require_retired()
            stage=OUT/f"cad-fresh-{args.label}-private-stage.log"
            cmd=["repo","tools","exec","--light","python","--",str(HERE/"run-cad-fresh-private-continuation.py"),"--receipt",str(receipt),"--snapshot",snapshot,"--digest",digest,"--stage-log",str(stage),"--label",args.label]
            say("Verified producer; starting private continuation")
            code=owned(cmd,log,PRIVATE);say(f"Private continuation exit {code}");release=True;return code
        finally:
            if release:claim.unlink()

if __name__=="__main__":
    if os.name!="nt":signal.signal(signal.SIGTERM,lambda *_: (_ for _ in ()).throw(KeyboardInterrupt()))
    raise SystemExit(main())
