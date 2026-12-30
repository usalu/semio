"""🧺️ Copies everything a machine's sync set aside (`lost`) to the hub, through the gate's read-only verb: first the list of all rounds, newest replaced night first, then their bytes, checked against the round's own checksum, into <m>-lost.sqlite; then the older entries that are no rounds. Goes on where it stopped. Reads the machine only.
Usage: python3 -I save-lost.py <m03> [first since, "27 02:00"]"""
import base64,hashlib,json,os,sqlite3,subprocess,sys,time,zlib
m=sys.argv[1];L=os.path.expanduser("~/.local/share/semio/");first=time.mktime(time.strptime("2026-12-"+(sys.argv[2] if len(sys.argv)>2 else "27 02:00"),"%Y-%m-%d %H:%M"))*1000;db=sqlite3.connect(L+m+"-lost.sqlite",timeout=300);say=lambda *a:print(time.strftime("%T"),m,*a,flush=True)
db.executescript("create table if not exists rounds(round text primary key,path text,event_ms integer,written_ms integer,bytes integer,sha256 text,reason text,error text,saved integer default 0);create table if not exists texts(sha256 text primary key,z blob);create table if not exists entries(entry text,path text,bytes integer,written_ms integer,sha256 text,error text,primary key(entry,path));")
def ask(q):
    for turn in range(8):
        try:
            o=subprocess.run(["repo","fleet","mesh","call","g1-"+m,"lost","--input=-","--json","--language=en"],input=json.dumps(q,ensure_ascii=False).encode(),capture_output=True,timeout=240,cwd="/Users/ueli/Documents/semio",env={**os.environ,"SEMIO_REPO_SELF_REINSTALL":"off","GIT_CONFIG_COUNT":"1","GIT_CONFIG_KEY_0":"core.fsmonitor","GIT_CONFIG_VALUE_0":"false"}).stdout.decode("utf8","replace");return json.JSONDecoder().raw_decode(o[o.index('{"'):])[0]["result"]
        except(ValueError,KeyError,subprocess.TimeoutExpired):time.sleep(20)
    raise SystemExit("no answer to "+q["op"])
after=""
while True:
    r=ask({"op":"list","sinceMs":0,"after":after,"limit":100000})
    for x in r["rows"]:db.execute("insert or ignore into rounds(round,path,event_ms,written_ms,bytes,sha256,reason,error) values(?,?,?,?,?,?,?,?)",(x["round"],x.get("path"),x["eventMs"],x.get("writtenMs"),x.get("bytes"),x.get("sha256"),x.get("reason"),x.get("error")))
    db.commit();say("listed",db.execute("select count(*) from rounds").fetchone()[0],"refused",r.get("refused"))
    if not r.get("next"):break
    after=r["next"]
say("rounds",*db.execute("select count(*),sum(bytes)/1000000,sum(written_ms between ? and ?),count(error) from rounds",(first,first+1800000)).fetchone(),"(all, MB, of that night's half hour, with an error)")
todo=[x for x,in db.execute("select round from rounds where saved=0 and error is null order by not(written_ms between ? and ?),written_ms desc",(first,first+3600000))];size=60;done=0
while todo:
    part,todo=todo[:size],todo[size:];r=ask({"op":"read","rounds":part});rest=r.get("rest") or [];got=0
    for x in r["rows"]:
        if "base64" not in x:db.execute("update rounds set error=? where round=?",(x.get("error","no bytes"),x["round"]));continue
        b=base64.b64decode(x["base64"]);s=hashlib.sha256(b).hexdigest();db.execute("insert or ignore into texts values(?,?)",(s,zlib.compress(b,6)));db.execute("update rounds set saved=1,sha256=? where round=?",(s,x["round"]));got+=1
    db.commit();done+=got;todo=rest+todo
    if done%300<size:say("saved",done,"to go",len(todo))
    if not got and len(rest)>=len(part):raise SystemExit("nothing came")
say("ROUNDS END saved",*db.execute("select sum(saved),count(error) from rounds").fetchone());after=""
while True:
    r=ask({"op":"entries","sinceMs":0,"after":after,"limit":100000})
    for x in r["rows"]:db.execute("insert or ignore into entries values(?,?,?,?,?,?)",(x["entry"],"",x.get("bytes"),x.get("writtenMs"),None,x["kind"]))
    if not r.get("next"):break
    after=r["next"]
db.commit();say("END older entries",db.execute("select count(*) from entries").fetchone()[0])
