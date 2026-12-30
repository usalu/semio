"""🔎 Compare private working variants with held and later observed peer operations."""
from collections import Counter
import hashlib
import json
from pathlib import Path
import runpy
import signal

TICKET=Path(__file__).parent
OBS=TICKET/"🗑️generated"
DEST=OBS/"queue-custody-0937"
VAULT=Path.home()/".local/share/semio/replica-recovery"
ROOT=Path("/Volumes/semio-store/v1/origins")
TAIL=runpy.run_path(str(TICKET/"journal-tail-audit.py"))
LOCAL=runpy.run_path(str(TICKET/"live-cut-gap.py"))
SHAPE=runpy.run_path(str(TICKET/"held-overlap-later-events.py"))["shape"]
RECEIPTS=(
    "83779aa86e9c2e8c6ebfd89dae952c68e5f5da72ef272cdc36b84f8074715588",
    "7aabffe7052f70b81c59b9aff12e185b555a4536a6b24536902fbef80c20afcc",
    "0341b645436c9a3f57aa390c9b76a64562324bf960caa91755a58ab34f62c973",
    "9213da4de796ccb205f8639fd757ed5f5938bc5ac66f18c4574fb326f0674eff",
)


def pinned(path,digest):
    """🧷 Reopen an existing receipt and require its pinned digest."""
    raw=path.read_bytes()
    if hashlib.sha256(raw).hexdigest()!=digest:
        raise ValueError(f"{path.name} differs from its capture receipt")
    return raw


def operation(row):
    """🧩 Project an exact held put, delete or absent register for byte comparison."""
    if row is None:
        return None
    if row[0]=="put":
        _,digest,size,executable=row
        return {"operation":"put","sha256":digest,"bytes":size,"executable":executable}
    if row==["delete"]:
        return {"operation":"delete"}
    if row[0]=="link" and len(row)==2:
        return {"operation":"link","target":row[1]}
    raise ValueError("unexpected held operation")


def classify(working,queued,register):
    """🔬 Distinguish exact working agreement from two separately observed states."""
    return {(True,True):"matches-both",(True,False):"matches-queue",(False,True):"matches-register",
            (False,False):"working-distinct"}[working==queued,working==register]


def scope():
    """📦 Bind the 1,047 separately verified working captures to their own held row."""
    queue_raw=pinned(DEST/"rows.jsonl","72f677fcc0869dd4b8f3dd9cab6494194ecb947120039029fe788293bf672846")
    queue={row["path"]:row for row in map(json.loads,queue_raw.splitlines())}
    new_raw=pinned(DEST/"queue-working-delta-1034.json","bc1aed984dec81b06c3a678beeb04d026a8485b111c5f87ba049dbe1e56d01ca")
    new_puts={row["path"] for row in json.loads(new_raw) if not row["alreadyDeferred"] and row["operation"]=="put"}
    current={}
    for index,digest in enumerate(RECEIPTS):
        location=VAULT/f"g1-m12-20261227-put-working-1038-{index}"/"working.jsonl"
        for row in map(json.loads,pinned(location,digest).splitlines()):
            if row["phase"]!="result":
                continue
            path=row["path"]
            if row["status"]!="preserved" or path not in new_puts or path in current or queue[path]["operation"][0]!="put":
                raise ValueError("unexpected preserved working variant")
            held=queue[path]
            current[path]={"working":row["working"],"heldQueue":operation(held["operation"]),"heldRegister":operation(held.get("localOperation"))}
    if len(current)!=1047 or sum(row["working"]["bytes"] for row in current.values())!=22494465:
        raise ValueError("working capture scope")
    return current


def main():
    """📖 Preserve a bounded observation and defer all causal decisions."""
    contexts=scope()
    starts=json.loads(pinned(OBS/"held-catchup-base-0933.json","e5935055a24b8bac887018547429f33874c8b5fb365aeeaa102357a3142604d1"))["starts"]
    prior,_,switch=LOCAL["local"]()
    if prior["cursors"]!=starts or switch!={"version":1,"enabled":False,"intent":"deliberate"}:
        raise ValueError("held cursor basis has changed")
    result=TAIL["scan"](ROOT,starts,set(contexts),set(starts),match_limit=4096)
    latest,digest,last_switch=LOCAL["local"]()
    if latest["cursors"]!=starts or switch!=last_switch:
        raise ValueError("held local cursor basis changed during observation")
    moving=set(result["changed_origins"])
    retained={}
    totals=Counter()
    for path,context in contexts.items():
        working,queued,register=(context[key] for key in ("working","heldQueue","heldRegister"))
        totals[classify(working,queued,register)]+=1
        if register is None:
            totals["no-held-register"]+=1
        events=[record for record in result["matches"].get(path,[]) if record["origin"] not in moving and record["origin"]!="g1-m12"]
        if not events:
            continue
        retained[path]=events
        totals["paths-with-peer-events"]+=1
        if any(SHAPE(record["event"])!=working for record in events):
            totals["paths-with-event-different-from-working"]+=1
        if any(SHAPE(record["event"])==working for record in events):
            totals["paths-with-event-matching-working"]+=1
        if any(SHAPE(record["event"])!=queued for record in events):
            totals["paths-with-event-different-from-queue"]+=1
    summary={"authoritativeCut":False,"scopedPaths":len(contexts),"segments":result["segments"],"bytes":result["bytes"],
             "rawEvents":result["events"],"scopedEvents":sum(map(len,retained.values())),"stableDoubleRead":result["stable_double_read"],
             "movingOrigins":sorted(moving),"originsWithoutHeads":result["origins_without_heads"],"localTelemetrySha256":digest,"counts":totals}
    with (DEST/"new-put-later-events-1053.json").open("x") as stream:
        json.dump({"summary":summary,"contexts":contexts,"events":retained},stream,separators=(",",":"),ensure_ascii=False)
    print(json.dumps(summary))


if __name__=="__main__":
    signal.signal(signal.SIGALRM,TAIL["expire"])
    signal.alarm(48)
    try:
        main()
    finally:
        signal.alarm(0)
