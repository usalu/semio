"""🧩️ Compares stages by reading: files several of them write, and whether the recorded base of each file is the version directly below it in the given order (live, then the lower stages, then ours).
Usage, from the checkout root: python3 -I stage-overlap.py <lower,lower,...> <stage> <stage>..."""
import hashlib,json,os,sys
S=os.path.expanduser("~/.local/share/semio/");lower=[x for x in sys.argv[1].split(",") if x];ours=sys.argv[2:]
def tree(s):
    r=S+s+"/tree";return {os.path.relpath(os.path.join(a,n),r) for a,_,ns in os.walk(r) for n in ns if n!=".DS_Store"}
def sha(p):
    return hashlib.sha256(open(p,"rb").read()).hexdigest() if os.path.isfile(p) else None
trees={s:tree(s) for s in lower+ours};short=lambda p:p.split("📚️library/")[-1]
for s in ours:
    m=json.load(open(S+s+"/stage.json"));print(f"\n== {s}  after={m.get('after')}  files={len(trees[s])} deletes={len(m.get('deletes',[]))}")
    for p in sorted(trees[s]):
        want=m["bases"].get(p);cand=[("live",sha(p))]+[(l,sha(S+l+"/tree/"+p)) for l in lower+ours if l!=s and p in trees[l]]
        below=next(((n,h) for n,h in reversed([c for c in cand if c[0] in lower or c[0]=="live"])),None)
        match=[n for n,h in cand if h==want]
        if want is None and below[1] is None: note="new"
        elif want==below[1]: note="ok on "+below[0]
        else: note=f"BASE DIFFERS: recorded base is {match or 'none of these'}, below lies {below[0]}"
        print("  ",note.ljust(34),short(p))
print("\nshared between ours:")
for i,a in enumerate(ours):
    for b in ours[i+1:]:
        for p in sorted(trees[a]&trees[b]): print("  ",a,"+",b,":",short(p))
