import hashlib,json,sys

WANT_FRESH=300000;CLAIM_FRESH=3600000;SETTLE=300000;PEER_FRESH=600000;SHAPES=8
MAXIMUM=8192;CAP=4000;PASSES=2

def key(args):
    return hashlib.sha256(json.dumps(args,separators=(",",":"),ensure_ascii=False).encode("utf-8")).hexdigest()[:16]

def ceiling(total):
    return min(MAXIMUM,total*CAP//10000) if total>0 else 0

def choice(case):
    shapes={}
    for w in case["wants"]:
        if w["origin"]==case["self"] or case["now"]-w["atMs"]>WANT_FRESH: continue
        k=key(w["arguments"]);s=shapes.setdefault(k,{"key":k,"arguments":w["arguments"],"need":0,"at":0,"origins":set()})
        s["need"]=max(s["need"],w["neededMegabytes"]);s["at"]=max(s["at"],w["atMs"]);s["origins"].add(w["origin"])
    ordered=sorted(shapes.values(),key=lambda s:(-s["need"],s["key"]))[:SHAPES]
    reason=None;unfundable=[]
    for s in ordered:
        if s["need"]>case["ceilingMegabytes"]:
            unfundable.append(s["key"]);reason=reason or "own-ceiling";continue
        if any(p["origin"]!=case["self"] and p["ready"] and p["ageMilliseconds"]<=PEER_FRESH and p["ceilingMegabytes"]>=s["need"] for p in case["peers"]):
            reason=reason or "worker-can";continue
        c=case["claim"]
        if c is not None and c["key"]==s["key"] and case["now"]-c["atMs"]<CLAIM_FRESH:
            reason=reason or "claimed";continue
        d=case["produced"].get(s["key"])
        if d is not None and s["at"]-d<SETTLE:
            reason=reason or "settling";continue
        return {"action":"produce","key":s["key"],"arguments":s["arguments"],"neededMegabytes":s["need"],"origins":sorted(s["origins"])}
    return {"action":"idle","reason":reason or "no-wants","unfundable":unfundable}

def following(exits):
    if any(c!=0 for c in exits): return "failed"
    return "done" if len(exits)>=PASSES else "next"

if __name__=="__main__":
    mode=sys.argv[1];payload=json.loads(sys.argv[2])
    if mode=="choice": print(json.dumps([choice(c) for c in payload]))
    elif mode=="key": print(json.dumps([key(a) for a in payload],ensure_ascii=False))
    elif mode=="pass": print(json.dumps([following(e) for e in payload]))
    elif mode=="ceiling": print(json.dumps([ceiling(t) for t in payload]))
