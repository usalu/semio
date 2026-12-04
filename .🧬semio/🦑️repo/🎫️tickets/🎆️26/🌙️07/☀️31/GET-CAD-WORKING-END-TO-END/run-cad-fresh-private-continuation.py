"""🧊️ Run four existing private CAD journeys against one fresh component receipt."""
import sys
sys.dont_write_bytecode = True
from watch_priority_owners import alive
import argparse
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import re
import signal
import subprocess
import time

TICKET=Path(__file__).resolve().parent
GENERATED=TICKET/"🗑️generated"
ROOT=TICKET.parents[6]
sys.dont_write_bytecode=True
spec=importlib.util.spec_from_file_location("cad_component_owner",TICKET/"run-cad-obj-component.py")
owner=importlib.util.module_from_spec(spec);spec.loader.exec_module(owner)
PRIOR_OWNERS={"obj":56791,"archive-chain":99334,"archive-waiter":99392,"private-acceptance":88181}
LIMIT_SECONDS=7200
CONTINUATION_SECONDS=29400
TRACKED_SOURCES={
    "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📐️geometry/🦀️.rs",
    "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📬️paged-one-item/🧬️mutation-apply/🦀️.rs",
}

def sha(path):
    with path.open("rb") as source:return hashlib.file_digest(source,"sha256").hexdigest()

def require_retired(owners=PRIOR_OWNERS):
    active={name:pid for name,pid in owners.items() if alive(pid)}
    if active:raise RuntimeError("Prior private browser owners still live: "+str(active))

def regular(path):
    if path.is_symlink() or not path.is_file():raise ValueError("A regular, non-symlink file is required: "+str(path))

def verified_receipt(path,snapshot,digest):
    if not path.is_absolute() or path.parent.resolve()!=GENERATED or not re.fullmatch(r"cad-fresh-([a-z0-9-]+)-receipt\.json",path.name):raise ValueError("Explicit unique fresh ticket receipt required")
    if not re.fullmatch(r"sha256:[a-f0-9]{64}",snapshot) or not re.fullmatch(r"[a-f0-9]{64}",digest):raise ValueError("Full source snapshot and component digest required")
    regular(path);receipt_bytes=path.read_bytes();row=json.loads(receipt_bytes);short=row.get("snapshot","");tracked=row.get("trackedSources");ref=row.get("sourceWitness")
    label=re.fullmatch(r"cad-fresh-([a-z0-9-]+)-receipt\.json",path.name).group(1)
    if not isinstance(ref,dict) or ref.get("file")!=f"cad-fresh-{label}-source-witness.json" or not re.fullmatch(r"[a-f0-9]{64}",ref.get("sha256","")):raise ValueError("Exact producer witness reference required")
    wp=GENERATED/ref["file"];regular(wp);witness_bytes=wp.read_bytes()
    if hashlib.sha256(witness_bytes).hexdigest()!=ref["sha256"]:raise ValueError("Source witness bytes changed")
    witness=json.loads(witness_bytes)
    if (not re.fullmatch(r"sha256:[a-f0-9]{12,64}",short) or not snapshot.startswith(short) or witness.get("snapshot")!=short or witness.get("fullSnapshot")!=snapshot or not isinstance(witness.get("sourceRoot"),str) or not Path(witness["sourceRoot"]).is_absolute() or not isinstance(witness.get("leaseOwner"),int) or isinstance(witness.get("leaseOwner"),bool) or witness["leaseOwner"]<=0 or not re.fullmatch(r"[a-f0-9]{64}",witness.get("snapshotReceiptSha256","")) or not isinstance(tracked,dict) or set(tracked)!=TRACKED_SOURCES or witness.get("trackedSources")!=tracked or any(not isinstance(value,str) or not re.fullmatch(r"[a-f0-9]{64}",value) for value in tracked.values())):raise ValueError("Source witness does not bind this snapshot and corrective sources")
    component=Path(row.get("component",""))
    if not component.is_absolute():raise ValueError("Absolute component path required")
    regular(component)
    if row.get("sha256")!=digest or row.get("size")!=component.stat().st_size or sha(component)!=digest or digest==owner.REJECTED:raise ValueError("Component bytes differ from receipt")
    build_log=GENERATED/f"cad-fresh-{label}.log";regular(build_log)
    with build_log.open(encoding="utf-8",errors="replace") as stream:
        exits=[int(m.group(1)) for line in stream if (m:=re.fullmatch(r"repo cargo exit (-?\d+)\s*",line))]
    if exits!=[0]:raise ValueError("Exact successful Cargo terminal required")
    with build_log.open(encoding="utf-8",errors="replace") as stream:
        build_snapshot,artifact,completed=owner.read_build(stream,Path(witness["sourceRoot"])/owner.COMPONENT_MANIFEST)
    if build_snapshot!=short or not completed or artifact is None or artifact.resolve()!=component.resolve():raise ValueError("Cargo terminal does not bind this component and snapshot")
    if path.read_bytes()!=receipt_bytes or wp.read_bytes()!=witness_bytes:raise ValueError("Receipt or source witness changed while reading")
    return row

def proof_hashes(receipt):
    label=re.fullmatch(r"cad-fresh-([a-z0-9-]+)-receipt\.json",receipt.name).group(1)
    return {"receipt":sha(receipt),"witness":sha(GENERATED/f"cad-fresh-{label}-source-witness.json"),"buildLog":sha(GENERATED/f"cad-fresh-{label}.log")}

def require_bound(receipt,snapshot,digest,proof,instance=None,instance_sha=None):
    row=verified_receipt(receipt,snapshot,digest)
    if proof_hashes(receipt)!=proof:raise ValueError("Fresh producer evidence changed")
    if instance is not None:
        verified_stage(instance,row,digest)
        if sha(instance)!=instance_sha:raise ValueError("Private stage receipt changed")
    return row


def verified_stage(path,row,digest):
    if not path.is_absolute() or path.name!="instance.json" or not path.parent.name.startswith("private-") or path.parent.parent.resolve()!=GENERATED:raise ValueError("Ticket-private stage required")
    regular(path);stage=json.loads(path.read_text());env=stage.get("environment",{});transpiled=Path(stage.get("transpiled",""))
    if not isinstance(env,dict) or set(env)!={"SEMIO_DEV_SERVE_INSTANCE_ROOT","S_DATA_DIR","SEMIO_VITE_CACHE_DIRECTORY"} or any(not isinstance(value,str) or not Path(value).is_absolute() for value in env.values()):raise ValueError("Absolute private stage environment required")
    owner=path.parent.name.removeprefix("private-");instance_root=Path(env["SEMIO_DEV_SERVE_INSTANCE_ROOT"])
    if not owner or tuple(instance_root.parts[-2:])!=(owner,"cad") or stage.get("version")!=1 or stage.get("digest")!=digest or stage.get("snapshot")!=row["snapshot"] or env["SEMIO_DEV_SERVE_INSTANCE_ROOT"]!=stage.get("instanceRoot") or not transpiled.resolve(strict=True).is_relative_to(path.parent.resolve()):raise ValueError("Stage does not bind the component and private roots")
    return stage

def run_owned(command,log,timeout=LIMIT_SECONDS):
    group={"creationflags":subprocess.CREATE_NEW_PROCESS_GROUP} if os.name=="nt" else {"start_new_session":True}
    child=subprocess.Popen(command,cwd=ROOT,stdout=log,stderr=subprocess.STDOUT,**group)
    def stop():
        if child.poll() is not None:return
        try:
            if os.name=="nt":child.send_signal(signal.CTRL_BREAK_EVENT)
            else:os.killpg(child.pid,signal.SIGTERM)
        except ProcessLookupError:return
        try:child.wait(timeout=30)
        except subprocess.TimeoutExpired:
            if os.name=="nt":subprocess.run(["taskkill","/PID",str(child.pid),"/T","/F"],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL,timeout=30,check=True)
            else:os.killpg(child.pid,signal.SIGKILL)
            child.wait()
    try:return child.wait(timeout=timeout)
    except subprocess.TimeoutExpired:
        stop()
        return 124
    except BaseException:
        stop()
        raise

def child_budget(deadline, now):
    """⏳ Bound each owner by the continuation’s remaining funded lifetime."""
    remaining=deadline-now
    if remaining<=0:raise TimeoutError("private CAD continuation budget exhausted")
    return min(LIMIT_SECONDS,remaining)


def main():
    if os.name!="nt":signal.signal(signal.SIGTERM,lambda *_: (_ for _ in ()).throw(KeyboardInterrupt()))
    deadline=time.monotonic()+CONTINUATION_SECONDS
    parser=argparse.ArgumentParser(description=__doc__)
    for arg in ("receipt","snapshot","digest","stage-log","label"):parser.add_argument("--"+arg,required=True)
    args=parser.parse_args();receipt=Path(args.receipt);stage_log=Path(args.stage_log)
    if not re.fullmatch(r"[a-z0-9-]+",args.label):parser.error("unique lowercase label required")
    if not stage_log.is_absolute() or stage_log.parent.resolve()!=GENERATED or stage_log.name!=f"cad-fresh-{args.label}-private-stage.log":parser.error("explicit labeled stage log in ticket generated output required")
    if receipt.name!=f"cad-fresh-{args.label}-receipt.json":parser.error("receipt and continuation label must agree")
    require_retired();proof=proof_hashes(receipt);row=verified_receipt(receipt,args.snapshot,args.digest)
    if proof_hashes(receipt)!=proof:raise ValueError("Fresh producer evidence changed during admission")
    for journey in ("obj-roundtrip","archive-cancellation","archive-edit-reload","acceptance"):
        if (GENERATED/f"{journey}-{args.digest[:12]}-{args.label}").exists():raise RuntimeError("A journey output already exists for this label")
    evidence=GENERATED/f"cad-fresh-{args.label}-continuation.jsonl"
    with evidence.open("x",encoding="utf-8",buffering=1) as journal:
        def record(value):print(json.dumps(value,ensure_ascii=False),file=journal,flush=True)
        record({"event":"verified-input","snapshot":args.snapshot,"digest":args.digest,"receipt":str(receipt),"producerEvidenceSha256":proof,"stageLog":str(stage_log)})
        cmd=["repo","capacity","run","--lang=en","--memory=2048","--cpu=1","--","repo","tools","exec","--light","bun","--",str(TICKET/"prepare-cad-private-instance.ts"),"--receipt",str(receipt)]
        with stage_log.open("x",encoding="utf-8") as stage_output:code=run_owned(cmd,stage_output,child_budget(deadline,time.monotonic()))
        if code!=0:record({"event":"stage-refused","exitCode":code});return code or 2
        paths=re.findall(r"^Prepared private CAD instance (.+)$",stage_log.read_text(encoding="utf-8"),re.MULTILINE)
        if len(paths)!=1:raise RuntimeError("Exactly one private stage receipt required")
        instance=Path(paths[0]);require_bound(receipt,args.snapshot,args.digest,proof);verified_stage(instance,row,args.digest);instance_sha=sha(instance)
        record({"event":"stage-ready","instance":str(instance),"instanceSha256":sha(instance),"stageLogSha256":sha(stage_log)})
        results=[]
        for journey in ("obj-roundtrip","archive-cancellation","archive-edit-reload","acceptance"):
            require_retired();require_bound(receipt,args.snapshot,args.digest,proof,instance,instance_sha)
            run=["repo","tools","exec","--light","python","--",str(TICKET/"run-cad-obj-roundtrip.py"),args.digest,"--private-receipt",str(instance),"--journey",journey,"--label",args.label]
            if journey!="acceptance":run=["repo","capacity","run","--lang=en","--memory=3072","--cpu=2","--",*run]
            output=GENERATED/f"cad-fresh-{args.label}-{journey}.log"
            record({"event":"journey-start","journey":journey,"log":str(output)})
            with output.open("x",encoding="utf-8") as child_log:status=run_owned(run,child_log,child_budget(deadline,time.monotonic()))
            if status == 0:
                try:require_bound(receipt,args.snapshot,args.digest,proof,instance,instance_sha)
                except (OSError, ValueError, TypeError, KeyError) as error:
                    record({"event":"post-journey-custody-refused","journey":journey,"reason":str(error)});status=2
            results.append(status);record({"event":"journey-end","journey":journey,"exitCode":status})
        return 0 if all(value==0 for value in results) else 2

if __name__=="__main__":raise SystemExit(main())
