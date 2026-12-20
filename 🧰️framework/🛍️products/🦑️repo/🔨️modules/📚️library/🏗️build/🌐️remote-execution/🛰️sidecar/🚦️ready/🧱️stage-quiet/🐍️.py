"""🧱️ Independent model of the stage-scoped quiet time: replays the looks of one stage (digest, recorded success, time) and decides the wait of each look, over the vectors and the schema given as arguments.
@see ../🌬️source-in-flux/🧬️schema/🔣️.json
@see ./🧪️vectors.json
"""
import json,sys
POLICY=json.load(open(sys.argv[1],encoding="utf-8"))["definitions"]["Policy"]["const"]
VECTORS=json.load(open(sys.argv[2],encoding="utf-8"))

def replay(looks):
    seen=None
    waits=[]
    for look in looks:
        now=look["now"]
        done=look.get("done")
        current=done==look["digest"]
        if current or seen is None:
            changed=None
        elif seen["digest"]==look["digest"]:
            changed=seen["changed"]
        else:
            changed=now
        stale=None if current or (done is None and changed is None) else now
        if stale is not None and seen is not None and seen["digest"]!=done and seen["stale"] is not None:
            stale=seen["stale"]
        seen={"digest":look["digest"],"changed":changed,"stale":stale}
        if changed is None or stale is None:
            waits.append(0)
            continue
        quiet=now-changed
        held=now-stale
        if quiet>=POLICY["settleMilliseconds"] or held>=POLICY["settleMaximumMilliseconds"]:
            waits.append(0)
        else:
            waits.append(max(1,min(POLICY["settleMilliseconds"]-quiet,POLICY["settleMaximumMilliseconds"]-held,POLICY["settlePollMilliseconds"])))
    return waits

print(json.dumps({"replay":[replay(row["looks"]) for row in VECTORS["replay"]]}))
