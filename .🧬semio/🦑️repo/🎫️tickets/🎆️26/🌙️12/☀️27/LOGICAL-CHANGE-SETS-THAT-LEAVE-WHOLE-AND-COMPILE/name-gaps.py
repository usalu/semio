"""🏷️ Rust names that are asked for on live and defined nowhere, in the crates that mount a Rust file which arrived lately, and in crates that use them: the missing half of a change that rust-stage.py finds for a stage. Reads live and today's journals only, asks no machine, compiles nothing. Exit 0 none, 1 some, 2 could not judge.
Usage: python3 -I name-gaps.py [minutes=60]"""
import glob,importlib.util as iu,json,os,sys,time
C=os.path.dirname(os.path.abspath(__file__));z=iu.spec_from_file_location("rust_names",C+"/rust-names.py");rs=iu.module_from_spec(z);z.loader.exec_module(rs)
minutes=float(sys.argv[1]) if len(sys.argv)>1 else 60;since=(time.time()-minutes*60)*1000;when={}
for f in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    if "/._" in f or os.path.getmtime(f)*1000<since:continue
    for l in open(f,encoding="utf8",errors="replace"):
        if '.rs"' in l and l.startswith("{"):
            try:e=json.loads(l)
            except ValueError:continue
            if int(e["hlc"][:13])>=since and e["path"].endswith(".rs") and not e["path"].startswith(".🧬semio/"):when[e["path"]]=max(when.get(e["path"],""),e["hlc"])
try:
    rs.load_cache();live=rs.World();crates={(c["manifest"],c["root"]):c for p in when for c in live.mounting(p)};found={}
    for c in crates.values():found.update(live.judge(c))
    rs.save_cache()
except Exception as error:print("could not judge:",repr(error)[:300]);sys.exit(2)
print(time.strftime("%T"),len(when),"Rust files of",f"{minutes:g} min in {len(crates)} crate targets,",len(found),"gaps in",len({k[0] for k in found}))
for k in sorted(found,key=str):print("name        "," | ".join(str(x)[-110:] for x in k),"|",str(found[k])[:120])
sys.exit(bool(found))
