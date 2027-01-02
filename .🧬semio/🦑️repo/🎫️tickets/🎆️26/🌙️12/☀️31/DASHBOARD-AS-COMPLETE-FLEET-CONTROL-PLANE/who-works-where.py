"""👥️ Tells a Mac that begins to write in a folder where another Mac wrote or claimed something in the last two hours. Reads paths, times and claim names from the fleet store, never a content; stops nobody. Whoever built on the other's text of the same file is not told. One note per Mac, other Mac and hour, at most 20 an hour in all.
Usage, from the root of the checkout: who-works-where.py --test | --replay <hours> | --watch <hours> [--send]. Journal: ~/.local/share/semio/who-works-where/rang.jsonl. Ends early when the file `stop` lies beside it."""
import collections,hashlib,json,os,subprocess,sys,tempfile,time
STORE="/Users/Shared/semio-store/v1/origins";HOME=os.path.expanduser("~/.local/share/semio/who-works-where");WINDOW=2*3600e3;CAP=20;HUB="g1-server"
NOTICE=os.path.relpath(os.path.join(os.path.dirname(os.path.abspath(__file__)),"../../☀️27/EVERY-WORKER-READY-AND-SELF-HEALING/agent-notice.ts"))
def wanted(p):return not p.startswith(".🧬semio/") and not p.endswith(".lock") and p!="Cargo.toml" and "/" in p
folder=lambda p:p.rstrip("/") if p.endswith("/") else p.rsplit("/",1)[0]
class Store:
    """🗃️ New journal lines and claims since the last look."""
    def __init__(s,root,since):s.root,s.since,s.at,s.claims=root,since,{},{}
    def origins(s):return sorted(x for x in os.listdir(s.root) if x.startswith("g1-") and x!=HUB)
    def names(s,d):
        try:return sorted(x for x in os.listdir(d) if not x.startswith("."))
        except OSError:return []
    def new(s):
        out=[]
        for m in s.origins():
            d=f"{s.root}/{m}/segments"
            for f in s.names(d):
                p=f"{d}/{f}"
                try:size,at=os.stat(p).st_size,os.stat(p).st_mtime*1000
                except OSError:continue
                start=s.at.get(p,0)
                if at<s.since or size<=start:continue
                with open(p,"rb") as h:h.seek(start);body=h.read(size-start)
                whole=body.rfind(b"\n")+1;s.at[p]=start+whole
                for line in body[:whole].splitlines():
                    try:e=json.loads(line);t=int(e["hlc"].split("-")[0])
                    except (ValueError,KeyError,TypeError):continue
                    if t>=s.since and e.get("operation")=="put" and wanted(e.get("path","")):out.append((t,m,"wrote",e["path"],e.get("sha256"),None,e.get("base")))
            d=f"{s.root}/{m}/claims";seen=s.claims.get(m,str(int(s.since)))
            for f in s.names(d):
                if f<=seen:continue
                s.claims[m]=max(s.claims.get(m,""),f)
                try:e=json.load(open(f"{d}/{f}",encoding="utf8"))
                except (ValueError,OSError):continue
                if wanted(e.get("path","")):out.append((int(e.get("atMs",0)),m,e.get("kind"),e["path"],None,str(e.get("agent")),None))
        return sorted(out,key=lambda row:row[:2])
class Rings:
    """🔔️ Who was where last, and whom to tell."""
    def __init__(s):s.last=collections.defaultdict(dict);s.text={};s.by=collections.defaultdict(set);s.said=set();s.hour=collections.Counter()
    def take(s,t,m,kind,path,sha,agent,base=None):
        k=folder(path);here=s.last[k]
        if kind in("released","fixed"):
            if here.get(m,(0,"","",""))[1]=="claimed":here.pop(m)
            return []
        same=sha is not None and s.text.get(path)==sha
        if sha is not None:s.text[path]=sha;s.by[(path,m)].add(sha)
        if same or kind not in("wrote","claimed"):return []
        before=here.get(m);here[m]=(t,kind,path,agent or (before[3] if before else None))
        if before and t-before[0]<=WINDOW:return []
        return [dict(atMs=t,to=m,path=path,folder=k,other=o,otherAtMs=u,otherKind=w,otherPath=p,otherAgent=a,sameFile=p==path,built=p==path and base in s.by[(path,o)]) for o,(u,w,p,a) in sorted(here.items()) if o!=m and 0<=t-u<=WINDOW]
    def due(s,row):
        if row["built"]:return False
        h=int(row["atMs"]//3600e3);key=(row["to"],row["other"],h)
        if key in s.said or s.hour[h]>=CAP:return False
        s.said.add(key);s.hour[h]+=1;return True
def texts(r):
    n=max(1,round((r["atMs"]-r["otherAtMs"])/60e3));who=f" ({r['otherAgent']})" if r["otherAgent"] else ""
    en=f"{r['other']}{who} {'claimed' if r['otherKind']=='claimed' else 'changed'} something in a folder {n} min before you wrote there: {r['folder']}. Theirs: {r['otherPath']}. Yours: {r['path']}. If you are at the same thing, read their text first or take another part. This is information, nothing is stopped."
    de=f"{r['other']}{who} hat {n} Min. vor Ihnen in einem Ordner etwas {'beansprucht' if r['otherKind']=='claimed' else 'geändert'}, in dem Sie jetzt schreiben: {r['folder']}. Dort: {r['otherPath']}. Bei Ihnen: {r['path']}. Wenn es dieselbe Sache ist, zuerst den anderen Text lesen oder einen anderen Teil nehmen. Nur eine Auskunft, nichts wird angehalten."
    return en,de
def send(r):
    en,de=texts(r);key=hashlib.sha256(f"who-works-where {r['to']} {r['other']} {int(r['atMs']//3600e3)}".encode()).hexdigest()[:16]
    try:a=subprocess.run(["nice","-n","19","repo","./"+NOTICE,"send","--language=en",f"--notice={key}",f"--to={r['to']}",f"--en={en}",f"--de={de}","--json"],capture_output=True,text=True,timeout=120,env={**os.environ,"BUN_RUNTIME_TRANSPILER_CACHE_PATH":"0"})
    except (OSError,subprocess.TimeoutExpired) as e:return {"state":"failed","why":str(e)[:200]}
    try:return json.loads(a.stdout.strip().splitlines()[-1])
    except (ValueError,IndexError):return {"state":"failed","exit":a.returncode,"why":(a.stderr or a.stdout)[-200:]}
def rows(store,rings,young):
    for e in store.new():
        for r in rings.take(*e):
            if r["atMs"]>=young:yield r
def watch(hours,sending):
    os.makedirs(HOME,exist_ok=True);begin=time.time();store,rings=Store(STORE,begin*1000-WINDOW),Rings()
    while time.time()-begin<hours*3600 and not os.path.exists(HOME+"/stop"):
        for r in rows(store,rings,max(begin*1000,time.time()*1000-3600e3)):
            r["note"]=send(r) if sending and rings.due(r) else {"state":"not-sent"}
            with open(HOME+"/rang.jsonl","a",encoding="utf8") as f:f.write(json.dumps(r,ensure_ascii=False)+"\n")
        time.sleep(60)
def test():
    with tempfile.TemporaryDirectory() as d:
        T=int(time.time()*1000)-3*3600_000;M=60_000
        def put(m,t,p,sha,base=None,seg="1"):
            os.makedirs(f"{d}/{m}/segments",exist_ok=True);open(f"{d}/{m}/segments/{seg}.jsonl","a").write(json.dumps({"hlc":f"{T+t*M}-000000-{m}","operation":"put","path":p,"sha256":sha,"base":base})+"\n")
        def claim(m,t,kind,p,agent):
            os.makedirs(f"{d}/{m}/claims",exist_ok=True);json.dump({"agent":agent,"atMs":T+t*M,"kind":kind,"path":p},open(f"{d}/{m}/claims/{T+t*M}-{agent}-{kind}-{len(p)}.json","w"))
        put("g1-a",0,"x/one.ts","1");put("g1-b",38,"x/two.ts","2");put("g1-b",50,"x/two.ts","3")
        put("g1-a",0,"far/one.ts","1");put("g1-b",121,"far/two.ts","2")
        put("g1-a",5,"same/f.ts","s");put("g1-b",6,"same/f.ts","s")
        put("g1-a",5,"next/f.ts","n1");put("g1-b",7,"next/f.ts","n2","n1");put("g1-a",5,"both/f.ts","p1");put("g1-b",8,"both/f.ts","p2","p0")
        put("g1-server",1,"hub/f.ts","1");put("g1-b",2,"hub/g.ts","2")
        put("g1-a",1,".🧬semio/t/n.md","1");put("g1-b",2,".🧬semio/t/m.md","2")
        claim("g1-a",10,"claimed","c/part/","ana");claim("g1-b",20,"claimed","c/part/f.ts","ben")
        claim("g1-a",10,"claimed","gone/","ana");claim("g1-a",11,"fixed","gone/","ana");put("g1-b",20,"gone/f.ts","1")
        store,rings=Store(d,T-M),Rings();got=list(rows(store,rings,0))
        assert [(r["to"],r["other"],r["folder"],r["otherAgent"],r["built"]) for r in got]==[("g1-b","g1-a","next",None,True),("g1-b","g1-a","both",None,False),("g1-b","g1-a","c/part","ana",False),("g1-b","g1-a","x",None,False)],got
        assert list(rows(store,rings,0))==[]
        open(f"{d}/g1-a/segments/1.jsonl","a").write("{half");assert list(rows(store,rings,0))==[]
        told=[rings.due(r) for r in got];assert told[:2]==[False,True] and told.count(True)==len({int(r["atMs"]//3600e3) for r in got}) and not rings.due(got[1])
        en,de=texts(got[3]);assert "38 min" in en and "38 Min." in de and "x/one.ts" in en and "x/one.ts" in de and len(en+de)<8192
        rings.hour[int(got[1]["atMs"]//3600e3)]=CAP;assert not rings.due({**got[1],"other":"g1-z"})
    print("all agree")
if __name__=="__main__":
    a=sys.argv[1:]
    if a==["--test"]:test()
    elif a[0]=="--replay":
        now=time.time()*1000;store,rings=Store(STORE,now-float(a[1])*3600e3-WINDOW),Rings()
        for r in rows(store,rings,now-float(a[1])*3600e3):print(json.dumps({**r,"due":rings.due(r)},ensure_ascii=False))
    else:watch(float(a[1]),"--send" in a)
