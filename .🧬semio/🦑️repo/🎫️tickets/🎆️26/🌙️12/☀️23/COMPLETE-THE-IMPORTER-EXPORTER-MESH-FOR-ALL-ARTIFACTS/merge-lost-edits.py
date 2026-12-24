"""🔀️ Merges plugin edits of this machine back into files that a peer published from an older version. Files a peer edited from our version are left alone. Usage: merge-lost-edits.py <hours> [--apply]; --apply writes only clean merges that remove at most six lines."""
import collections,difflib,hashlib,json,os,subprocess,sys,tempfile,time
root=subprocess.check_output(["git","-C",os.path.dirname(os.path.abspath(__file__)),"rev-parse","--show-toplevel"],text=True).strip()
store="/Volumes/semio-store/v1";since=(time.time()-float(sys.argv[1])*3600)*1000;apply="--apply" in sys.argv
history=collections.defaultdict(list)
for origin in os.listdir(f"{store}/origins"):
    folder=f"{store}/origins/{origin}/segments"
    if not os.path.isdir(folder): continue
    for name in os.listdir(folder):
        if name.startswith("._") or os.path.getmtime(f"{folder}/{name}")<time.time()-3*86400: continue
        for line in open(f"{folder}/{name}",encoding="utf8",errors="ignore"):
            if '"put"' not in line: continue
            try: row=json.loads(line)
            except ValueError: continue
            if row.get("operation")=="put" and str(row.get("path")).startswith("✏️s/🔌️plugins/"): history[row["path"]].append(row)
cache={}
def text(digest):
    if digest not in cache:
        try: cache[digest]=open(f"{store}/blobs/{digest[:2]}/{digest}",encoding="utf8").read()
        except (OSError,UnicodeDecodeError,TypeError): cache[digest]=None
    return cache[digest]
counts=collections.Counter()
for path,rows in sorted(history.items()):
    rows.sort(key=lambda row:row["hlc"]);mine=[i for i,row in enumerate(rows) if row["hlc"].endswith("-g1-m21")]
    if not mine or mine[-1]==len(rows)-1 or int(rows[mine[-1]]["hlc"][:13])<since or path.endswith(".lock") or "generated" in path or "/🎥️shooting/" in path or path.endswith("🪐️space/🗿️artifacts/🪐️space/Cargo.toml"): continue
    own=rows[mine[-1]]["sha256"];later=rows[mine[-1]+1:]
    ours=text(own);short=path.replace("✏️s/🔌️plugins/","");peer=rows[-1]["hlc"][21:]
    if own in [row.get("base") for row in later]: counts["edited from our version"]+=1;continue
    try: live=open(f"{root}/{path}",encoding="utf8").read()
    except OSError: print("ABSENT",peer,short);counts["absent"]+=1;continue
    if ours is None: print("NO BLOB",short);continue
    if hashlib.sha256(live.encode()).hexdigest()==own: continue
    candidates={digest for row in rows for digest in (row.get("sha256"),row.get("base")) if digest}-{own,hashlib.sha256(live.encode()).hexdigest()}
    scored=[(sum(line[:1] in "+-" for line in difflib.unified_diff(text(d).splitlines(),live.splitlines(),n=0)),d) for d in candidates if text(d) is not None]
    if not scored: print("NO BASE",peer,short);counts["no base"]+=1;continue
    base=text(min(scored)[1])
    with tempfile.TemporaryDirectory() as folder:
        for name,content in (("ours",ours),("base",base),("live",live)): open(f"{folder}/{name}","w",encoding="utf8").write(content)
        merged=subprocess.run(["git","merge-file","-p","--diff3","ours","base","live"],cwd=folder,capture_output=True,text=True)
    if merged.returncode: print(f"CONFLICT {merged.returncode}",peer,short);counts["conflict"]+=1;continue
    if merged.stdout==live: counts["nothing missing"]+=1;continue
    added=sum(line[:1]=="+" for line in difflib.unified_diff(live.splitlines(),merged.stdout.splitlines(),n=0));removed=sum(line[:1]=="-" for line in difflib.unified_diff(live.splitlines(),merged.stdout.splitlines(),n=0))
    print(f"MERGE +{added} -{removed}",peer,short);counts["clean merge"]+=1
    if apply and removed<=6 and open(f"{root}/{path}",encoding="utf8").read()==live: open(f"{root}/{path}","w",encoding="utf8").write(merged.stdout);counts["applied"]+=1
print(dict(counts))
