"""🌊️ Counts the crates of a list whose library mounts a source that derives a mutation leaf or a mutation aggregate: their macro tracks mutation-authority.json, so a changed projection makes each of them stale. Reads only. Crates above them are not counted. Usage, from the checkout root: nice python3 -I who-reads-the-projection.py <crates.txt of crate-folder.py>"""
import glob,importlib.util as iu,os,re,sys,time
sys.dont_write_bytecode=True;sys.setrecursionlimit(9999);sys.argv,F=["x"],sys.argv[1]
z=iu.spec_from_file_location("rn",glob.glob(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/LOGICAL*/rust-names.py")[0]);rs=iu.module_from_spec(z);z.loader.exec_module(rs);rs.load_cache();w=rs.World({})
R=re.compile(r"derive\s*\([^)]*\b(MutationLeaf|Mutations|MutationAggregate)\b");hit={};n=0;seen={};t=time.time()
for l in open(F,encoding="utf8"):
    name,d=l.rstrip("\n").split("\t");n+=1
    for kind,r in w.roots(d+"/Cargo.toml"):
        if kind!="lib":continue
        for q in w.crate(d+"/Cargo.toml",kind,r)["files"]:
            if q not in seen:
                try:m=R.search(open(q,encoding="utf8").read())
                except OSError:m=None
                seen[q]=m and m[1]
            if seen[q]:hit.setdefault(name,seen[q])
    if n%500==0:print(n,len(hit),round(time.time()-t),"s",file=sys.stderr,flush=True)
print(len(hit),"of",n,"crates read the projection");import collections
print(collections.Counter(hit.values()),collections.Counter(re.sub(r"semio-(s-artifact-|s-plugin-)?","",k).split("-")[0] for k in hit).most_common(14))
