"""📊️ Per machine and hour: source puts, halves (from the list of half-sets.py), how long the missing files took, and the round time as the middle gap between two sending passes (entries closer than 5 s are one pass; hours with fewer than 8 passes are left out). Reads journals only. Usage: python3 -I halves-by-round.py <list.tsv> "<from>" "<to>" """
import collections,csv,glob,json,os,re,statistics as st,sys,time
a,b=[time.mktime(time.strptime("2026-12-"+x,"%Y-%m-%d %H:%M"))*1000 for x in sys.argv[2:4]];O="/Users/Shared/semio-store/v1/origins/";src=re.compile(r"\.(ts|tsx|mts|js|mjs|rs)$");H=collections.defaultdict(list)
for x in csv.reader(open(sys.argv[1],encoding="utf8"),delimiter="\t"):
    t=time.mktime(time.strptime("2026-12-"+x[0],"%Y-%m-%d %H:%M:%S"))*1000
    if a<=t<b:H[x[1],int((t-a)//3600000)].append((float(x[2]),x[3]))
R=[]
for d in sorted(glob.glob(O+"g1-m*")):
    m=os.path.basename(d);T=[];P=collections.Counter()
    for f in glob.glob(d+"/segments/*.jsonl"):
        if "/._" in f or os.path.getmtime(f)*1000<a:continue
        for l in open(f,encoding="utf8",errors="replace"):
            i=l.find('"hlc":"');w=int(l[i+7:i+20]) if l[i+7:i+20].isdigit() else 0
            if a<=w<b:
                T.append(w);j=l.find('"path":"');p=l[j+8:l.find('"',j+8)]
                if '"operation":"put"' in l and src.search(p) and not p.startswith((".git/",".🧬semio/")):P[int((w-a)//3600000)]+=1
    T.sort();passes=[T[0]] if T else [];last=passes[0] if T else 0
    for w in T:
        if w-last>5000:passes.append(w)
        last=w
    for h in P:
        q=[w for w in passes if int((w-a)//3600000)==h];g=[(y-x)/1000 for x,y in zip(q,q[1:])];r=H.get((m,h),[]);long=[s for s,_ in r if s>60]
        if len(q)>=8 and P[h]>=20:R.append((m[3:],h,P[h],len(r),len(long),st.median(g),st.median([s for s,k in r if k=="arrived"]) if any(k=="arrived" for _,k in r) else None))
def rank(v):
    return [sum(y<x for y in v)+(sum(y==x for y in v)-1)/2 for x in v]
def corr(a,b):
    p,q=st.mean(a),st.mean(b);s=(sum((x-p)**2 for x in a)*sum((y-q)**2 for y in b))**.5;return sum((x-p)*(y-q) for x,y in zip(a,b))/s if s else 0
print("machine-hours",len(R));x=[r[5] for r in R];y=[r[4]/r[2] for r in R]
if len(R)>4:print("rank correlation, round time with share half over 1 min: %.2f"%corr(rank(x),rank(y)))
for lo,hi in((0,60),(60,120),(120,180),(180,9999)):
    q=[r for r in R if lo<=r[5]<hi];n=sum(r[2] for r in q)
    if n:w=[r[6] for r in q if r[6]];print(f"round {lo}-{hi} s: {len(q)} machine-hours, {n} puts, half {sum(r[3] for r in q)/n:.1%}, over 1 min {sum(r[4] for r in q)/n:.1%}, middle wait {st.median(w) if w else '-'} s")
M=collections.defaultdict(list)
for r in R:M[r[0]].append(r)
for m,q in sorted(M.items(),key=lambda z:-sum(r[4] for r in z[1]))[:9]:
    n=sum(r[2] for r in q);w=[r[6] for r in q if r[6]];qx=[r[5] for r in q];print(m,"hours",len(q),"puts",n,"half %.1f%%"%(100*sum(r[3] for r in q)/n),"over 1 min %.1f%%"%(100*sum(r[4] for r in q)/n),"middle round",round(st.median(qx)),"s, wait",round(st.median(w)) if w else "-","s | own correlation","%.2f"%corr(rank(qx),rank([r[4]/r[2] for r in q])) if len(q)>4 and len({r[4]/r[2] for r in q})>1 else "-")
