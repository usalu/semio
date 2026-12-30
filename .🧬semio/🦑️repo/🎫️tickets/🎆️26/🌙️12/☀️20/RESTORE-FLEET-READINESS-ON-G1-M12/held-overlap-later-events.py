"""🔭 Observe later raw journal events for the preserved overlap scope."""
from collections import Counter
import json
from pathlib import Path
import runpy
import signal
import sys

TICKET=Path(__file__).parent
OBS=TICKET/"🗑️generated"
DEST=OBS/"queue-custody-0937"
ROOT=Path("/Volumes/semio-store/v1/origins")
TAIL=runpy.run_path(str(TICKET/"journal-tail-audit.py"))
LOCAL=runpy.run_path(str(TICKET/"live-cut-gap.py"))


def shape(event):
    """🧩 Project an event's byte semantics without interpreting its verdict."""
    operation=event["operation"]
    if operation=="put":
        return {"operation":"put","sha256":event["sha256"],"bytes":event["bytes"],"executable":event["executable"]}
    if operation=="link": return {"operation":"link","target":event["target"]}
    return {"operation":"delete"}


def main():
    """📋 Preserve all observed matches while deferring every apply decision."""
    ledger=json.loads((DEST/"historical-conflict-ledger.json").read_bytes())
    frozen=json.loads((OBS/"held-catchup-base-0933.json").read_bytes())
    if ledger["evidence"]["authoritativeCut"] or frozen["purpose"]!="observed-held-cursor-base" or len(ledger["states"])!=906 or len(frozen["starts"])!=23:
        raise ValueError("unexpected held diagnostic scope")
    starts=frozen["starts"]
    prior,_,switch=LOCAL["local"]()
    if prior["cursors"]!=starts or switch!={"version":1,"enabled":False,"intent":"deliberate"}:
        raise ValueError("held cursor basis has changed")
    result=TAIL["scan"](ROOT,starts,set(ledger["states"]),set(starts),match_limit=4096)
    latest,digest,last_switch=LOCAL["local"]()
    if latest["cursors"]!=starts or switch!=last_switch:
        raise ValueError("held local cursor basis changed during observation")
    changed=set(result["changed_origins"])
    retained={}
    for path,events in result["matches"].items():
        stable=[record for record in events if record["origin"] not in changed]
        if stable:retained[path]=stable
    counts=Counter()
    for path,events in retained.items():
        context=ledger["states"][path]
        for record in events:
            event=shape(record["event"])
            if event!=context["heldQueue"]: counts["differentFromQueueEvents"]+=1
            if event!=context["observedSnapshot"]:counts["differentFromHistoricalSnapshotEvents"]+=1
        counts["matchedPaths"]+=1
        if any(shape(record["event"])!=context["heldQueue"] for record in events):
            counts["pathsWithDifferentQueueEvent"]+=1
    summary={"authoritativeCut":False,"scopedPaths":len(ledger["states"]),"segments":result["segments"],"bytes":result["bytes"],"rawEvents":result["events"],"scopedEvents":sum(map(len,retained.values())),"wholeObservationStable":result["stable_double_read"],"movingOrigins":sorted(changed),"localTelemetrySha256":digest,"originsWithoutHeads":result["origins_without_heads"],"counts":dict(counts)}
    result["matches"]=retained
    with (DEST/"overlap-later-raw-events.json").open("x") as f:
        json.dump({"summary":summary,"observation":result},f,separators=(",",":"),ensure_ascii=False)
    print(json.dumps(summary))


if __name__=="__main__":
    signal.signal(signal.SIGALRM,TAIL["expire"])
    signal.alarm(38)
    try: main()
    finally: signal.alarm(0)
