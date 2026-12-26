"""🛰️ Compares the files of landing rollback points with what was applied: on the hub and on fleet workers; `--touch` first refreshes the modification time of every file that is missing anywhere (all files with `--touch-all`).
Usage: python3 -I landed-arrival.py [--touch-all|--touch] --workers g1-m07,g1-m16 <rollback-id>..."""
import hashlib,json,os,subprocess,sys,time
ROOT=os.path.abspath(__file__).split("/.🧬semio/")[0]
ROLLBACKS=os.path.expanduser("~/Library/Caches/semio/land/3f08bbea4d32/rollback")
def digest(path):
    return hashlib.sha256(open(path,"rb").read()).hexdigest() if os.path.exists(path) else None
arguments=sys.argv[1:]
touch_all="--touch-all" in arguments
touch="--touch" in arguments
arguments=[a for a in arguments if not a.startswith("--touch")]
workers=arguments[arguments.index("--workers")+1].split(",")
ids=arguments[arguments.index("--workers")+2:]
applied={}
for identity in ids:
    for entry in json.load(open(f"{ROLLBACKS}/{identity}/rollback.json"))["entries"]:
        applied[entry["path"]]=entry["after"]
if touch_all:
    for path in applied:
        if os.path.exists(os.path.join(ROOT,path)): os.utime(os.path.join(ROOT,path))
    print("touched",len(applied),time.strftime("%T"))
    time.sleep(60)
fallen=[p for p,h in applied.items() if digest(os.path.join(ROOT,p))!=h]
print(time.strftime("%T"),"hub",len(applied)-len(fallen),"of",len(applied))
for p in fallen: print("  hub differs:",p)
missing=set()
paths=list(applied)
for worker in workers:
    rows=[]
    for start in range(0,len(paths),20):
        out=subprocess.run(["repo","fleet","mesh","call",worker,"read","--input="+json.dumps({"paths":paths[start:start+20]}),"--language=en"],cwd=ROOT,capture_output=True,text=True,timeout=180).stdout
        try: rows+=json.loads(out[out.index("{"):])["result"]["rows"]
        except (ValueError,KeyError): print("  unreadable answer from",worker,out[:200])
    seen={r["path"]:r.get("sha256") for r in rows}
    bad=[p for p in paths if seen.get(p)!=applied[p]]
    missing.update(bad)
    print(time.strftime("%T"),worker,len(paths)-len(bad),"of",len(paths))
    for p in bad: print("  differs:",p,str(seen.get(p))[:12])
if touch:
    for p in missing:
        if digest(os.path.join(ROOT,p))==applied[p]: os.utime(os.path.join(ROOT,p))
    print("touched",len(missing))
