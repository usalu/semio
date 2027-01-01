"""🔴️ What a big check found: the red crates with their first errors, and how many packages of a lock file, and which web components, hang on each. A crate above a red one is never compiled, so behind each there may be more. Reads only. Usage, from the checkout root: python3 -I red-list.py <output folder below ~/.local/share/semio, or several with commas> <lock file> [--page=file.md]"""
import collections,json,os,re,sys
O=[os.path.expanduser("~/.local/share/semio/")+x+"/cargo.log" for x in sys.argv[1].split(",")];t="\n".join(open(o,encoding="utf8",errors="replace").read() for o in O);L=t.split("\n");P=next((a[7:] for a in sys.argv if a.startswith("--page=")),None)
D={}
for b in open(sys.argv[2],encoding="utf8").read().split("[[package]]")[1:]:
    n=re.search(r'name = "([^"]+)"',b)[1];m=re.search(r"dependencies = \[(.*?)\]",b,re.S);D.setdefault(n,set()).update(re.findall(r'"([^" ]+)',m[1]) if m else [])
U=collections.defaultdict(set)
for n,d in D.items():
    for x in d:U[x].add(n)
def above(n):
    s=set();q=[n]
    while q:
        for u in U[q.pop()]:
            if u not in s:s.add(u);q.append(u)
    return s
red=sorted(set(re.findall(r"could not compile `([^`]+)`",t)));made={json.loads(l)["target"]["name"] for l in L if l.startswith('{"reason":"compiler-artifact"')};E=collections.defaultdict(list);cur=[]
for i,l in enumerate(L):
    m=re.match(r"error(\[E\d+\])?: (.*)",l)
    if m and "could not compile" not in l:
        w=next((re.sub(r".*?(?=🧰️framework|✏️s/|🌎️hub|🏢️semio|🏅️)","",x.split("-->")[1].strip()) for x in L[i+1:i+4] if "-->" in x),"");cur.append(((m[1] or "")+" "+m[2][:150],w))
    m=re.match(r"error: could not compile `([^`]+)`",l)
    if m:E[m[1]]+=[x for x in cur if x not in E[m[1]]];cur=[]
rows=sorted(((len(above(r)),r) for r in red),reverse=True);comp=lambda r:sorted(x[10:-10] for x in above(r)|{r} if re.fullmatch(r"semio-hub-.*-component",x));allc=sorted(x[10:-10] for x in D if re.fullmatch(r"semio-hub-.*-component",x));bad=set().union(*[set(comp(r)) for r in red]) if red else set()
out=[f"{len(red)} red crates; {len(made)} targets built; parts finished: {t.count('build-finished')} of {len(O)}",f"Components: {len(allc)}, held up by a red crate below: {len(bad)}, free of red below: {len(allc)-len(bad)}: {', '.join(c for c in allc if c not in bad)}",""]
for n,r in rows:
    out.append(f"## {r}: {n} packages, {len(comp(r))} components\n");out+=[f"- {len(E[r])} errors"]+[f"  - `{e.strip()}` at {w}" for e,w in E[r][:3]];out.append(f"- components: {', '.join(comp(r)) or 'none'}\n")
print("\n".join(out));P and open(P,"w",encoding="utf8").write("\n".join(out))
