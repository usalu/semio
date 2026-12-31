"""🧷️ One loop on the hub for change sets that arrived in half. Reads what the journals gained, judges every sent source after 45 s against the text before the first of its versions (so a second save does not hide what is still missing), and for missing files runs bring-missing.py: every reachable machine is compared by checksum, one version only, stage of new files. Two machines are asked at once. Lands nothing; one row per event in half-watch.jsonl.
Usage: python3 -I half-watch-2.py <seconds> [hours to look back at the start]"""
import concurrent.futures,glob,json,os,re,subprocess,sys,time
os.environ.update(GIT_CONFIG_COUNT="1",GIT_CONFIG_KEY_0="core.fsmonitor",GIT_CONFIG_VALUE_0="false")
HERE=os.path.dirname(os.path.abspath(__file__));LOG=HERE+"/half-watch.jsonl";SKIPPED={"g1-server","g1-m01","g1-m14","g1-m12","g1-m05","g1-m04","g1-m09","g1-m13","g1-m19"};WAIT,TRIES=45,8
source=open(HERE+"/half-sets.py",encoding="utf8").read().rsplit("\nmain()",1)[0];half={"__name__":"half"};exec(compile(source,"half-sets.py","exec"),half)
ROOT,STORE,names,blob,SKIP=(half[k] for k in("ROOT","STORE","names","blob","SKIP"))
SOURCE=re.compile(r"(\.(ts|tsx|mts|mjs|js|rs)|(^|/)Cargo\.toml)$");HOLDS=os.path.expanduser("~/.local/share/semio/code-holds.txt")
offsets,watched,due={},{},{}
def calm():
    """🤫️ Waits while the main session's mark file lies there."""
    while os.path.exists(os.path.expanduser("~/.local/share/semio/hub-slots/quiet")):time.sleep(10)
def say(**row):
    with open(LOG,"a",encoding="utf8") as out:out.write(json.dumps({"at":time.strftime("%d %H:%M:%S"),**row},ensure_ascii=False)+"\n")
def gained(since):
    rows=[]
    for file in glob.glob(STORE+"origins/*/segments/*.jsonl"):
        if "/._" in file:continue
        size=os.path.getsize(file)
        if file not in offsets:
            if os.path.getmtime(file)<since:offsets[file]=size;continue
            offsets[file]=max(0,size-30_000_000)
        if size<=offsets[file]:continue
        with open(file,"rb") as h:h.seek(offsets[file]);data=h.read(size-offsets[file])
        end=data.rfind(b"\n")+1;offsets[file]+=end
        for line in data[:end].split(b"\n"):
            if b'"path":".' in line:continue
            try:row=json.loads(line)
            except ValueError:continue
            if int(row["hlc"][:13])/1000>=since:rows.append((row["hlc"],file.split("/")[-3],row["path"],row["operation"],row.get("sha256"),row.get("base")))
    return sorted(rows)
def lacking(path,sha):
    text=blob(sha) if sha else None
    return None if text is None else {n for n in names(path,text) if not n.startswith("..") and "$" not in n and not SKIP.search(n) and not os.path.lexists(ROOT+n)}
pool=concurrent.futures.ThreadPoolExecutor(2);asking={}
def bring(machine,ready):
    try:done=subprocess.run(["nice","python3","-B","-I",HERE+"/bring-missing.py",machine[3:],*ready],capture_output=True,text=True,timeout=600);text=done.stdout+done.stderr
    except subprocess.TimeoutExpired:text="TimeoutExpired"
    say(state="asked",machine=machine,wanted=ready,answer=text[-2500:])
def main():
    end=time.time()+float(sys.argv[1]);since=time.time()-3600*float(sys.argv[2] if len(sys.argv)>2 else 1)
    while time.time()<end:
        calm()
        for hlc,origin,path,operation,sha,base in gained(since):
            if operation=="delete":watched.pop(path,None);continue
            if not SOURCE.search(path) or SKIP.search(path) or not sha:continue
            old=watched.get(path)
            if old:old.update(sha=sha,at=int(hlc[:13])/1000)
            elif origin not in SKIPPED:watched[path]={"sha":sha,"at":int(hlc[:13])/1000,"since":int(hlc[:13])/1000,"base":base,"machine":origin,"known":False}
        holds=[h for h in open(HOLDS,encoding="utf8").read().split("\n") if h] if os.path.isfile(HOLDS) else []
        ask={}
        for path,row in list(watched.items()):
            if time.time()-row["at"]<WAIT:continue
            found=lacking(path,row["sha"])
            if found and row["base"]:found-=lacking(path,row["base"]) or set()
            if not path.endswith(".rs") and re.search(r"🧪️|\.test\.",path):found={n for n in found or () if re.search(r"^\s*(import|export)\b[^`]*\b"+re.escape(n.split("/")[-1])+"|"+re.escape(n.split("/")[-1])+r"[\"'];?\s*$",blob(row["sha"]) or "",re.M)}
            if not found:
                if row["known"]:say(state="whole",machine=row["machine"],path=path,seconds=int(time.time()-row["since"]))
                del watched[path];continue
            if not row["known"]:row["known"]=True;say(state="half",machine=row["machine"],path=path,missing=sorted(found),sent=time.strftime("%d %H:%M:%S",time.localtime(row["since"])))
            for name in found:
                if not any(name.startswith(h) for h in holds):ask.setdefault(row["machine"],set()).add(name)
        for machine,wanted in ask.items():
            if machine in asking and not asking[machine].done():continue
            ready=[n for n in sorted(wanted) if due.get(n,(0,0))[0]<=time.time() and due.get(n,(0,0))[1]<TRIES][:40]
            if not ready:continue
            for n in ready:tries=due.get(n,(0,0))[1];due[n]=(time.time()+min(3600,240*2**tries),tries+1)
            asking[machine]=pool.submit(bring,machine,ready)
        time.sleep(10)
main()
