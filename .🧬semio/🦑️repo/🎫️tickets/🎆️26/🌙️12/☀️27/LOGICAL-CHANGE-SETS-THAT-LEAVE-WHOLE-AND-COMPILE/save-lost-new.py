"""🧺️ Fetches rounds of <m> that <m>-lost.sqlite does not have yet, or not saved; for the few that came after the big copy. Usage: python3 -I save-lost-new.py <m03> <since, "30 13:00">"""
import base64,hashlib,json,os,sqlite3,subprocess,sys,time,zlib
m=sys.argv[1];s0=int(time.mktime(time.strptime("2026-12-"+sys.argv[2],"%Y-%m-%d %H:%M"))*1000);d=sqlite3.connect(os.path.expanduser("~/.local/share/semio/")+m+"-lost.sqlite",timeout=300)
def ask(q):
    o=subprocess.run(["repo","fleet","mesh","call","g1-"+m,"lost","--input=-","--json","--language=en"],input=json.dumps(q).encode(),capture_output=True,timeout=240,cwd="/Users/ueli/Documents/semio",env={**os.environ,"SEMIO_REPO_SELF_REINSTALL":"off"}).stdout.decode("utf8","replace");return json.JSONDecoder().raw_decode(o[o.index('{"'):])[0]["result"]
A=[];after=""
while True:
    r=ask({"op":"list","sinceMs":0,"after":after,"limit":100000});A+=r["rows"]
    if not r.get("next"):break
    after=r["next"]
have={x for x,in d.execute("select round from rounds")};N={x["round"]:x for x in A if x["round"] not in have};print(len(A),"there,",len(N),"new")
if N:
    for x in ask({"op":"read","rounds":list(N)})["rows"]:
        n=N[x["round"]];b=base64.b64decode(x.get("base64") or "");ok="base64" in x and hashlib.sha256(b).hexdigest()==n.get("sha256")
        if ok:d.execute("insert or ignore into texts values(?,?)",(n["sha256"],zlib.compress(b,6)))
        d.execute("insert into rounds(round,path,event_ms,written_ms,bytes,sha256,reason,error,saved) values(?,?,?,?,?,?,?,?,?)",(n["round"],n.get("path"),n["eventMs"],n.get("writtenMs"),n.get("bytes"),n.get("sha256"),n.get("reason"),None if ok else x.get("error","differs"),int(ok)));print(" ",ok,n["path"],n.get("reason"),time.strftime("%d %H:%M:%S",time.localtime(n["writtenMs"]/1000)))
    d.commit()
