"""⏲️ Writes down each finished round of the sending machines from what they publish themselves (origins/<m>/activity.json: turnMs and stages of the last finished round; attest.json: queue.incoming), one line per new round in rounds-evening.tsv: time, machine, round s, publish s, incoming. Reads local files only. Usage: python3 -u -I round-times.py <hours> ; python3 -I round-times.py table [HH:MM that splits before and after] ; python3 -I round-times.py bins: middle publish per ten minutes; passes under 1 s are outages of the store and left out"""
import collections,json,os,sys,time
F=os.path.dirname(os.path.abspath(__file__))+"/rounds-evening.tsv";S="/Users/Shared/semio-store/v1/origins/g1-"
if sys.argv[1]=="table":
    cut=time.strftime("%d ")+sys.argv[2] if len(sys.argv)>2 else "99";G=collections.defaultdict(list)
    for l in open(F):a=l.split("\t");G[a[1],a[0]>=cut].append((float(a[3]),float(a[2]),int(a[4])))
    for (m,after),v in sorted(G.items()):p=sorted(x[0] for x in v);t=sorted(x[1] for x in v);print(m,"after " if after else "before",len(v),"rounds; publish middle %.0f s, most %.0f s; round middle %.0f s; incoming last %d"%(p[len(p)//2],p[-1],t[len(t)//2],v[-1][2]))
    raise SystemExit
if sys.argv[1]=="bins":
    G=collections.defaultdict(lambda:collections.defaultdict(list));M=["m03","m07","m10","m15","m18","m21"];med=lambda v:sorted(v)[len(v)//2]
    for l in open(F):
        a=l.split("\t")
        if float(a[3])>1:G[a[0][:7]+"0"][a[1]].append(float(a[3]))
    print("day time  "+"   ".join(M)+"   five together (without m21)")
    for b in sorted(G):five=[med(G[b][m]) for m in M[:5] if G[b][m]];print(b," "+"  ".join(f"{med(G[b][m]):4.0f}" if G[b][m] else "   -" for m in M),f"  {sum(five)/len(five):4.0f}" if len(five)==5 else "     -")
    raise SystemExit
end=time.time()+3600*float(sys.argv[1]);last={}
while time.time()<end:
    for m in("m03","m10","m15","m18","m21","m07","m16"):
        try:a=json.load(open(S+m+"/activity.json"));q=json.load(open(S+m+"/attest.json"))["queue"]["incoming"]
        except(OSError,ValueError,KeyError):continue
        k=(a.get("turnMs"),json.dumps(a.get("stages")));old=last.get(m);last[m]=k
        if k[0] and old and old!=k:
            with open(F,"a") as h:h.write("\t".join(map(str,(time.strftime("%d %H:%M:%S"),m,round(k[0]/1000,1),round((a["stages"].get("publish") or 0)/1000,1),q)))+"\n")
    time.sleep(3)
