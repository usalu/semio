"""🛡️ Before and after a compile portion on g1-m22: sync process and its start, set-aside rounds and files, free disk, memory, size of the build store's images (a loss of over 2 GiB means pause), and every unsent file of the hub's copy by size and time (listing of its folders, no file is read). `before` keeps the picture, `after` compares and says STOP with the difference. Exit 0 same, 1 different, 2 not answered or a limit not kept (20 GiB free to start, 12 to go on, memory calm, 4,096 MB of headroom to start).
Usage: python3 -I m22-guard.py before|after [name of the portion]"""
import json,os,re,sqlite3,subprocess,sys,time
L=os.path.expanduser("~/.local/share/semio/");F=L+"m22-guard.json";ns={};exec(open(L+"mesh_ask.py",encoding="utf8").read(),ns)
def status():
    with ns["one_question"]("m22"):x=subprocess.run(["repo","fleet","mesh","call","g1-m22","status","--json","--language=en"],capture_output=True,timeout=170,cwd="/Users/ueli/Documents/semio",env={**os.environ,"SEMIO_REPO_SELF_REINSTALL":"off"}).stdout.decode()
    r=json.JSONDecoder().raw_decode(x[x.index('{"'):])[0]["result"];b=r["boot"];return {"sync pid":b["daemon"]["pid"],"sync start min":round((r["wallMs"]-b["daemon"]["ageMs"])/60000),"set aside rounds":b["facts"]["lost"]["rounds"],"set aside files":b["facts"]["lost"]["files"]},r["diskFreeBytes"]/2**30,round(sum(i["bytes"] for i in r["disk"]["census"]["images"] if re.search(r"/p(-[0-9a-f]+)?/fixed\.dmg$",i["path"]))/2**30,2)
d=sqlite3.connect(f"file:{L}m22-unsent.sqlite?mode=ro",uri=True,timeout=60);P=[p for p,s,l in d.execute("select path,sha256,live_sha256 from files") if s!=l and "⚡️cache" not in p]
try:
    same,disk,store=status();rows=ns["ask"]("m22","listing",sorted({os.path.dirname(p) for p in P}));N={(r["dir"]+"/" if r["dir"] else "")+e[0]:[e[2],int(e[3])] for r in rows for e in r.get("entries") or [] if e[1]=="f"}
except Exception as e:print("no whole answer:",repr(e)[:200]);sys.exit(2)
m=json.load(open("/Users/Shared/semio-store/v1/origins/g1-m22/memory.json"));age=time.time()-(m.get("wallMs") or m.get("atMs") or 0)/1000;files={p:N[p] for p in P if p in N};start=sys.argv[1]=="before";ok=disk>=(20 if start else 12) and m.get("level")=="calm" and age<120 and (not start or m.get("headroomMegabytes",0)>=4096)
print(time.strftime("%T"),sys.argv[1],*sys.argv[2:],"|",same,"| build store",store,"GiB | free",round(disk,1),"GiB | memory",m.get("level"),m.get("headroomMegabytes"),"MB, read",round(age),"s ago | unsent files found",len(files),"of",len(P))
if start:json.dump({"same":same,"files":files,"store":store},open(F,"w"),ensure_ascii=False)
else:
    o=json.load(open(F));diff=[f"{k}: {o['same'][k]} -> {same[k]}" for k in same if same[k]!=o["same"][k]]+[f"file {p[-90:]}: {o['files'].get(p)} -> {files.get(p)}" for p in sorted(set(o["files"])|set(files)) if o["files"].get(p)!=files.get(p)]
    if diff:print("STOP, different:",*diff[:20],sep="\n  ");sys.exit(1)
    if o.get("store") and o["store"]-store>2:print("PAUSE: the build store shrank by",round(o["store"]-store,1),"GiB");sys.exit(1)
    print("nothing changed; build store",o.get("store"),"->",store,"GiB")
if not ok:print("LIMIT not kept");sys.exit(2)
