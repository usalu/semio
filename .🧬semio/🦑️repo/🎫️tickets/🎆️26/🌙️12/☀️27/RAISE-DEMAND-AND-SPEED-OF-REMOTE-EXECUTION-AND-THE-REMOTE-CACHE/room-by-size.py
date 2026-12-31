"""📏️ Read only: in how many readings of the scheduler's own table (load-table-record.ts) a machine would take one more unit of a size: its own report says yes and the free memory it states covers the size. Usage: python3 -I room-by-size.py <load-room.jsonl> [machine...] (last line: at least one of the named machines)"""
import collections,json,sys
S=(256,300,513,1024,2048);c=collections.defaultdict(collections.Counter);n=0;some=collections.Counter();named=sys.argv[2:]
for l in open(sys.argv[1]):
    r=json.loads(l)
    if not r.get("machines"):continue
    n+=1;hit=set()
    for m in r["machines"]:
        c[m["origin"]]["n"]+=1
        for s in S:
            if m["headroom"] and m.get("free",0)>=s and m["pressure"]!="critical":
                c[m["origin"]][s]+=1
                if m["origin"] in named:hit.add(s)
    some.update(hit)
print("readings",n,"| share with room for",*S,"MB")
for o in sorted(c):print(o,*(f"{100*c[o][s]/c[o]['n']:.0f}%" for s in S))
if named:print("+".join(named),*(f"{100*some[s]/max(1,n):.0f}%" for s in S))
