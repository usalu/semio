import hashlib,json,sys

MAXIMUM_AGE=604800000

def decide(case):
    need=case.get("need",{})
    floor=need.get("notBeforeMs",0)
    rows=[dict(row, _index=i) for i,row in enumerate(case["rows"])]
    candidates=rows.copy()
    stale=case.get("installedStale",False)
    installed=case.get("adopted",case.get("installed"))
    signed=lambda row:case.get("set","minted")=="minted" and row.get("valid",True)
    installed_at=max((r["at"] for r in rows if r["binary"]==installed and r["triple"]==case["triple"] and signed(r)),default=0) if stale and installed else 0
    stages=[("none",lambda r:r["triple"]==case["triple"]),("notGreen",lambda r:r["help"] and r["tool"]),("badSignature",signed),("tooOld",lambda r:case["nowMs"]-r["at"]<=MAXIMUM_AGE),("notAfter",lambda r:r["at"]>=floor),("incompatible",lambda r:"contracts" not in need or all(r["contracts"].get(k)==v or r["contracts"].get(k) in need.get("accepts",{}).get(k,[]) for k,v in need["contracts"].items())),("noNewer",lambda r:not stale or (r["binary"]!=installed and r["at"]>installed_at))]
    for reason,keep in stages:
        rows=[r for r in rows if keep(r)]
        if not rows:
            if reason=="incompatible" and any(all(check(row) for name,check in stages if name!="badSignature") for row in candidates):
                reason="badSignature"
            return {"action":"build","order":[],"reason":reason}
    wanted=need.get("sourceClosure")
    rows.sort(key=lambda r:(0 if wanted is not None and r["source"]==wanted else 1,-r["at"],r["binary"]))
    order=[]
    for r in rows:
        release=format(r["_index"]+201,"02x")*32
        data=[["repo",r["binary"],1],["r",release,1]]
        identity=hashlib.sha256(json.dumps(data,separators=(",",":")).encode()).hexdigest()
        if identity not in order:
            order.append(identity)
    top=rows[0]
    release=top["release"] if top.get("dispatcher") else format(top["_index"]+201,"02x")*32
    adopted=case.get("adopted") is not None and case["adopted"]==top["binary"] and case.get("adoptedRelease")==release
    return {"action":"current" if adopted or case.get("installed")==top["binary"] else "adopt","order":order}

if __name__=="__main__":
    print(json.dumps([decide(case) for case in json.load(sys.stdin)]))
