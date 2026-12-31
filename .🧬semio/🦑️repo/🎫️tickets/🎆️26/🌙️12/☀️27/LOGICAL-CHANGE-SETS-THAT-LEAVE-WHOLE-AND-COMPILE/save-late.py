"""🧷 Saves what a machine wrote after the hub's copy of its unsent work: every path the comparison (m22-fresh.log, block "NOT IN THE COPY") names is read there, checked by its sha256 and put into <m>-lost.sqlite, table `late`. Reads the machine only.
Usage: python3 -I save-late.py <m22> <comparison log>"""
import base64,hashlib,os,re,sqlite3,sys,time,zlib
m=sys.argv[1];d=sqlite3.connect(os.path.expanduser("~/.local/share/semio/")+m+"-lost.sqlite",timeout=300);ns={};exec(open(os.path.expanduser("~/.local/share/semio/mesh_ask.py"),encoding="utf8").read(),ns)
d.executescript("create table if not exists texts(sha256 text primary key,z blob);create table if not exists late(path text,sha256 text,bytes integer,mtime_ms integer,primary key(path,sha256));")
P=[];on=False
for l in open(sys.argv[2],encoding="utf8"):
    if "NOT IN THE COPY" in l:on=True;continue
    x=re.match(r"\s+(\d+) \d\d \d\d:\d\d (.+)$",l)
    if on and x:P.append(x[2])
    elif on:break
rows,left=ns["ask"](m,"read",P,size=15,partly=True);ok=0
for r in rows:
    if not r.get("base64"):left.append(r["path"]);continue
    b=base64.b64decode(r["base64"]);s=hashlib.sha256(b).hexdigest();assert s==r["sha256"],r["path"]
    d.execute("insert or ignore into texts values(?,?)",(s,zlib.compress(b,6)));d.execute("insert or ignore into late values(?,?,?,?)",(r["path"],s,len(b),int(r["mtimeMs"])));ok+=1
d.commit();print(time.strftime("%T"),ok,"of",len(P),"saved; without answer:",left)
