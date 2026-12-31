"""🧺️ Fetches rounds of <m> that <m>-lost.sqlite does not have yet, or not saved; for the few that came after the big copy, set aside since the given time, sixty a question, one question at a time per machine. Usage: python3 -I save-lost-new.py <m03> <since, "30 13:00">"""
import base64,hashlib,json,os,sqlite3,subprocess,sys,time,zlib
m=sys.argv[1];s0=int(time.mktime(time.strptime("2026-12-"+sys.argv[2],"%Y-%m-%d %H:%M"))*1000);d=sqlite3.connect(os.path.expanduser("~/.local/share/semio/")+m+"-lost.sqlite",timeout=300)
d.executescript("create table if not exists rounds(round text primary key,path text,event_ms integer,written_ms integer,bytes integer,sha256 text,reason text,error text,saved integer default 0);create table if not exists texts(sha256 text primary key,z blob);")
ns={};exec(open(os.path.expanduser("~/.local/share/semio/mesh_ask.py"),encoding="utf8").read(),ns)
def ask(q):
    with ns["one_question"](m):o=subprocess.run(["nice","-n","5"]+["repo","fleet","mesh","call","g1-"+m,"lost","--input=-","--json","--language=en"],input=json.dumps(q).encode(),capture_output=True,timeout=240,cwd="/Users/ueli/Documents/semio",env={**os.environ,"SEMIO_REPO_SELF_REINSTALL":"off"}).stdout.decode("utf8","replace");return json.JSONDecoder().raw_decode(o[o.index('{"'):])[0]["result"]
A=[];after=""
while True:
    r=ask({"op":"list","sinceMs":s0,"after":after,"limit":100000});A+=r["rows"]
    if not r.get("next"):break
    after=r["next"]
have={x for x,in d.execute("select round from rounds")};N={x["round"]:x for x in A if x["round"] not in have};print(len(A),"there,",len(N),"new",flush=True)
todo=list(N)
while todo:
    r=ask({"op":"read","rounds":todo[:60]});todo=(r.get("rest") or [])+todo[60:]
    if not r["rows"]:raise SystemExit("nothing came")
    for x in r["rows"]:
        n=N[x["round"]];b=base64.b64decode(x.get("base64") or "");ok="base64" in x and hashlib.sha256(b).hexdigest()==n.get("sha256")
        if ok:d.execute("insert or ignore into texts values(?,?)",(n["sha256"],zlib.compress(b,6)))
        d.execute("insert into rounds(round,path,event_ms,written_ms,bytes,sha256,reason,error,saved) values(?,?,?,?,?,?,?,?,?)",(n["round"],n.get("path"),n["eventMs"],n.get("writtenMs"),n.get("bytes"),n.get("sha256"),n.get("reason"),None if ok else x.get("error","differs"),int(ok)));print(" ",ok,n["path"],n.get("reason"),time.strftime("%d %H:%M:%S",time.localtime(n["writtenMs"]/1000)))
    d.commit()
