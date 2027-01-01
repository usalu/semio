"""🔗️ Shows how far the lock files of the workspaces agree on third-party crates: which shared crates stand in different versions, and how many local crates of each workspace are built on top of one that differs from the root's. Reads lock files only. Usage: python3 -I lock-drift.py <root of the checkout> <list of lock files>"""
import collections,os,re,sys
B=sys.argv[1]+"/";L=[x.strip() for x in open(sys.argv[2],encoding="utf8")];V={}
for l in L:
    v=collections.defaultdict(set);d=collections.defaultdict(set);local=set()
    for x in open(B+l,encoding="utf8").read().split("[[package]]")[1:]:
        n=re.search(r'^name = "(.+)"',x,re.M)[1]
        if "\nsource = " in x:v[n].add(re.search(r'^version = "(.+)"',x,re.M)[1])
        else:local.add(n)
        m=re.search(r"^dependencies = \[(.*?)^\]",x,re.S|re.M)
        for q in re.findall(r'"(.+?)"',m[1] if m else ""):d[q.split()[0]].add(n)
    V[l]=(v,d,local)
r=V["Cargo.lock"][0];out=[]
for l,(v,d,local) in V.items():
    if l=="Cargo.lock":continue
    both=[n for n in v if n in r];bad=[n for n in both if v[n]!=r[n]];seen=set();q=list(bad)
    while q:
        for p in d.get(q.pop(),()):
            if p not in seen:seen.add(p);q.append(p)
    out.append((len(local&seen),len(local),len(bad),len(both),l,bad))
print(len(L),"locks; against the root's:")
for a,b,c,e,l,bad in sorted(out,reverse=True)[:14]:print(f"{a:5} of {b:5} local crates stand on a differing third-party crate | {c:3} of {e:3} shared ones differ | {l[-60:]} | {', '.join(x for x in ('serde','serde_core','serde_json','syn','proc-macro2','quote','memchr','hashbrown','tokio') if x in bad)}")
n=collections.Counter(tuple(sorted(v['serde'])) for v,_,_ in V.values());print("serde versions over all locks:",dict(n))
