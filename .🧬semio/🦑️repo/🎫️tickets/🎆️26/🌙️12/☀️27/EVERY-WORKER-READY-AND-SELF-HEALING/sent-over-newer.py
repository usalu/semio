"""🪃️ Notices when a Mac sends a text over one it did not know: a new journal row (put or delete) whose `base` is not the head before it, while that head came from another origin and holds another text. Reads the journals on the hub once whole, then every minute only what was added; asks no Mac. Each case goes to the log with both sums and times; RING, then the end, only when a text came with no base at all (the Mac took the file for new). `.git/` is left out. Usage: sent-over-newer.py <hours> <log> | since <"dd.mm.yyyy HH:MM"> | test"""
import glob,json,os,sys,tempfile,time
ORIGINS="/Users/Shared/semio-store/v1/origins/"
def take(at,origins=ORIGINS):
    """📥️ The rows added since the offsets in `at`, whole lines only, as (hlc, path, sum, base, origin)."""
    out=[]
    for f in sorted(glob.glob(origins+"*/segments/*.jsonl")):
        if os.path.basename(f).startswith("."):continue
        b=at.get(f,0)
        if os.path.getsize(f)<=b:continue
        with open(f,"rb") as h:h.seek(b);d=h.read()
        e=d.rfind(b"\n")+1;at[f]=b+e;o=f.split("/")[-3]
        for l in d[:e].split(b"\n"):
            try:x=json.loads(l)
            except ValueError:continue
            if "path" in x and not x["path"].startswith(".git/"):out.append((x["hlc"],x["path"],x.get("sha256"),x.get("base"),o))
    return sorted(out)
def judge(rows,heads,since=0):
    """⚖️ Folds the rows into `heads` in the order of time and gives the cases since a moment (ms)."""
    bad=[]
    for h,p,s,b,o in rows:
        k=heads.get(p)
        if k and h<k[0]:continue
        if k and k[2]!=o and k[1]!=s and b!=k[1] and not(k[1] is None and b is None) and int(h[:13])>=since:bad.append((h,o,p,s,b,k))
        heads[p]=(h,s,o)
    return bad
def told(c):
    """🗣️ One case as a line."""
    h,o,p,s,b,k=c;t=lambda x:time.strftime("%d. %T",time.localtime(int(x[:13])/1000));return f"{t(h)} {o} sent {str(s)[:8]} base {str(b)[:8]} over {k[2]} {t(k[0])} {str(k[1])[:8]} | {p}"
def test():
    """🧪️ A case, its harmless neighbours, a half line, a deleted head."""
    with tempfile.TemporaryDirectory() as t:
        def put(o,rows,tail=""):
            os.makedirs(f"{t}/{o}/segments",exist_ok=True)
            with open(f"{t}/{o}/segments/1.jsonl","a") as h:h.write("".join(json.dumps(dict(zip(("hlc","path","sha256","base"),r)))+"\n" for r in rows)+tail)
        n=lambda i:f"{1000000000000+i}-0";at={};H={}
        put("a",[(n(1),"p","1",None),(n(5),"q","1",None),(n(6),"g",None,"0"),(n(7),".git/x","1",None)]);put("b",[(n(2),"p","2","1"),(n(8),"g","3",None)],'{"hlc"')
        assert judge(take(at,t+"/"),H)==[];put("a",[(n(9),"p","3",None),(n(10),"q","2",None)]);b=judge(take(at,t+"/"),H);assert [(c[1],c[2]) for c in b]==[("a","p")] and "over b" in told(b[0]) and take(at,t+"/")==[]
    print("all good")
if __name__=="__main__":
    a=sys.argv[1:];at={};H={}
    if a==["test"]:test();sys.exit(0)
    if a[0]=="since":
        for c in judge(take(at),H,time.mktime(time.strptime(a[1],"%d.%m.%Y %H:%M"))*1000):print(told(c))
        sys.exit(0)
    judge(take(at),H);end=time.time()+float(a[0])*3600
    def say(*x):
        with open(a[1],"a") as h:print(time.strftime("%d. %T"),*x,file=h)
        print(time.strftime("%d. %T"),*x,flush=True)
    say("watching",len(H),"paths")
    while time.time()<end:
        time.sleep(60);b=judge(take(at),H)
        for c in b:say("RING" if c[4] is None else "older base:",told(c))
        if any(c[4] is None for c in b):sys.exit(0)
    say("time is over")
