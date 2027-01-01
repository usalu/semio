"""🧺️ Fetches set-aside texts that no journal knows from the Macs (mesh verb `lost`, op `read`; nothing is moved or removed there), checks each sum, and keeps each as `set-aside-secured/<mac>/<sum>` with path and round beside it. One stream per Mac. Then reads the file that lies at each path today into `set-aside-now/`. Usage: set-aside-secure.py <judged.json> [--all] [--one]: `--one` takes one Mac after the other; without --all only paths of the 22 landings."""
import base64,collections,concurrent.futures as cf,hashlib,json,os,re,shutil,subprocess,sys,time
os.nice(max(0,15-os.nice(0)));os.environ["SEMIO_LANGUAGE"]="en";R="/Users/ueli/Documents/semio";L=os.path.expanduser("~/.local/share/semio/");S=L+"set-aside-secured/";N=L+"set-aside-now/"
rows=[x for x in json.load(open(sys.argv[1])) if not x["journal"] and (x["landings"] or "--all" in sys.argv)];by=collections.defaultdict(list);[by[x["mac"]].append(x) for x in rows]
SECRET=re.compile(rb"-----BEGIN [A-Z ]*PRIVATE KEY-----|\bsk-ant-[A-Za-z0-9_-]{20,}|\bghp_[A-Za-z0-9]{30,}|\bgithub_pat_[A-Za-z0-9_]{30,}|\bAKIA[0-9A-Z]{16}\b|\bxox[bap]-[0-9A-Za-z-]{20,}");KEYNAME=re.compile(r"(^|/)(\.env(\..*)?|\.npmrc|\.netrc|\.git-credentials|id_(rsa|ed25519|ecdsa|dsa)[^/]*|[^/]*\.(pem|key|p12|pfx|kdbx|mobileprovision))$",re.I)
def call(m,verb,inp):
    for n in range(4):
        try:
            q=subprocess.run(["repo","fleet","mesh","call",m,verb,"--json","--input="+json.dumps(inp,ensure_ascii=False)],cwd=R,capture_output=True,timeout=120).stdout.decode();d=json.JSONDecoder().raw_decode(q[q.find('{"ok"'):])[0]
            if d["ok"]:return d["result"]
        except Exception:pass
        time.sleep(3)
    return None
def groups(X,size):
    g=[];n=0
    for x in X:
        if g and (n+size(x)>1800000 or len(g)>=30):yield g;g=[];n=0
        g.append(x);n+=size(x)
    if g:yield g
def one(m):
    D=S+m+"/";os.makedirs(D,exist_ok=True,mode=0o700);os.makedirs(N+m,exist_ok=True,mode=0o700);c=collections.Counter();want={x["sha256"]:x for x in by[m]};todo=[x for s,x in want.items() if not os.path.exists(D+s)];c["already here"]=len(want)-len(todo);c["name like a key, not read"]=sum(bool(KEYNAME.search(x["path"])) for x in todo);todo=[x for x in todo if not KEYNAME.search(x["path"])]
    for g in groups([x for x in todo if x["bytes"]<=2**20],lambda x:x["bytes"]):
        r=call(m,"lost",{"op":"read","rounds":[x["round"] for x in g]});got={y.get("round"):y for y in (r or {}).get("rows",[])}
        for x in g:
            y=got.get(x["round"]) or next(iter((call(m,"lost",{"op":"read","rounds":[x["round"]]}) or {}).get("rows",[])),{})
            if "base64" not in y:c["refused: "+str(y.get("error","no answer"))]+=1;continue
            b=base64.b64decode(y["base64"])
            if hashlib.sha256(b).hexdigest()!=x["sha256"]:c["sum wrong"]+=1;continue
            if SECRET.search(b):c["looks like a secret, not kept: "+os.path.dirname(x["path"])[-60:]]+=1;continue
            if shutil.disk_usage("/").free<30*2**30:sys.exit("the hub has less than 30 GiB free, stopped")
            open(D+x["sha256"]+".new","wb").write(b);os.replace(D+x["sha256"]+".new",D+x["sha256"]);open(D+x["sha256"]+".path","w",encoding="utf8").write(x["path"]+"\n"+x["round"]+"\n");c["secured"]+=1
        time.sleep(.5)
    c["above 1 MiB, not readable"]=sum(x["bytes"]>2**20 for x in todo);size={x["path"]:x["bytes"] for x in by[m]}
    for g in groups(sorted(size),lambda p:size[p]):
        for y in (call(m,"read",{"paths":g}) or {}).get("rows",[]):
            t=N+m+"/"+hashlib.sha256(y["path"].encode()).hexdigest()
            if "base64" in y and not SECRET.search(base64.b64decode(y["base64"])) and not KEYNAME.search(y["path"]):open(t,"wb").write(base64.b64decode(y["base64"]));c["read today"]+=1
            else:open(t+".error","w").write(y.get("error","?"));c["today: "+y.get("error","?")]+=1
    return m,dict(c),len(size)
with cf.ThreadPoolExecutor(1 if "--one" in sys.argv else 5) as ex:
    for m,c,n in ex.map(one,sorted(by,key=lambda m:-len(by[m]))):print(time.strftime("%T"),m,"paths",n,c,flush=True)
