"""🦀️ For the landing, beside dropped-names.py: would a stage leave a mounted Rust module asking for a name its target does not have, or a path call with a wrong number of arguments? Judges the crates that mount a changed file, and those that use a name it takes away, on live with the stage's text over it (rust-names.py), and leaves out what is broken on live already. Reads the checkout and the stage only, no journal, no store.
Exit 0: nothing new broken (also when the stage has no Rust). 1: new breaks, each named with importer, name and target. 2: could not judge.
Usage: python3 -I rust-stage.py <stage name>"""
import importlib.util as iu,json,os,re,sys,time
C=os.path.dirname(os.path.abspath(__file__));z=iu.spec_from_file_location("rust_names",C+"/rust-names.py");rs=iu.module_from_spec(z);z.loader.exec_module(rs)
S=os.path.expanduser("~/.local/share/semio/")+sys.argv[1];t=time.time()
try:
    j=json.load(open(S+"/stage.json",encoding="utf8"));P=[p for p in [*j["bases"],*(j.get("deletes") or [])] if p.endswith((".rs","Cargo.toml"))];new={p:open(S+"/tree/"+p,encoding="utf8").read() if os.path.isfile(S+"/tree/"+p) else "" for p in P}
    if not P:print("[rust] no Rust in",sys.argv[1]);sys.exit(0)
    rs.load_cache();after=rs.World(new);live=rs.World();rust=[p for p in P if p.endswith(".rs")];crates={(c["manifest"],c["root"]):c for p in rust for c in after.mounting(p)};unmounted=[p for p in rust if not after.mounting(p)]
    gone=set()
    for p in rust:
        a=live.read(p)
        if a:gone|={n for n,_ in rs.defined(a)-rs.defined(new[p])}
    if gone and crates:
        own={k[0] for k in crates};word=re.compile(r"\b(?:"+"|".join(map(re.escape,gone))+r")\b")
        for q in after.all_manifests():
            x=after.read(q)
            if q not in own and x and own&set(after.deps(q).values()):
                for kind,root in after.roots(q):
                    c=after.crate(q,kind,root)
                    if any(word.search(after.read(f) or "") for f in c["files"]):crates[c["manifest"],c["root"]]=c
    found={}
    for c in crates.values():found.update(after.judge(c))
    old=set()
    for (q,root),c in crates.items() if found else ():
        for kind,r in live.roots(q):
            if r==root:old|=set(live.judge(live.crate(q,kind,r)))
    fresh={k:v for k,v in found.items() if k not in old};rs.save_cache()
except SystemExit:raise
except Exception as e:print("[rust] could not judge",sys.argv[1],repr(e)[:300]);sys.exit(2)
for k,v in sorted(fresh.items()):print(f"[rust] BREAKS {k[1]}\n  importer {k[0]}\n  target   {k[2]}\n  {v}")
print(f"[rust] {sys.argv[1]}: {len(rust)} Rust files, {len(unmounted)} mounted nowhere (not judged), {len(crates)} crate targets, {len(fresh)} new breaks, {len(set(found)-set(fresh))} there before; {time.time()-t:.0f} s");sys.exit(1 if fresh else 0)
