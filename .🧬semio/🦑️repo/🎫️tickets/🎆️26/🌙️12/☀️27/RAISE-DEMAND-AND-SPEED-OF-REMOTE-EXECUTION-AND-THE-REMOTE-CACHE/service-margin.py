"""🧾️ Read only: what grants of steady services hold above their measured use, per machine and kind, from the lines of record-grants.py, and what the proposed booking (highest use of the window plus the larger of a quarter and 32 MB) would give back. Only the published top grants are seen, so the sums are lower bounds. Usage: python3 -I service-margin.py <grants.jsonl>"""
import collections,json,sys
rows=[json.loads(l) for l in open(sys.argv[1])];newest=max(r['t'] for r in rows);rows=[{**r,'g':[g for g in r['g'] if g[4] is not None]} for r in rows if newest-r['t']<26*36e5];span=(max(r["t"] for r in rows)-min(r["t"] for r in rows))/6e4;print(f"{len(rows)} records, {span:.0f} minutes")
high={};born=lambda r,g:(r["o"],g[0],g[1],round((r["t"]/1000-g[5])/20))
for r in rows:
    for g in r["g"]:
        for d in(-1,0,1):
            k=born(r,g);k=(*k[:3],k[3]+d)
            if k in high:break
        else:k=born(r,g)
        h=high.setdefault(k,[0,1e9,0,0,0]);h[0]=max(h[0],g[4]);h[1]=min(h[1],g[4]);h[2]=g[3];h[3]=g[4];h[4]=g[5]
new=lambda peak:round(peak+max(32,peak/4));gain=collections.defaultdict(lambda:[0,0,0,0,0]);kinds=collections.defaultdict(lambda:[0,0,0,0,0])
last={r["o"]:{born(r,g)[:3]+(born(r,g)[3],) for g in r["g"]} for r in rows}
for (o,op,label,b),(peak,low,booked,now,age) in high.items():
    if op!="interactive-service" or age<7200:continue
    alive=any((o,op,label,b+d) in last[o] for d in(-1,0,1))
    if not alive:continue
    k=label or "without a name";back=max(0,booked-new(peak))
    for t in(gain[o],kinds[k]):t[0]+=1;t[1]+=booked;t[2]+=now;t[3]+=peak;t[4]+=back
for name,table in(("kind",kinds),("machine",gain)):
    for k,(n,b,u,p,g) in sorted(table.items()):print(f"{name} {k}: {n} steady over 2 h, booked {b}, used now {u}, highest seen {p}, would give back {g} MB")
jump=sorted(((h[0]-h[1],h[1],h[0],k[0],k[1],k[2]) for k,h in high.items() if h[4]>7200),reverse=True)[:6];print("largest rises seen:",[(j[3],j[4],j[5],f"{j[1]} to {j[2]}") for j in jump])
