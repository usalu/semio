"""💸 Where the compile time of the stored units went: per Mac, per part of the day, the dearest crates, how many crates two Macs both made, and what the parts of the key say about it. Reads only the file of `collect-stored-units.py`. Usage: python3 -I what-the-stored-units-cost.py <units.jsonl> <date, like 2027-01-01> <hour the day begins> [<crates of the describing tool, comma separated>]"""
import collections,json,sys,time
U=[json.loads(l) for l in open(sys.argv[1])];D,H=sys.argv[2],float(sys.argv[3]);tool=set((sys.argv[4] if len(sys.argv)>4 else "").replace("-","_").split(","))-{""}
name=lambda u:(u["origin"] or "?").replace("ueli-workstation-mac-","").replace(".fritz.box","")
hour=lambda u:(lambda t:t.tm_hour+t.tm_min/60)(time.localtime(u["at"]/1000))
U=[u for u in U if u["at"] and time.strftime("%Y-%m-%d",time.localtime(u["at"]/1000))==D]
for part,W in(("night",[u for u in U if hour(u)<H]),("day",[u for u in U if hour(u)>=H])):
    cost=lambda X:sum(u["cost"] or 0 for u in X)/60000
    print(f"== {part}: {len(W)} units, {cost(W):.0f} min of compile time");by=collections.defaultdict(list)
    for u in W:by[name(u)].append(u)
    for m,X in sorted(by.items(),key=lambda x:-cost(x[1])):print(f"   {m:40} {len(X):6} units {cost(X):7.1f} min, over 60 s: {sum((u['cost'] or 0)>=6e4 for u in X):4}, tool {cost([u for u in X if u['crate'] in tool]):.1f}")
    slot=collections.defaultdict(list)
    for u in W:slot[u["slot"]].append(u)
    two=[v for v in slot.values() if len({name(u) for u in v})>1];again=[u for v in two for u in sorted(v,key=lambda u:u["at"])[1:] if name(u)!=name(min(v,key=lambda u:u["at"]))]
    print(f"   same crate in the same shape on two Macs: {len(two)} slots, {len(again)} units made again elsewhere, {cost(again):.1f} min")
    why=collections.Counter();late=collections.Counter()
    for v in two:
        v=sorted(v,key=lambda u:u["at"]);a=v[0]
        for b in v[1:]:
            if name(a)==name(b):continue
            d=sorted({k for k in {*a["parts"],*b["parts"]} if a["parts"].get(k)!=b["parts"].get(k)});own=[k for k in d if not k.startswith("extern")];k=",".join(own) or ("only a dependency" if d else "nothing");why[k]+=1;late[k]+=(b["cost"] or 0)/60000
    for k,n in why.most_common(10):print(f"      {n:6} {late[k]:7.1f} min  {k[:150]}")
    crate=collections.defaultdict(list)
    for u in W:crate[u["crate"]].append(u)
    print("   dearest crates:",", ".join(f"{c} {cost(X):.1f} min/{len(X)}" for c,X in sorted(crate.items(),key=lambda x:-cost(x[1]))[:14]))
