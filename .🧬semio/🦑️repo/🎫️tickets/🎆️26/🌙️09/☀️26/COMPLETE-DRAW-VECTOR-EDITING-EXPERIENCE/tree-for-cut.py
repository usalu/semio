"""🌳️ For one playground cut only: `swap` puts the tree into the state of an earlier, fully compiled cut, `back` restores the present tree exactly, `status` says which of the two holds.
The manifest (path, both hashes, mtime, mode) is written first, the present files are cloned aside and verified before anything is replaced, and a guard process runs `back` 12 minutes after `swap`.
Nobody may edit the tree between `swap` and `back`; sync must be off. Run in the repository root: python3 <ticket>/tree-for-cut.py swap [--dry-run] | back | status"""
import fcntl,hashlib,json,os,re,stat,subprocess,sys,time
CUT="/Users/ueli/semio-draw-backup-2026-12-23/base-for-cut"; HOME="/Users/ueli/semio-draw-backup-2026-12-23/tree-for-cut"; RECORD=os.path.join(HOME,"manifest.json"); GUARD_SECONDS=45*60
SKIP_NAMES={".git",".cache",".claude","node_modules","target",".DS_Store","__pycache__"}
SKIP_PATHS=(".🧬semio",".snapshot.json",".snapshot.rows","🌎️hub/🧩️compositions/🖍️draw/🧩️component/🔣️.json","🌎️hub/🧩️compositions/🖍️draw/🧩️component/🛂️.descriptor.semio")
def skipped(path,name): return name in SKIP_NAMES or name.startswith("🗑️") or "🔁️replica" in name or name.endswith((".a02.tmp",".tfc-tmp")) or path in SKIP_PATHS
def walk(root):
    found={}; todo=[""]
    while todo:
        base=todo.pop()
        with os.scandir(os.path.join(root,base)) as entries:
            for e in entries:
                path=base+"/"+e.name if base else e.name
                if skipped(path,e.name): continue
                if e.is_dir(follow_symlinks=False): todo.append(path)
                elif e.is_file(follow_symlinks=False): found[path]=e.stat(follow_symlinks=False)
    return found
def digest(path):
    h=hashlib.sha256()
    with open(path,"rb") as f:
        for block in iter(lambda:f.read(1<<20),b""): h.update(block)
    return h.hexdigest()
def current(path): return digest(path) if os.path.isfile(path) else None
def picked_up(path):
    if os.path.basename(path)!="Cargo.toml": return False
    with open(path,encoding="utf-8",errors="replace") as f: return "[package.metadata.semio" in f.read()
def plan():
    then,now=walk(CUT),walk("."); rows=[]
    for path,info in then.items():
        live=now.get(path)
        if live and live.st_size==info.st_size and (live.st_mtime_ns==info.st_mtime_ns or digest(path)==digest(os.path.join(CUT,path))): continue
        rows.append({"path":path,"live":digest(path) if live else None,"cut":digest(os.path.join(CUT,path)),"mtime":live.st_mtime_ns if live else None,"mode":stat.S_IMODE(live.st_mode) if live else None,"bytes":info.st_size})
    more=sorted(path for path in now if path not in then)
    for path in more:
        if picked_up(path): rows.append({"path":path,"live":digest(path),"cut":None,"mtime":now[path].st_mtime_ns,"mode":stat.S_IMODE(now[path].st_mode),"bytes":0})
    for index,row in enumerate(rows): row["store"]=str(index)
    return rows,more,len(then),len(now)
def clone(source,target): subprocess.run(["cp","-c",source,target],check=True)
def put(source,target,mode,mtime):
    os.makedirs(os.path.dirname(target) or ".",exist_ok=True); temporary=target+".tfc-tmp"
    if os.path.lexists(temporary): os.remove(temporary)
    clone(source,temporary); os.chmod(temporary,mode); os.utime(temporary,ns=(mtime,mtime)) if mtime is not None else os.utime(temporary); os.replace(temporary,target)
def load():
    with open(RECORD,encoding="utf-8") as f: return json.load(f)
def locked():
    os.makedirs(HOME,exist_ok=True); handle=open(os.path.join(HOME,"lock"),"w"); fcntl.flock(handle,fcntl.LOCK_EX); return handle
def swap(dry):
    started=time.time(); held=locked()
    if os.path.exists(RECORD): sys.exit("already swapped (or a swap aborted): run back first")
    rows,more,cut_files,live_files=plan()
    replaced=[r for r in rows if r["live"] and r["cut"]]; added=[r for r in rows if not r["live"]]; removed=[r for r in rows if not r["cut"]]
    print(f"cut {cut_files} files, live {live_files}; replace {len(replaced)}, create {len(added)}, set aside {len(removed)} scanned manifests; {sum(r['bytes'] for r in rows)/1e6:.1f} MB; live-only left in place {len(more)-len(removed)}; planned in {time.time()-started:.1f} s")
    if dry:
        with open(os.path.join(HOME,"dry-run.json"),"w",encoding="utf-8") as f: json.dump({"rows":rows,"more":more},f,ensure_ascii=False,indent=1)
        return
    record={"at":time.time(),"cut":CUT,"rows":rows}
    with open(RECORD+".new","w",encoding="utf-8") as f: json.dump(record,f,ensure_ascii=False,indent=1); f.flush(); os.fsync(f.fileno())
    os.replace(RECORD+".new",RECORD)
    for row in rows:
        if row["live"]:
            copy=os.path.join(HOME,row["store"])
            if os.path.lexists(copy): os.remove(copy)
            clone(row["path"],copy)
            if digest(copy)!=row["live"]: os.remove(RECORD); sys.exit("copy differs from the manifest, nothing replaced: "+row["path"])
    subprocess.Popen([sys.executable,os.path.abspath(__file__),"guard",repr(record["at"])],start_new_session=True,stdin=subprocess.DEVNULL,stdout=open(os.path.join(HOME,"guard.log"),"a"),stderr=subprocess.STDOUT)
    stale=[r["path"] for r in rows if current(r["path"])!=r["live"]]
    if stale: os.remove(RECORD); sys.exit("the tree moved while copying, nothing replaced:\n  "+"\n  ".join(stale[:20]))
    for row in rows:
        if row["cut"]: put(os.path.join(CUT,row["path"]),row["path"],row["mode"] if row["mode"] is not None else 0o644,None)
        else: os.remove(row["path"])
    wrong=sum(current(r["path"])!=r["cut"] for r in rows)
    print(f"swapped: {len(rows)-wrong} of {len(rows)} hold the cut's state, {wrong} do not; {time.time()-started:.1f} s; guard runs back at {time.strftime('%T',time.localtime(record['at']+GUARD_SECONDS))}")
    sys.exit(bool(wrong))
def back():
    started=time.time(); held=locked()
    if not os.path.exists(RECORD): print("nothing to restore"); return
    record=load(); rows=record["rows"]; foreign=[]; restored=0
    for row in rows:
        now=current(row["path"])
        if now==row["live"]:
            if now is not None and os.stat(row["path"]).st_mtime_ns!=row["mtime"]: os.utime(row["path"],ns=(row["mtime"],row["mtime"]))
            continue
        if now!=row["cut"]: foreign.append(row["path"]); continue
        if row["live"] is None:
            os.remove(row["path"]); folder=os.path.dirname(row["path"])
            while folder and not os.listdir(folder) and not os.path.isdir(os.path.join(CUT,folder,"")) : os.rmdir(folder); folder=os.path.dirname(folder)
        else: put(os.path.join(HOME,row["store"]),row["path"],row["mode"],row["mtime"])
        restored+=1
    rest=[r for r in rows if r["path"] not in foreign]
    hashes=sum(current(r["path"])==r["live"] for r in rest); mtimes=sum(r["live"] is None or os.stat(r["path"]).st_mtime_ns==r["mtime"] for r in rest if current(r["path"])==r["live"])
    print(f"back: {restored} restored now; hashes equal {hashes} of {len(rows)}, mtimes equal {mtimes} of {len(rows)}, written by someone else and left {len(foreign)}; {time.time()-started:.1f} s")
    for path in foreign: print("  LEFT",path)
    if not foreign and hashes==len(rows) and mtimes==len(rows): os.replace(RECORD,os.path.join(HOME,time.strftime("manifest-restored-%H%M%S.json")))
    else: sys.exit(1)
def status():
    if not os.path.exists(RECORD): print("present tree (nothing swapped)"); return
    record=load(); rows=record["rows"]; cut=sum(current(r["path"])==r["cut"] for r in rows); live=sum(current(r["path"])==r["live"] for r in rows)
    print(f"swap of {time.strftime('%T',time.localtime(record['at']))} open: {len(rows)} paths, {cut} in the cut's state, {live} in the present state, {len(rows)-cut-live} neither")
def guard(at):
    time.sleep(max(0,at+GUARD_SECONDS-time.time()))
    if os.path.exists(RECORD) and repr(load()["at"])==repr(at): print(time.strftime("%T"),"guard: back was not run, running it",flush=True); back()
if __name__=="__main__":
    command=sys.argv[1]
    if command=="swap": swap("--dry-run" in sys.argv)
    elif command=="back": back()
    elif command=="status": status()
    elif command=="guard": guard(float(sys.argv[2]))
