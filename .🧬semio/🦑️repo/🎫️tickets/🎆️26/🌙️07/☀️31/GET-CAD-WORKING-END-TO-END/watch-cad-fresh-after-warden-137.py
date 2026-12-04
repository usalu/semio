"""⏳️ Follow one already-owned warm component build into its private browser continuation."""
import argparse
import importlib.util
import json
import os
from pathlib import Path
import re
import sys
import time

TICKET=Path(__file__).resolve().parent
GENERATED=TICKET/"🗑️generated"
WAIT_SECONDS=28800
RUN_SECONDS=30000
sys.dont_write_bytecode=True
spec=importlib.util.spec_from_file_location("fresh_private",TICKET/"run-cad-fresh-private-continuation.py")
continuation=importlib.util.module_from_spec(spec);spec.loader.exec_module(continuation)

def producer_inputs(label,owner_pid):
    receipt=GENERATED/f"cad-fresh-{label}-receipt.json";continuation.regular(receipt);row=json.loads(receipt.read_text());witness=GENERATED/f"cad-fresh-{label}-source-witness.json";continuation.regular(witness);source=json.loads(witness.read_text());snapshot=source.get("fullSnapshot","");digest=row.get("sha256","")
    driver=GENERATED/f"cad-fresh-{label}-driver.log";continuation.regular(driver)
    lines=driver.read_text(encoding="utf-8",errors="replace").splitlines();expected=f"CAD component produced {digest} {receipt}"
    owners=[line for line in lines if line.startswith(("Warm CAD owner PID ","CAD fresh owner PID "))]
    allowed={f"CAD fresh owner PID {owner_pid}; label {label}",f"Warm CAD owner PID {owner_pid}; verified predecessor exit 137 and no live predecessor owner",f"Warm CAD owner PID {owner_pid}; verified resource predecessor after-warden-137"}
    if len(owners)!=1 or owners[0] not in allowed:raise ValueError("Producer owner does not match the selected attempt")
    if [line for line in lines if line.startswith("CAD component produced ")] != [expected] or lines.index(owners[0])>=lines.index(expected):raise ValueError("Producer did not record its unique matching successful receipt after its owner")
    continuation.verified_receipt(receipt,snapshot,digest)
    return receipt,snapshot,digest

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--label",required=True)
    parser.add_argument("--owner-pid",type=int,required=True)
    parser.add_argument("--wrapper-pid",type=int,required=True)
    args=parser.parse_args()
    label=args.label
    if not re.fullmatch(r"[a-z0-9]+(?:-[a-z0-9]+)*",label) or len(label)>32:parser.error("a bounded lowercase attempt label is required")
    if min(args.owner_pid,args.wrapper_pid)<=0 or args.owner_pid==args.wrapper_pid:parser.error("distinct positive owner and wrapper PIDs are required")
    owners={"warm-owner":args.owner_pid,"warm-wrapper":args.wrapper_pid}
    path=GENERATED/f"cad-fresh-{label}-follower.log"
    with path.open("x",encoding="utf-8",buffering=1) as log:
        def say(line):print(line,file=log,flush=True)
        say("Follower PID %d; awaiting exact warm producer %s"%(os.getpid(),json.dumps(owners)))
        pending=dict(owners);deadline=time.monotonic()+WAIT_SECONDS
        while pending and time.monotonic()<deadline:
            for name,pid in list(pending.items()):
                if not continuation.alive(pid):say("Producer %s PID %d ended"%(name,pid));del pending[name]
            if pending:time.sleep(10)
        if pending:say("SKIPPED: warm producer has not retired: "+str(pending));return 124
        try:
            continuation.require_retired();receipt,snapshot,digest=producer_inputs(label,args.owner_pid)
        except (OSError,ValueError,TypeError,KeyError,RuntimeError) as error:
            say("SKIPPED: no authentic successful fresh producer: "+str(error));return 2
        stage=GENERATED/f"cad-fresh-{label}-private-stage.log";cmd=["repo","tools","exec","--light","python","--",str(TICKET/"run-cad-fresh-private-continuation.py"),"--receipt",str(receipt),"--snapshot",snapshot,"--digest",digest,"--stage-log",str(stage),"--label",label]
        say("Verified terminal, frozen witness and component "+digest+"; starting exactly one private continuation")
        code=continuation.run_owned(cmd,log,RUN_SECONDS);say("Private continuation exit "+str(code));return code

if __name__=="__main__":raise SystemExit(main())
