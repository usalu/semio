import json,sys
# Independent oracle of the sidecar rules: the restart back-off, which children a machine wants, the stale verdict, the claim verdict and the boot-grace gate. Standard library only.
cases=json.load(sys.stdin)
out=[]
for case in cases:
    if case["kind"]=="backoff":
        r=case["restart"];n=case["failures"]
        d=r["initialMilliseconds"]
        for _ in range(max(0,n-1)):
            d=min(d*2,r["maximumMilliseconds"])
        out.append(min(d,r["maximumMilliseconds"]))
    elif case["kind"]=="stale":
        stale=case["staleMs"];now=case["nowMs"]
        if now-case["startedMs"]<stale: out.append(None);continue
        found=None
        rec=case["recordSilentMs"];beat=case["beat"];hb=case["heartbeat"]
        own=None if beat is None or beat["atMs"]<case["startedMs"] else (beat["file"],beat["loopAgeMs"]+max(0,now-beat["atMs"]))
        if own is not None and own[1]<stale: out.append(None);continue
        if rec is not None and rec>=stale: found=("record",rec)
        elif own is not None: found=own
        elif hb is not None and hb["ageMs"]>=stale: found=(hb["file"],hb["ageMs"])
        out.append(None if found is None else "heartbeat-stale %s %d s old, bound %d s"%(found[0],(found[1]+500)//1000,(stale+500)//1000))
    elif case["kind"]=="expired":
        rec=case["record"]
        if case["nowMs"]-case["startedMs"]<case["expireMs"] or rec is None or rec["ageMs"]<case["expireMs"]: out.append(None)
        else: out.append("record-expired %s %d s old, bound %d s"%(rec["file"],(rec["ageMs"]+500)//1000,(case["expireMs"]+500)//1000))
    elif case["kind"]=="claim":
        s=case["silentMs"]
        out.append("free" if case["aliveMs"]<s<case["staleMs"] else "adopted" if s<=case["aliveMs"] and case["entryMatches"] else "retire-stale" if s>=case["staleMs"] else "retire")
    elif case["kind"]=="stalled":
        ran=case["nowMs"]-case["startedMs"];b=case["beatMs"]
        out.append(None if ran<case["deadlineMs"] or (b is not None and b>=case["startedMs"]) else "start-stalled no beat %d s after start, bound %d s"%((ran+500)//1000,(case["deadlineMs"]+500)//1000))
    elif case["kind"]=="tail":
        import re
        ls=[re.sub(r"[\x00-\x1f\x7f]","",l).strip() for l in case["text"].split("\n")]
        out.append([l[:case["characters"]] for l in ls if l!=""][-case["lines"]:])
    elif case["kind"]=="starts":
        out.append(case["retirement"]=="none" or case["mode"]=="run" or (case["mode"]=="execute-only" and case["retirement"]=="record"))
    elif case["kind"]=="gate":
        out.append(case["attesterReady"] or case["nowMs"]-case["startedMs"]>=case["graceMs"])
    else:
        s=case["settings"];names=None
        o=case.get("override")
        if o not in (None,""):
            names=set(x.strip() for x in o.split(","))
        want=[]
        if s["enabled"] and o!="off":
            for c in s["children"]:
                role="server" if case["server"] else "member"
                if c["enabled"] and role in c["roles"] and (c["requires"]=="none" or case["peers"]>0) and (names is None or c["name"] in names):
                    want.append(c["name"])
        out.append(want)
json.dump(out,sys.stdout)
