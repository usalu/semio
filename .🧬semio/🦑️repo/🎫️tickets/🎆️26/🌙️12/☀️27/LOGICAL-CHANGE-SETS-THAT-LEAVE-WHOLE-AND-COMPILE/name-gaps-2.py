"""🏷️ name-gaps.py with rust-names-2.py (mentions too): Rust names that are asked for on live and defined nowhere, in the crates that mount a Rust file which arrived lately, and in crates that use them: the missing half of a change that rust-stage.py finds for a stage. Reads live and today's journals only, asks no machine, compiles nothing. Judges in child processes of at most 100 targets, one at a time, so memory stays bounded; progress goes to standard error. Exit 0 none, 1 some, 2 could not judge.
Usage: python3 -I name-gaps-2.py [minutes=60]"""
import glob,importlib.util as iu,json,os,sys,time
sys.dont_write_bytecode=True
C=os.path.dirname(os.path.abspath(__file__));z=iu.spec_from_file_location("rust_names_2",C+"/rust-names-2.py");rs=iu.module_from_spec(z);z.loader.exec_module(rs)
minutes=float(sys.argv[1]) if len(sys.argv)>1 else 60;since=(time.time()-minutes*60)*1000;when={}
for f in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    if "/._" in f or os.path.getmtime(f)*1000<since:continue
    for l in open(f,encoding="utf8",errors="replace"):
        if '.rs"' in l and l.startswith("{"):
            try:e=json.loads(l)
            except ValueError:continue
            if int(e["hlc"][:13])>=since and e["path"].endswith(".rs") and not e["path"].startswith(".🧬semio/"):when[e["path"]]=max(when.get(e["path"],""),e["hlc"])
try:
    live=rs.World();targets=sorted({t for p in when for t in live.mounters(p)});rs.remember(live)
    print(f"{len(when)} Rust files arrived, {len(targets)} crate targets mount them",file=sys.stderr,flush=True)
    out,_,peak=rs.spread("rust-names-2",{},targets,progress=True);found={k:v for k,v,_ in out}
except Exception as error:print("could not judge:",repr(error)[:600]);sys.exit(2)
print(time.strftime("%T"),len(when),"Rust files of",f"{minutes:g} min in {len(targets)} crate targets,",len(found),"gaps in",len({k[0] for k in found}),f"(largest child {peak>>20} MB)")
for k in sorted(found,key=str):print("name        "," | ".join(str(x) for x in k),"|",str(found[k])[:240])
sys.exit(bool(found))
