"""🛟️ Copies files that someone edited or added in stage overlays which the regular bound removes within 24 hours or which were set aside as trash; it never changes an overlay. Originals set aside in <overlay>.real are compared the same way.
A file counts as untouched when its change time is not later than the last sync of the overlay and differs from its modification time (a clone keeps the modification time of its source, a write sets both). All others are compared with the live file, the staged file and the git objects; what equals none of them is copied and listed.
Usage: python3 -I overlay-rescue.py <seconds per overlay before it stops> [<number of overlays in this run>]"""
import hashlib,json,os,re,shutil,stat,subprocess,sys,time
LIVE="/Users/ueli/Documents/semio/";BASE="/Users/ueli/.l/3f08/";STAGES=os.path.expanduser("~/.local/share/semio/");OUT=STAGES+"overlay-rescue-2026-12-27/"
LIMIT,COUNT=float(sys.argv[1]),int(sys.argv[2]) if len(sys.argv)>2 else 10**6
SKIP={"node_modules","target",".git",".nx","🗑️generated"};BUDGET=2<<30;MINE={"trash-st-overlay-gc-3e4325"}
sides=("",".lock",".real",".sync.json")
def used(name): return max(os.lstat(BASE+name+s).st_mtime for s in sides if os.path.lexists(BASE+name+s))
def read(path):
    try:
        with open(path,"rb") as handle: return handle.read()
    except OSError: return None
owner={hashlib.sha256((STAGES+name).encode()).hexdigest()[:6]:name for name in os.listdir(STAGES)}
git=subprocess.Popen(["git","-C",LIVE,"cat-file","--batch-check"],stdin=subprocess.PIPE,stdout=subprocess.PIPE)
def known(data):
    git.stdin.write(hashlib.sha1(b"blob %d\0"%len(data)+data).hexdigest().encode()+b"\n");git.stdin.flush()
    return b"missing" not in git.stdout.readline()
now=time.time();names=sorted((used(n),n) for n in os.listdir(BASE) if n.startswith(("st-","trash-st-","trash-2-st-")) and "." not in n and os.path.isdir(BASE+n))
due=[(at,n) for at,n in names if (now-at>48*3600 or n.startswith("trash-")) and n not in MINE and not os.path.exists(OUT+n+"/list.json")];due=sorted(due,key=lambda row:not row[1].startswith("trash-"))[:COUNT];copied=sum(row.get("bytes",0) for n in os.listdir(OUT) if os.path.exists(OUT+n+"/list.json") for row in json.load(open(OUT+n+"/list.json"))["files"] if "copied" not in row["state"]) if os.path.isdir(OUT) else 0
os.makedirs(OUT,exist_ok=True)
for at,name in due:
    while os.path.exists(os.path.expanduser("~/.local/share/semio/hub-slots/quiet")): time.sleep(10)
    root=BASE+name+"/";begin=time.time();old=re.sub(r"^trash-(?:2-)?","",name);record=read(BASE+name+".sync.json") or (None if name==old or os.path.isdir(BASE+old) else read(BASE+old+".sync.json"))
    synced=json.loads(record)["at"]/1000+2 if record else None
    stage=owner.get(name[-6:]);rows=[];seen=later=0;stack=[top for top in (root,BASE+name+".real/") if os.path.isdir(top) and not os.path.islink(top[:-1])];complete=True;skipped=set()
    while stack:
        if time.time()-begin>LIMIT: complete=False;break
        folder=stack.pop()
        try: entries=list(os.scandir(folder))
        except OSError as error: rows.append({"path":folder[len(BASE+name):],"state":"unreadable","why":str(error)});continue
        for entry in entries:
            seen+=1;aside=entry.path.startswith(BASE+name+".real/");path=entry.path[len(BASE+name+(".real/" if aside else "/")):]
            try: info=entry.stat(follow_symlinks=False)
            except OSError: continue
            if stat.S_ISDIR(info.st_mode):
                if entry.name in SKIP or path==".cache": skipped.add(path if path==".cache" else entry.name)
                else: stack.append(entry.path)
                continue
            if path==".land-overlay" or synced is not None and info.st_ctime<=synced and abs(info.st_ctime-info.st_mtime)>2: continue
            if synced is None:
                try:
                    live=os.lstat(LIVE+path)
                    if live.st_size==info.st_size and abs(live.st_mtime-info.st_mtime)<.002: continue
                except OSError: pass
            later+=1
            if not stat.S_ISREG(info.st_mode): rows.append({"path":path,"state":"link-or-special","target":os.readlink(entry.path) if stat.S_ISLNK(info.st_mode) else None});continue
            data=read(entry.path)
            if data is None: rows.append({"path":path,"state":"unreadable"});continue
            if data==read(LIVE+path) or stage and data==read(STAGES+stage+"/tree/"+path) or known(data): continue
            row={"path":path,"state":"added" if not os.path.lexists(LIVE+path) else "edited","bytes":len(data),"sha256":hashlib.sha256(data).hexdigest(),"setAside":aside,"modified":time.strftime("%Y-%m-%dT%H:%M:%S",time.localtime(info.st_mtime))}
            if copied+len(data)>BUDGET: row["state"]+=", not copied: budget"
            else:
                target=OUT+name+("/set-aside/" if aside else "/files/")+path;os.makedirs(os.path.dirname(target),exist_ok=True);shutil.copy2(entry.path,target);copied+=len(data)
                if hashlib.sha256(read(target)).hexdigest()!=row["sha256"]: row["state"]+=", copy differs"
            rows.append(row)
    seconds=round(time.time()-begin,1)
    summary={"overlay":name,"stage":stage,"lastUse":time.strftime("%Y-%m-%dT%H:%M:%S",time.localtime(at)),"syncRecord":synced is not None,"complete":complete,"seconds":seconds,"entries":seen,"changedLater":later,"skipped":sorted(skipped),"files":rows}
    os.makedirs(OUT+name,exist_ok=True)
    with open(OUT+name+("/list.json" if complete else "/list-partial.json"),"w",encoding="utf8") as handle: json.dump(summary,handle,ensure_ascii=False,indent=1)
    print(name,stage,"complete" if complete else "STOPPED",seconds,"s",seen,"entries",later,"looked at",len(rows),"listed",flush=True)
    if not complete: print("limit per overlay reached, stopping");sys.exit(3)
