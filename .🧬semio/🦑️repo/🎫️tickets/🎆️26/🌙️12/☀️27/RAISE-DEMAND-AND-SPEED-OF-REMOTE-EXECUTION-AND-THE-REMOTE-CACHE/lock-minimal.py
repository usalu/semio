"""🎯️ Finds the few third-party crates whose alignment lets the most local crates of two workspaces have the same dependency tree: for every local crate in both locks the set of third-party versions that differ below it, then greedily the crate that frees the most. Reads two lock files. Usage: python3 -I lock-minimal.py <lock a> <lock b>"""
import collections,re,sys
def read(p):
    P={};by=collections.defaultdict(list)
    for x in open(p,encoding="utf8").read().split("[[package]]")[1:]:
        n=re.search(r'^name = "(.+)"',x,re.M)[1];v=re.search(r'^version = "(.+)"',x,re.M)[1];m=re.search(r"^dependencies = \[(.*?)^\]",x,re.S|re.M);P[(n,v)]=("\nsource = " not in x,re.findall(r'"(.+?)"',m[1]) if m else []);by[n].append(v)
    def res(q):
        q=q.split();return(q[0],q[1] if len(q)>1 else by[q[0]][0])
    return {k:(l,[res(q) for q in d]) for k,(l,d) in P.items()}
def closure(P,k,memo):
    if k in memo:return memo[k]
    seen=set();q=[k]
    while q:
        x=q.pop()
        if x in seen:continue
        seen.add(x);q+=P[x][1]
    memo[k]=frozenset(x for x in seen if not P[x][0]);return memo[k]
A,B=read(sys.argv[1]),read(sys.argv[2]);ma,mb={},{};bad={}
for k in A:
    if A[k][0] and k in B and B[k][0]:
        d=closure(A,k,ma)^closure(B,k,mb);bad[k[0]]={n for n,_ in d}
print(len(bad),"local crates in both;",sum(not v for v in bad.values()),"have the same third-party set already")
c=collections.Counter(n for v in bad.values() for n in v);print("below the most of them:",c.most_common(16))
done=set();left={k:set(v) for k,v in bad.items() if v}
groups=collections.Counter(frozenset(v) for v in left.values());print("commonest sets that differ:",[(n,sorted(s)[:8],len(s)) for s,n in groups.most_common(6)])
for step in range(1,61):
    best=None;cand=collections.Counter()
    for v in left.values():
        r=v-done
        if r:cand[min(r,key=lambda n:-c[n])]+=1
    if not cand:break
    n=cand.most_common(1)[0][0];done.add(n);free=sum(1 for v in bad.values() if v<=done)
    if step in(1,2,3,4,5,8,12,16,20,30,40,60):print(step,"aligned:",free,"of",len(bad),"equal | last",n)
if len(sys.argv)>3:
    w=set(sys.argv[3].split(","));print("aligned",sorted(w),"->",sum(v<=w for v in bad.values()),"of",len(bad))
    for n in sorted(w):print("  ",n,"a:",sorted(v for m,v in A if m==n),"b:",sorted(v for m,v in B if m==n))
