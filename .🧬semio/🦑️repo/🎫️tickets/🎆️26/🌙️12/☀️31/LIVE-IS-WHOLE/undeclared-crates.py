"""🧷️ Names every own crate that Rust code reaches by its name (semio_…::) although the manifest of the crate that mounts the file does not declare it. Goes over the crates that mount a file changed since a time, by change-sets' reader. A hint where a macro or a re-export brings the name in. Reads only. A crate declared only for tests is named as "tests only" when code outside a test path uses it. Usage, from the checkout root: python3 -I undeclared-crates.py <json with the changed paths | --hours=<n>> [--stage=<folder>]"""
import collections,importlib.util as iu,glob,json,os,re,sys,time
f=glob.glob(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/LOGICAL*/rust-names.py")[0];z=iu.spec_from_file_location("rust_names",f);sys.dont_write_bytecode=True;rs=iu.module_from_spec(z);z.loader.exec_module(rs)
S=next((a[8:].rstrip("/") for a in sys.argv if a.startswith("--stage=")),None);new={}
if S:
    for r,_,F in os.walk(S+"/tree"):
        for x in F:p=os.path.join(r,x);new[os.path.relpath(p,S+"/tree")]=open(p,encoding="utf8",errors="replace").read()
rs.load_cache();w=rs.World(new);hours=next((float(a[8:]) for a in sys.argv if a.startswith("--hours=")),None)
def arrived():
    out=set();since=time.time()-hours*3600
    for g in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
        if os.path.getmtime(g)<since:continue
        for l in open(g,encoding="utf8",errors="replace"):
            try:r=json.loads(l)
            except ValueError:continue
            if int(r["hlc"].split("-")[0])/1000>since and not r["path"].startswith(".🧬"):out.add(r["path"])
    return sorted(out)
P=[p for p in (arrived() if hours else json.load(open(sys.argv[1]))) if p.endswith((".rs","Cargo.toml"))];crates={}
for p in P:
    if p.endswith("Cargo.toml"):
        if w.read(p):
            for k,r in w.roots(p):c=w.crate(p,k,r);crates[p,c["root"]]=c
    else:
        for c in w.mounting(p):crates[c["manifest"],c["root"]]=c
bad=collections.defaultdict(set)
for (m,root),c in crates.items():
    own=set(w.deps(m))|{re.sub("-","_",x) for x in w.deps(m)};t=w.read(m) or "";own|={x.replace("-","_") for x in re.findall(r'(?m)^\s*"?([\w-]+)"?(?:\.workspace)?\s*=',t)}|{x.replace("-","_") for x in re.findall(r'(?m)^name\s*=\s*"([^"]+)"',t)}
    late={x.replace("-","_") for h,b in re.findall(r"(?ms)^\[([^\]]+)\]\n(.*?)(?=^\[|\Z)",t) if "dev-dependencies" not in h for x in re.findall(r'(?m)^"?([\w-]+)"?(?:\.workspace)?\s*=',b)}
    dev={x.replace("-","_") for h,b in re.findall(r"(?ms)^\[([^\]]+)\]\n(.*?)(?=^\[|\Z)",t) if "dev-dependencies" in h for x in re.findall(r'(?m)^"?([\w-]+)"?(?:\.workspace)?\s*=',b)}-late
    for q in c["files"]:
        x=re.sub(r"//[^\n]*","",w.read(q) or "")
        here=own|set(re.findall(r"\b(?:as|mod|extern crate|use)\s+(semio_\w+)\s*[;{]",x))
        for n in set(re.findall(r"(?<![\w:$])(?:::)?(semio_[a-z0-9_]+)::",x))-(here-(dev if not re.search("🧪|test",q) else set())):bad[m,n+(" (tests only)" if n in dev else "")].add(q)
print(len(P),"changed files,",len(crates),"crate targets,",len(bad),"undeclared")
for (m,n),q in sorted(bad.items()):print(n,"|",m,"|",len(q),"files, e.g.",sorted(q)[0][-90:])
