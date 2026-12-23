import collections,datetime as dt,json,re,sys
def load(p): return [json.loads(line) for line in open(p,encoding="utf-8")]
for tag,minutes in (("offload-23",30),("offload-24",30),("offload-24w8",15)):
    R,U,M=(load(f"🗑️generated/{tag}/{n}.jsonl") for n in ("baseline","units","ramp"))
    start=dt.datetime.fromisoformat(R[0]["at"].replace("Z","+00:00")); end=start+dt.timedelta(minutes=minutes)
    inside=lambda r: start<=dt.datetime.fromisoformat(r["at"].replace("Z","+00:00"))<=end
    remote=[r for r in R if r["kind"]=="remote" and inside(r)]
    passes=sum(1 for r in remote if r["answer"]=="verdict" and r["passed"])
    reds=[r for r in remote if r["answer"]=="verdict" and not r["passed"]]
    tool=sum(1 for r in reds if "is not provisioned" in " ".join(r["lines"]))
    declined=collections.Counter()
    infra=tool
    for r in remote:
        if r["answer"]=="verdict": continue
        d=r["detail"]
        if r["reason"]=="infrastructure": infra+=1
        elif "handed the file back" in d: declined["handed back twice, no headroom"]+=1
        elif r["reason"]=="queue-timeout": declined["queue timeout"]+=1
        elif "no other machine of this platform is Ready" in d: declined["no Ready machine"]+=1
        elif "No compatible worker" in d: declined["no compatible worker"]+=1
        else: declined["no headroom"]+=1
    units=[u for u in U if inside(u) and "executing" in u]
    ex=[u["executing"] for u in units]
    first,last=({x["cause"]:x["count"] for x in u["refusals"]} for u in (units[0],units[-1]))
    print("==",tag,R[0]["at"],"requests",len(remote),"files",len({r["file"] for r in remote}),"pass",passes,"red",len(reds)-tool,"infra",infra,"declined",sum(declined.values()),f"{100*sum(declined.values())/len(remote):.0f}%",dict(declined))
    print("  executing mean %.1f max %d serving %d-%d"%(sum(ex)/len(ex),max(ex),min(u["serving"] for u in units),max(u["serving"] for u in units)))
    print("  scheduler refusals",{k:last[k]-first.get(k,0) for k in last if last[k]-first.get(k,0)})
    disk=[(v,o) for m in M for o,v in m["disk"].items()]
    print("  min disk",min(disk),"danger",sorted({d for m in M for d in m["danger"]}),"hub free GiB min",min(m["hubFreeGiB"] for m in M),"widths",sorted({m["width"] for m in M}))
    print("  red files",[r["file"].split("🔨️modules/")[-1] for r in reds if "is not provisioned" not in " ".join(r["lines"])] if tag!="offload-23" else len(reds)-tool)
