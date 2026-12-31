"""⏱️ Which texts of a "not sent" list have left their machine meanwhile, from the hub's journals only (the machine is not asked). A later put by the same machine counts as gone out, also with another text.
Usage: python3 -I not-sent-again.py <machine> <list.tsv> <HH:MM to wait for>"""
import glob,json,sys,time
m,f,at=sys.argv[1:];end=time.mktime(time.strptime(time.strftime("%Y-%m-%d ")+at,"%Y-%m-%d %H:%M"));time.sleep(max(0,end-time.time()));R=[l.rstrip("\n").split("\t") for l in open(f,encoding="utf8")][1:];P={r[0]:[] for r in R};since=min(time.mktime(time.strptime("2026 "+r[2],"%Y %d %b %H:%M")) for r in R)*1000
for g in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    if "/._" in g:continue
    for l in open(g,encoding="utf8",errors="replace"):
        i=l.find('"path":"');p=l[i+8:l.find('"',i+8)]
        if p in P:P[p].append(json.loads(l))
for r in R:
    v=sorted(P[r[0]],key=lambda e:e["hlc"]);last=v[-1] if v else None;who=last["hlc"].split("-",2)[2] if last else "-";t=time.mktime(time.strptime("2026 "+r[2],"%Y %d %b %H:%M"))*1000
    k="out, this text" if any(e.get("sha256")==r[1] for e in v) else "out, a later text" if any(e["hlc"].split("-",2)[2]==m and int(e["hlc"][:13])>=t for e in v) else "STILL NOT SENT"+("" if who==m else " and "+who+" sent last")
    print(k,"|",r[2],"|",r[0][-95:])
