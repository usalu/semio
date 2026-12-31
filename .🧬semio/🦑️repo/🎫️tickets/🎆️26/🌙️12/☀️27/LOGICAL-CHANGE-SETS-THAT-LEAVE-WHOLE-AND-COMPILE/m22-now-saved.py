"""🔐️ Asks m22 for every file of the old m22-work stages and says where its bytes differ from the saved text the stage was made of. Reads the machine only; writes <work>/saved.json.
Usage: python3 -I m22-now-saved.py <work folder>"""
import glob,hashlib,json,os,sqlite3,subprocess,sys,time
os.environ["SEMIO_REPO_SELF_REINSTALL"]="off"
W=sys.argv[1].rstrip("/")+"/";L=os.path.expanduser("~/.local/share/semio/");R="/Users/ueli/Documents/semio/"
paths=sorted({p for d in glob.glob(L+"m22-work-*-stage") if not d.endswith("CHECK-stage") for p in json.load(open(d+"/stage.json"))["bases"]})
saved={p:s for p,s in sqlite3.connect("file:"+W+"m22-before.sqlite?mode=ro",uri=True).execute("select path,sha256 from files")}
judged={}
for r in json.load(open(L+"unsealed-2026-12-29/m22.judged.json")):
    if r.get("sha256"):judged[r["path"]]=(r["mtimeMs"],r["sha256"])
times={p:t for p,t in sqlite3.connect("file:"+W+"m22-before.sqlite?mode=ro",uri=True).execute("select path,mtime_ms from files")}
for p,(t,s) in judged.items():
    if p not in saved or t>times[p]+1500:saved[p]=s
rows={};left=list(paths);tries=0
while left and tries<20:
    part,left=left[:60],left[60:]
    try:
        out=subprocess.run(["repo","fleet","mesh","call","g1-m22","read","--input=-","--json","--language=en"],input=json.dumps({"paths":part},ensure_ascii=False).encode(),capture_output=True,timeout=170,cwd=R).stdout.decode()
        result=json.JSONDecoder().raw_decode(out[out.index('{"'):])[0]["result"]
    except(ValueError,KeyError,subprocess.TimeoutExpired):tries+=1;left=part+left;time.sleep(5);continue
    got={x["path"]:x for x in result["rows"]};rows.update(got);rest=[p for p in part if p not in got]
    if len(rest)==len(part):tries+=1
    left=rest+left;print(len(rows),"of",len(paths),flush=True)
out={}
for p in paths:
    x=rows.get(p) or {};now=x.get("sha256");live=hashlib.sha256(open(R+p,"rb").read()).hexdigest() if os.path.isfile(R+p) else None
    state="same" if now and now==saved.get(p) else "no-answer" if p not in rows else "took-live" if now and now==live else "not-read:"+str(x.get("error")) if not now else "differs"
    out[p]={"state":state,"saved":saved.get(p),"now":now,"mtime":x.get("mtimeMs")}
json.dump(out,open(W+"saved.json","w"),ensure_ascii=False,indent=0)
import collections;print("END",dict(collections.Counter(v["state"] for v in out.values())))
