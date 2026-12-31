"""🕰️ Watches what g1-m03, g1-m08 and g1-m06 publish: every put whose text was written before 27 December, new or in place of another text. Each path's last event of the whole fleet stands in a small database that is built once and then follows the tails of the journals. When was a text written? From the machine's full listing, else (g1-m03 only) by the gate's `read`; g1-m08 and g1-m06 are never asked. A put rings (OVER-ANOTHER) when it replaces the text of ANOTHER machine and was not built on it (its base is another one or none), or brings back a text that this path had before. For g1-m08 and g1-m06 it also rings when a text goes out over another machine's that lay on the hub as unsent before (<m>-unsent.sqlite), whatever base it names. A machine that goes on with its own file never rings: the time a text was written says nothing against the time an earlier one was published. Writes old-pieces.tsv; ends (and rings) at the first OVER-ANOTHER that it did not print before. Puts nothing back.
Usage: python3 -u -B -I old-pieces-watch.py <start "30 05:00"> <hours>"""
import glob,json,os,sqlite3,subprocess,sys,time
C=os.path.dirname(os.path.abspath(__file__))+"/";L=os.path.expanduser("~/.local/share/semio/");O="/Users/Shared/semio-store/v1/origins/";W={"g1-m03","g1-m08","g1-m06"};OLD=time.mktime((2026,12,27,1,40,0,0,0,-1))*1000;cut=int(time.mktime(time.strptime("2026-12-"+sys.argv[1],"%Y-%m-%d %H:%M"))*1000);end=time.time()+float(sys.argv[2])*3600;T=C+"old-pieces.tsv"
clock=lambda x:time.strftime("%d %b %H:%M:%S",time.localtime(x/1000)) if x else "-";say=lambda *a:print(time.strftime("%T"),*a,flush=True);db=sqlite3.connect(L+"last-events.sqlite",timeout=120);db.executescript("create table if not exists last(path text primary key,hlc text,sha text,op text);create table if not exists tails(file text primary key,at integer);create table if not exists seen(hlc text primary key);")
WAITING={}
for m in("g1-m08","g1-m06"):
    f=L+m[3:]+"-unsent.sqlite";WAITING[m]={tuple(x) for x in sqlite3.connect(f"file:{f}?mode=ro",uri=True).execute("select path,sha256 from files")} if os.path.isfile(f) else set()
ns={};exec(open(L+"mesh_ask.py").read(),ns);M={m:json.load(open(f"{L}{m[3:]}-full.json"))["files"] if os.path.isfile(f"{L}{m[3:]}-full.json") else {} for m in W}
def events(first):
    out=[]
    for f in sorted(glob.glob(O+"*/segments/*.jsonl")):
        if "/._" in f:continue
        r=db.execute("select at from tails where file=?",(f,)).fetchone();at=r[0] if r else 0;n=os.path.getsize(f)
        if n<=at:continue
        with open(f,"rb") as h:h.seek(at);b=h.read(n-at)
        k=b.rfind(b"\n")+1
        for l in b[:k].splitlines():
            if b'"hlc"' not in l:continue
            try:e=json.loads(l)
            except ValueError:continue
            if "path" not in e:continue
            row=(e["hlc"],e["path"],e.get("sha256"),e.get("operation"),e.get("base"))
            if first and int(e["hlc"][:13])<cut:db.execute("insert into last values(?,?,?,?) on conflict(path) do update set hlc=excluded.hlc,sha=excluded.sha,op=excluded.op where excluded.hlc>last.hlc",(row[1],row[0],row[2],row[3]))
            else:out.append(row)
        db.execute("insert or replace into tails values(?,?)",(f,at+k))
    return sorted(out)
def written(m,p,event):
    x=M[m].get(p)
    if x and x[1]<=event+2000:return x[1],"listing"
    if m!="g1-m03":return None,"not known"
    t=A.get(p);return (t,"asked") if t and t<=event+2000 else (None,"written again since" if t else "no answer")
A={}
def ask(paths):
    A.clear();D={}
    for p in paths:D.setdefault(os.path.dirname(p),set()).add(os.path.basename(p))
    try:rows,_=ns["ask"]("g1-m03","listing",sorted(D),partly=True)
    except Exception:return
    for r in rows:
        for e in r.get("entries",[]):
            if e[0] in D.get(r["dir"],()):A[r["dir"]+"/"+e[0]]=e[3]
first=db.execute("select count(*) from tails").fetchone()[0]==0
if not os.path.isfile(T):open(T,"w",encoding="utf8").write("published\tmachine\toutcome\ttext written\tknown from\tthis text\tthe text before\tthat one published\tpath\n")
while time.time()<end:
    E=events(first);db.commit();n={};bad=[]
    if first:say("index of last events built")
    q={p for h,p,s,o,_ in E if o=="put" and h.split("-",2)[2]=="g1-m03" and not(M["g1-m03"].get(p) and M["g1-m03"][p][1]<=int(h[:13])+2000)}
    if q:ask(q)
    for h,p,s,o,base in E:
        m=h.split("-",2)[2];b=db.execute("select hlc,sha,op from last where path=?",(p,)).fetchone();ms=int(h[:13])
        if m in W and o=="put" and not db.execute("select 1 from seen where hlc=?",(h,)).fetchone() and not(b and b[1]==s and b[2]=="put"):
            t,how=written(m,p,ms);k=None
            if b and b[2]=="put":k="OVER-ANOTHER" if (p,s) in WAITING.get(m,()) and b[0].split("-",2)[2]!=m else "its own next text" if b[0].split("-",2)[2]==m else "OVER-ANOTHER" if base!=b[1] else "built on another's"
            elif t is None:k="new, time unknown"
            else:k="new" if not b else "after a deletion"
            n[k]=n.get(k,0)+1;db.execute("insert or ignore into seen values(?)",(h,))
            if k=="OVER-ANOTHER" or t is not None and t<OLD or k=="new, time unknown":
                row=(clock(ms),m,k,clock(t),how,(s or "")[:8],(b[1] or "deleted")[:8] if b else "-",clock(int(b[0][:13])) if b else "-",p);open(T,"a",encoding="utf8").write("\t".join(row)+"\n")
                if k=="OVER-ANOTHER":bad.append(row)
        db.execute("insert into last values(?,?,?,?) on conflict(path) do update set hlc=excluded.hlc,sha=excluded.sha,op=excluded.op where excluded.hlc>last.hlc",(p,h,s,o))
    db.commit()
    if first or n:say("events",len(E),n)
    for r in bad:say("OVER-ANOTHER",*r)
    if bad:sys.exit(0)
    first=False;time.sleep(20)
