"""Fetches with the read-only gate verb `read` the Rust files live declares but lacks from the worker that last published the declaring file, follows the declarations inside the fetched files, and saves them under ~/.local/share/semio/declared-rust-2026-12-27/<worker>/. Changes nothing on live or on a worker. Argument: days back."""
import base64,hashlib,json,os,re,subprocess,sys,time
T=os.path.dirname(os.path.abspath(__file__));root="/Users/ueli/Documents/semio/";D=os.path.expanduser("~/.local/share/semio/declared-rust-2026-12-27/")
out=subprocess.run([sys.executable,"-I",T+"/declared-rust-missing.py",sys.argv[1]],capture_output=True,text=True).stdout.split("\n");want={}
for i,l in enumerate(out):
    if l.startswith(("BUILD","tests")):
        m=re.search(r"last from (\S+)",out[i+1]);want.setdefault(m[1],{})[l[7:].strip()]=l[:5]
def read(o,part):
    for _ in range(4):
        try:
            t=subprocess.run(["repo","fleet","mesh","call",o,"read","--input=-","--json","--language=en"],input=json.dumps({"paths":part},ensure_ascii=False).encode(),capture_output=True,cwd=root,timeout=120,env={**os.environ,"SEMIO_REPO_SELF_REINSTALL":"off"}).stdout.decode(errors="replace");r=json.loads(t[t.index("{"):])["result"]["rows"]
            if len(r)==len(part): return r
        except Exception: pass
        time.sleep(4)
    return [{"error":"no answer"}]*len(part)
rows=[]
for o,paths in want.items():
    todo,seen=list(paths),set(paths)
    while todo:
        part,todo=todo[:60],todo[60:]
        for p,x in zip(part,read(o,part)):
            if "sha256" not in x: rows.append((o,p,paths.get(p,"inner"),"-",x.get("error"),0));continue
            b=base64.b64decode(x["base64"]);assert hashlib.sha256(b).hexdigest()==x["sha256"];f=D+o+"/"+p;os.makedirs(os.path.dirname(f),exist_ok=True);open(f,"wb").write(b);rows.append((o,p,paths.get(p,"inner"),x["sha256"],"saved",int(x["mtimeMs"])))
            for q in re.findall(r'^\s*#\[path = "([^"]+\.rs)"\]',b.decode("utf-8","replace"),re.M):
                n=os.path.normpath(os.path.join(os.path.dirname(p),q))
                if n not in seen and not os.path.exists(root+n): seen.add(n);todo.append(n)
    mine=[r for r in rows if r[0]==o];print(time.strftime("%T"),o,"asked",len(mine),"saved",sum(r[4]=="saved" for r in mine),"not there",[r[1][-60:]+" "+str(r[4]) for r in mine if r[4]!="saved"][:6],flush=True)
os.makedirs(D,exist_ok=True);open(D+"manifest.tsv","w",encoding="utf-8").write("origin\tpath\tkind\tsha256\tstate\tmtime_ms\n"+"".join("\t".join(map(str,r))+"\n" for r in rows))
