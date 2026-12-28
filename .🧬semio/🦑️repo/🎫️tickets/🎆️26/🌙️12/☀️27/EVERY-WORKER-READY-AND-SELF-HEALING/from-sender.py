"""Fetches files that live lacks from one machine, the sender of the file that names them, and follows what they name themselves (relative imports of TypeScript, `#[path]` and `include!` of Rust) as long as live lacks it; writes a stage with new files only. Usage: from-sender.py <machine> <stage> <file>... Reading only; start programs and sidecars of the replica are left out."""
import base64,glob,hashlib,json,os,re,subprocess,sys,time
M,N,P=sys.argv[1],sys.argv[2],sys.argv[3:];os.chdir("/Users/ueli/Documents/semio");S=os.path.expanduser("~/.local/share/semio/")+N+"/";os.makedirs(S,exist_ok=True);B={};seen=set();lack=[]
R=[re.compile(r'''(?:from|import)\s*\(?\s*["'](\.{1,2}/[^"']+)["']'''),re.compile(r'(?:#\[path\s*=\s*|include(?:_str|_bytes)?!\(\s*)"([^"]+)"')]
while P:
    P=[p for p in P if p not in seen][:60];seen|=set(P);rows=[]
    if not P: break
    for _ in(1,2,3):
        try:
            o=subprocess.run(["lockf","-k","/private/tmp/claude-501/s/520699792670/scratchpad/mesh.lock","repo","fleet","mesh","call",M,"read","--json","--language=en","--input=-"],input=json.dumps({"paths":P},ensure_ascii=False).encode(),capture_output=True,timeout=300,env={**os.environ,"SEMIO_REPO_SELF_REINSTALL":"off"}).stdout.decode();rows=json.JSONDecoder().raw_decode(o[o.index('{"'):])[0]["result"]["rows"];break
        except Exception as e: print(type(e).__name__,flush=True)
    P=[]
    for x in rows:
        p=x["path"]
        if "base64" not in x: lack.append((p,x.get("error")));continue
        b=base64.b64decode(x["base64"]);assert hashlib.sha256(b).hexdigest()==x["sha256"];os.makedirs(os.path.dirname(S+"tree/"+p),exist_ok=True);open(S+"tree/"+p,"wb").write(b);B[p]=None;print("HAS",x["sha256"][:8],len(b),time.strftime("%d. %H:%M",time.localtime(x["mtimeMs"]/1000)),p[-90:],flush=True)
        t=b.decode("utf-8","replace")
        for q in {os.path.normpath(os.path.join(os.path.dirname(p),n)) for r in R for n in r.findall(t)}:
            if not os.path.exists(q) and q not in seen and "🔁️replica/🥾️entry" not in q and "🔁️replica/🧷️sidecars" not in q: P.append(q)
open(S+"stage.json","w",encoding="utf-8").write(json.dumps({"bases":B,"after":[],"deletes":[]},ensure_ascii=False,indent=1)+"\n")
H={}
for s in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    if "/._" in s: continue
    for l in open(s,encoding="utf-8",errors="replace"):
        for p in B:
            if p in l:
                j=json.loads(l)
                if j.get("path")==p: H.setdefault(p,[]).append((time.strftime("%d. %H:%M",time.localtime(int(j["hlc"].split("-")[0])/1e3)),s.split("/")[6],(j.get("sha256") or "deleted")[:8]))
print("files",len(B),"not there",lack,"sent before",H,"in git before",[p[-60:] for p in B if subprocess.run(["git","--no-optional-locks","log","-1","--format=%h","--",p],capture_output=True).stdout.strip()])
