"""Compares one worker's worktree with live by checksum over the read-only mesh verbs `listing` and `read`, one call at a time, and saves every content that exists nowhere else. Nothing is written on the worker or to live; resumable.
Usage: nice python3 -I worker-unpublished-compare.py <origin> <folder> <destination> [excluded folder …]   (folder "" = the whole tree; stop: create <destination>/STOP)
WALK=<walk.json> takes a finished listing of `store-unpublished-save.py` instead of asking again. Order: other size or only there, then same size in source folders, then below dot folders; equal size and time to the millisecond counts as same.
ORDER=0 reads only the first group, SAMPLE=<n> adds a fixed random sample of the others, RECENT_MS=<ms> all others changed on the worker since then; REPAIR=1 asks again for the folders of names that arrived damaged. FLOOR_GIB=<n> free space below which it stops (28). Files only there that git ignores are never read, `ignored-folders-*.json` counts them by folder.
Classes: same, live-other (live has another content), only-there. State of a content that is not live: `known` (git holds the bytes, or the replica store does and a journal names them; a blob no journal names is the machine's own unpublished work), else `saved`; `too-large` (the verb reads no file above 1 MiB), `secret-name`, `secret-text`, `refused:…` are named by path and size only."""
import base64,collections,hashlib,json,os,re,subprocess,sys,time
root="/Users/ueli/Documents/semio/";store="/Users/Shared/semio-store/v1/"
origin,top,dest=sys.argv[1],sys.argv[2].strip("/"),os.path.expanduser(sys.argv[3]).rstrip("/")+"/";without=[path.strip("/") for path in sys.argv[4:]]
skip={".git",".cache","node_modules","target","dist","📤️dist",".venv","__pycache__",".nx","🗑️generated","🗑generated","🤖️generated","🤖generated",".DS_Store"}
secret=re.compile(r"(^|/)(\.claude/.*|\.codex/.*|settings\.local\.json|\.env(\..*)?|\.npmrc|\.netrc|\.pypirc|id_(rsa|dsa|ecdsa|ed25519)[^/]*|[^/]*(credential|secret|password|passwd|token)s?(\.(json|txt|ya?ml|toml|env|ini|cfg))?|[^/]*\.(pem|key|p12|pfx|keychain(-db)?|kdbx|ppk|jks))$",re.I)
inside=re.compile(rb"-----BEGIN [A-Z ]*PRIVATE KEY-----|\bgh[pousr]_[A-Za-z0-9]{30,}|\bAKIA[0-9A-Z]{16}\b|\bsk-(ant-)?[A-Za-z0-9_-]{32,}|\bxox[abpr]-[A-Za-z0-9-]{20,}")
floor,largest=min(24,int(os.environ.get("FLOOR_GIB","24")))*2**30,1048576;recent=int(os.environ.get("RECENT_MS","0"))
os.makedirs(dest+"tree",exist_ok=True);label=(top or "whole").split("/")[-1];walked,manifest=dest+f"walk-{label}.json",dest+"manifest.tsv"
def say(text): print(time.strftime("%H:%M:%S"),text,flush=True)
def mesh(verb,request):
    for attempt in range(8):
        while (held:=[name for name in ("quiet","quiet-"+origin) if os.path.exists(os.path.expanduser("~/.local/share/semio/hub-slots/")+name)]) or os.path.exists(dest+"STOP"):
            if os.path.exists(dest+"STOP"): raise SystemExit("stopped by the stop file")
            say(f"waits: {held[0]} is set");time.sleep(5)
        try:
            run=subprocess.run(["lockf","-k",os.path.expanduser(f"~/.local/share/semio/worker-lock-{origin}{os.environ.get('LOCK','')}"),"repo","fleet","mesh","call",origin,verb,"--input=-","--json","--language=en"],input=json.dumps(request,ensure_ascii=False).encode(),capture_output=True,cwd=root,timeout=240,env={**os.environ,"SEMIO_REPO_SELF_REINSTALL":"off"})
            text=run.stdout.decode(errors="replace");return json.loads(text[text.index("{"):])["result"]
        except Exception as error: say(f"{verb} failed, try {attempt+1}: {str(error)[:160]}");time.sleep(min(90,10*(attempt+1)))
    raise SystemExit("eight failures in a row; run again to continue")
def listing(dirs):
    """The rows of `dirs`; the reply of `repo fleet mesh call` can cut a character at a block border and damage a name (stream-decoding.md), so all folders with a damaged name are asked again in one call, up to four times; a row that comes back the same is damaged on the disk of the worker. A folder whose own name arrived damaged stays open and is asked in a later round."""
    rows={};todo=list(dirs);hurt=lambda row:"\ufffd" in json.dumps(row,ensure_ascii=False)
    for _ in range(4):
        fresh=[row for row in mesh("listing",{"dirs":todo})["rows"] if row["dir"] in set(todo)];same={row["dir"] for row in fresh if row["dir"] in rows and rows[row["dir"]]==row};rows.update({row["dir"]:row for row in fresh})
        todo=[path for path in todo if path in rows and hurt(rows[path]) and path not in same]
        if not todo: break
        say(f"{len(todo)} folders with a damaged name asked again")
    return {"rows":list(rows.values())}
def local(path):
    try:
        with open(root+path,"rb") as file: return hashlib.sha256(file.read()).hexdigest()
    except OSError: return "-"
state=json.load(open(walked)) if os.path.exists(walked) else {"dirs":[top],"files":{},"other":[],"errors":[],"left":{}}
if os.environ.get("WALK") and not os.path.exists(walked):
    given=json.load(open(os.environ["WALK"]))
    if given["dirs"]: raise SystemExit("the given listing is not finished")
    state={"dirs":[],"other":[],"errors":[["earlier listing",given["errors"]]],"left":{"earlier listing":1},"files":{path:row for path,row in given["files"].items() if not set(path.split("/"))&skip and not any(path==out or path.startswith(out+"/") for out in without)}}
    json.dump(state,open(walked,"w"),ensure_ascii=False)
fresh_only=None
if os.environ.get("REPAIR"):
    sound=lambda path:"/".join(path.split("/")[:next((n for n,part in enumerate(path.split("/")) if "\ufffd" in part),len(path.split("/")))])
    hurt=[path for path in state["files"] if "\ufffd" in path];again={sound(path) for path in hurt}|{sound(row[0]) for row in state["errors"] if "\ufffd" in str(row[0])}|{sound(path) for path in state["dirs"] if "\ufffd" in path}
    for path in hurt: del state["files"][path]
    fresh_only=set()
    for path in state["files"]:
        while "/" in path:
            path=path.rsplit("/",1)[0]
            if path in fresh_only: break
            fresh_only.add(path)
    state["errors"]=[row for row in state["errors"] if "\ufffd" not in str(row[0])];state["dirs"]=[path for path in state["dirs"] if "\ufffd" not in path];say(f"repair: {len(hurt)} damaged names dropped, {len(again)} folders asked again");state["dirs"]+=sorted(again-set(state["dirs"]))
asked=set(state["dirs"])|{path.rsplit("/",1)[0] for path in state["files"] if "/" in path} if state.get("seeded") else set()
while state["dirs"]:
    chunk=state["dirs"][:2000];answer=listing(chunk);seen=set()
    for row in answer["rows"]:
        seen.add(row["dir"])
        if row.get("entries") is None or row.get("truncated") or row.get("cut"): state["errors"].append([row["dir"],str(row.get("error") or "cut")])
        for name,kind,size,time_ in row.get("entries") or []:
            path=f"{row['dir']}/{name}" if row["dir"] else name
            if name in skip or path in without: state["left"][name]=state["left"].get(name,0)+1
            elif kind=="d" and state.get("seeded"):
                if path not in asked: asked.add(path);state["dirs"].append(path)
            elif kind=="d": state["dirs"]+=[path] if fresh_only is None or path not in fresh_only else []
            elif kind=="f": state["files"][path]=[size,time_]
            else: state["other"].append([path,kind])
    if not seen: raise SystemExit("listing answered no folder")
    state["dirs"]=[path for path in state["dirs"] if path not in seen];json.dump(state,open(walked+".part","w"),ensure_ascii=False);os.replace(walked+".part",walked)
    say(f"listed {len(state['files'])} files, {len(state['dirs'])} folders left");time.sleep(.3)
files=state["files"]
if os.environ.get("LIST_ONLY"): say(f"listing finished: {len(files)} files");raise SystemExit(0)
def ignored(paths):
    run=subprocess.run(["git","--no-optional-locks","-c","core.quotepath=false","check-ignore","--stdin","-z"],input="".join(path+"\0" for path in paths).encode(),capture_output=True,cwd=root)
    if run.returncode not in (0,1): raise SystemExit("git check-ignore failed: "+run.stderr.decode(errors="replace")[:200])
    return set(run.stdout.decode(errors="replace").split("\0"))-{""}
if not os.path.exists(manifest): open(manifest,"w",encoding="utf-8").write("path\tsha256\tbytes\tmtime_ms\tsha256_live\tclass\tstate\n")
done={line.split("\t",1)[0] for line in open(manifest,encoding="utf-8").read().split("\n")[1:] if line}
known=set();pattern=re.compile(rb'"(?:sha256|base|loserSha256|winnerSha256|baseSha256)":"([0-9a-f]{64})"')
for name in sorted(os.listdir(store+"origins")):
    folder=f"{store}origins/{name}/segments"
    for segment in sorted(os.listdir(folder)) if os.path.isdir(folder) else []:
        if segment.endswith(".jsonl") and not segment.startswith("._"): known.update(value.decode() for value in pattern.findall(open(f"{folder}/{segment}","rb").read()))
say(f"{len(known)} contents named by the replica journals")
def write(rows):
    with open(manifest,"a",encoding="utf-8") as file: file.writelines("\t".join(map(str,row))+"\n" for row in rows)
first=[]
for path,(size,when) in files.items():
    if path in done: continue
    if secret.search(path): first.append((path,"-",size,int(when),"-","-","secret-name"))
    elif size>largest:
        try: kind="live-same-size" if os.stat(root+path).st_size==size else "live-other"
        except OSError: kind="only-there"
        first.append((path,"-",size,int(when),"-",kind,"too-large"))
write(first);done|={row[0] for row in first}
dropped=ignored([path for path in files if path not in done and not os.path.lexists(root+path)])
folders=collections.defaultdict(lambda:[0,0])
for path in dropped: folder="/".join(path.split("/")[:-1][:7]);folders[folder][0]+=1;folders[folder][1]+=files[path][0]
json.dump(sorted(([folder,*row] for folder,row in folders.items()),key=lambda row:-row[1]),open(dest+f"ignored-folders-{label}.json","w"),ensure_ascii=False,indent=0);say(f"{len(dropped)} files only there and ignored by git: not read, listed by folder")
done|=dropped
def tier(path):
    size,when=files[path]
    try: live=os.stat(root+path)
    except OSError: return 0
    if live.st_size!=size: return 0
    if abs(live.st_mtime*1000-when)<1: return 9
    return 2 if path.startswith(".") else 1
tiers={path:tier(path) for path in files if path not in done}
write([(path,"-",files[path][0],int(files[path][1]),"-","same","same-size-and-time") for path,rank in tiers.items() if rank==9]);done|={path for path,rank in tiers.items() if rank==9}
todo=sorted((path for path in files if path not in done),key=lambda path:(tiers[path],files[path][0],path) if os.environ.get("SMALL_FIRST") else (tiers[path],0,path));chosen={int(rank) for rank in os.environ["ORDER"].split(",")} if os.environ.get("ORDER") else {0,1,2}
if os.environ.get("SAMPLE"):
    import random
    rest=sorted(path for path,rank in tiers.items() if rank in (1,2) and rank not in chosen);picked=sorted(random.Random(20261227).sample(rest,min(int(os.environ["SAMPLE"]),len(rest))),key=lambda path:(tiers[path],path));say(f"sample {len(picked)} of {len(rest)} files with the same size and another time")
else: picked=[]
also={path for path in todo if recent and tiers[path] in (1,2) and tiers[path] not in chosen and files[path][1]>=recent};picked=[path for path in picked if path not in also]
todo=[path for path in todo if tiers[path] in chosen or path in also]+picked;say(f"of these {len(also)} with the same size, changed there since the given time");say(f"by order: {dict(collections.Counter(tiers.values()))}");say(f"{len(todo)} files to compare, {sum(files[path][0] for path in todo)/1e6:.0f} MB; {len(first)} only named");beat=time.time();count=collections.Counter()
while todo:
    chunk,weight=[],0
    for path in todo:
        if len(chunk)==200 or chunk and weight+files[path][0]>2_900_000: break
        chunk.append(path);weight+=files[path][0]
    answer=mesh("read",{"paths":chunk});rows,fresh=[],[]
    for row in answer["rows"]:
        path=row["path"]
        if path not in files: continue
        if "base64" not in row: rows.append((path,"-",files[path][0],int(files[path][1]),local(path),"-","refused:"+str(row.get("error"))[:80].replace("\t"," ")));continue
        data=base64.b64decode(row["base64"]);digest=hashlib.sha256(data).hexdigest()
        if digest!=row["sha256"]: say("checksum failure, asked again: "+path);continue
        live=local(path)
        if live==digest: rows.append((path,digest,len(data),int(row["mtimeMs"]),live,"same","-"))
        else: fresh.append((path,digest,data,int(row["mtimeMs"]),live))
    objects=[hashlib.sha1(b"blob %d\0"%len(data)+data).hexdigest() for _,_,data,_,_ in fresh]
    kept=[line.split()[1]!="missing" for line in subprocess.run(["git","--no-optional-locks","cat-file","--batch-check"],input="\n".join(objects)+"\n",capture_output=True,text=True,cwd=root,env={**os.environ,"GIT_NO_LAZY_FETCH":"1"}).stdout.splitlines()] if fresh else []
    if len(kept)!=len(fresh): raise SystemExit("git did not answer for every content")
    for (path,digest,data,when,live),git in zip(fresh,kept):
        kind="only-there" if live=="-" else "live-other"
        if git or digest in known and os.path.isfile(f"{store}blobs/{digest[:2]}/{digest}"): rows.append((path,digest,len(data),when,live,kind,"known:"+("git" if git else "store")));continue
        if inside.search(data): rows.append((path,"-",len(data),when,live,kind,"secret-text"));continue
        disk=os.statvfs(dest)
        if disk.f_bavail*disk.f_frsize<floor: write(rows);raise SystemExit(f"less than {floor/2**30:.0f} GiB free on the hub: saving stopped, run again to continue")
        target=dest+"tree/"+path;os.makedirs(os.path.dirname(target),exist_ok=True)
        with open(target+".part","wb") as file: file.write(data)
        if hashlib.sha256(open(target+".part","rb").read()).hexdigest()!=digest: raise SystemExit("copy differs: "+path)
        os.replace(target+".part",target);os.utime(target,(when/1000,when/1000))
        rows.append((path,digest,len(data),when,live,kind,"saved"+(":journal-only" if digest in known else "")))
    if not rows: raise SystemExit("read answered no path")
    write(rows);got={row[0] for row in rows};before=tiers[chunk[0]];todo=[path for path in todo if path not in got];count.update(f"{row[5]} {row[6].split(':')[0]}" for row in rows)
    if time.time()-beat>45 or not todo: beat=time.time();say(f"{len(todo)} left; {dict(count)}")
    if not todo or tiers[todo[0]]!=before: say(f"order {before} done: {dict(count)}")
    time.sleep(.3)
say(f"end: {len(files)} files, {len(state['other'])} links or others, folders with errors {len(state['errors'])}, left out by name {state['left']}")
