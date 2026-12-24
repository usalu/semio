"""⏩️ Lists files whose newest published version was never applied here although the live file is exactly an earlier version of it, and with --apply writes that version. Files edited here are left alone. Usage: catch-up.py <hours> [--apply] [part of a path]"""
import collections,hashlib,json,os,subprocess,sys,time
root=subprocess.check_output(["git","-C",os.path.dirname(os.path.abspath(__file__)),"rev-parse","--show-toplevel"],text=True).strip()
store="/Volumes/semio-store/v1";hours=float(sys.argv[1]);apply="--apply" in sys.argv;part=next((a for a in sys.argv[2:] if not a.startswith("--")),"")
rows=collections.defaultdict(list)
for origin in os.listdir(f"{store}/origins"):
    folder=f"{store}/origins/{origin}/segments"
    if not os.path.isdir(folder): continue
    for entry in os.scandir(folder):
        if entry.name.startswith("._") or entry.stat().st_mtime<time.time()-(hours+24)*3600: continue
        for line in open(entry.path,encoding="utf8",errors="ignore"):
            try: row=json.loads(line)
            except ValueError: continue
            path=str(row.get("path"))
            if path.startswith(("✏️s/","🧰️framework/","🌎️hub/")) and part in path: rows[path].append(row)
counts=collections.Counter()
for path,history in sorted(rows.items()):
    history.sort(key=lambda row:row["hlc"]);last=history[-1]
    if last.get("operation")!="put" or last["hlc"].endswith("-g1-m21") or int(last["hlc"][:13])/1000>time.time()-900 or int(last["hlc"][:13])/1000<time.time()-hours*3600: continue
    live=f"{root}/{path}"
    have=hashlib.sha256(open(live,"rb").read()).hexdigest() if os.path.isfile(live) else None
    if have==last["sha256"]: counts["current"]+=1;continue
    earlier={digest for row in history for digest in (row.get("sha256"),row.get("base")) if digest}
    if have is not None and have not in earlier: counts["differs here"]+=1;continue
    kind="missing" if have is None else "behind";counts[kind]+=1
    print(kind,time.strftime("%d %H:%M",time.localtime(int(last["hlc"][:13])/1000)),last["hlc"][21:],path)
    if apply:
        try: data=open(f"{store}/blobs/{last['sha256'][:2]}/{last['sha256']}","rb").read()
        except OSError: counts["no content"]+=1;continue
        if hashlib.sha256(data).hexdigest()!=last["sha256"]: counts["bad content"]+=1;continue
        os.makedirs(os.path.dirname(live),exist_ok=True);temporary=live+".part"
        open(temporary,"wb").write(data);os.replace(temporary,live);counts["applied"]+=1
print(dict(counts))
