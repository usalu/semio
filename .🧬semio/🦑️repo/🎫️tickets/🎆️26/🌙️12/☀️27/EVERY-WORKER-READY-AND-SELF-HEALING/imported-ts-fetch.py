"""Fetches with the read-only gate verb `read` the files live's TypeScript imports but lacks from the worker that last published the importer, follows relative imports inside them, saves them under ~/.local/share/semio/imported-ts-2026-12-27/<worker>/ and builds `imported-ts-files-stage` of those that are not on live and in no tool closure. Arguments: days back, list of tool files."""
import base64,collections,hashlib,json,os,re,shutil,subprocess,sys,time
T=os.path.dirname(os.path.abspath(__file__));root="/Users/ueli/Documents/semio/";S=os.path.expanduser("~/.local/share/semio/");D=S+"imported-ts-2026-12-27/";E=(".ts",".tsx",".mts",".mjs",".js",".cjs",".json")
rows=json.loads(subprocess.run([sys.executable,"-I",T+"/imported-ts-missing.py",sys.argv[1],"--json"],capture_output=True,text=True).stdout);want=collections.defaultdict(set);tools=set(open(sys.argv[2],encoding="utf-8").read().split("\n"))
fine=lambda p:not os.path.isabs(p) and not p.startswith(("..",".🧬semio","\\","Users")) and "\\u" not in p and "/Users/" not in p and re.search(r"\.[cm]?[jt]sx?$|\.json$|\.css$|\.svg$",p)
for r in rows:
    if fine(r["path"]) and r["origin"]!="g1-server": want[r["origin"]].add(r["path"])
def read(o,part):
    for _ in range(4):
        try:
            t=subprocess.run(["repo","fleet","mesh","call",o,"read","--input=-","--json","--language=en"],input=json.dumps({"paths":part},ensure_ascii=False).encode(),capture_output=True,cwd=root,timeout=120,env={**os.environ,"SEMIO_REPO_SELF_REINSTALL":"off"}).stdout.decode(errors="replace");r=json.loads(t[t.index("{"):])["result"]["rows"]
            if len(r)==len(part): return r
        except Exception: pass
        time.sleep(4)
    return [{"error":"no answer"}]*len(part)
X=re.compile(r"""(?:from|import)\s*\(?\s*["'](\.{1,2}/[^"'\n?]+)["']""");got={}
for o,first in want.items():
    todo,seen,lost=sorted(first),set(first),[]
    while todo:
        part,todo=todo[:60],todo[60:]
        for p,x in zip(part,read(o,part)):
            if "sha256" not in x: lost.append((p,x.get("error")));continue
            b=base64.b64decode(x["base64"]);assert hashlib.sha256(b).hexdigest()==x["sha256"];f=D+o+"/"+p;os.makedirs(os.path.dirname(f),exist_ok=True);open(f,"wb").write(b)
            if p not in got or got[p][1]<x["mtimeMs"]: got[p]=(o,x["mtimeMs"],x["sha256"])
            if p.endswith(E[:-1]):
                for q in X.findall(b.decode("utf-8","replace")):
                    n=os.path.normpath(os.path.join(os.path.dirname(p),q))
                    if n not in seen and fine(n) and not os.path.exists(root+n): seen.add(n);todo.append(n)
    print(time.strftime("%T"),o,"asked",len(seen),"not there",len(lost),[p[-60:]+" "+str(e) for p,e in lost][:5],flush=True)
stage=S+"imported-ts-files-stage/";shutil.rmtree(stage,ignore_errors=True);B={}
for p,(o,_,_) in got.items():
    if os.path.exists(root+p) or p in tools: continue
    f=stage+"tree/"+p;os.makedirs(os.path.dirname(f),exist_ok=True);shutil.copyfile(D+o+"/"+p,f);B[p]=None
json.dump({"version":1,"id":"imported-ts-files-stage","lane":"agent","title":"Files live imports but the workers that wrote them could not publish","bases":B,"deletes":[]},open(stage+"stage.json","w",encoding="utf-8"),ensure_ascii=False,indent=1)
print("fetched",len(got),"stage",len(B),"left out as tool files",[p[-90:] for p in got if p in tools],"written in the last hour",sum(m/1000>time.time()-3600 for _,m,_ in got.values()))
print(collections.Counter("/".join(p.split("/")[:4]) for p in B).most_common(12))
