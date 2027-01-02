"""📓️ Rings when the newest journal of a Mac cannot be read: every five minutes it reads, on the hub, the newest file of `v1/origins/<mac>/segments/` to its end and checks that each line is a whole JSON object with `hlc`. An unfinished last line is no fault while the file is the newest; once the Mac has begun another file, the old one is read once more without that excuse. No round while the store answers slower than 250 ms. RING, then the end, after two faulty rounds in a row, naming Mac, file and line. Reads only. It does not find a journal that only one Mac cannot read. Usage: journal-bell.py <hours> <log> | once | test"""
import glob,json,os,subprocess,sys,tempfile,time
ORIGINS="/Users/Shared/semio-store/v1/origins/"
CALM=glob.glob(os.path.join(os.path.dirname(os.path.abspath(__file__)),"..","*","hub-calm.py"))
def fault(path,newest=True):
    """🔍️ What is wrong with one journal file, or None."""
    try:
        with open(path,"rb") as h:data=h.read()
    except OSError as e:return f"{type(e).__name__} {e.errno}"
    lines=data.split(b"\n");tail=lines.pop()
    if tail and not newest:lines.append(tail)
    for n,l in enumerate(lines,1):
        try:
            if "hlc" in json.loads(l):continue
            return f"line {n} has no hlc"
        except (ValueError,TypeError):return f"line {n} of {len(lines)} is no whole JSON ({len(l)} bytes)"
    return None
def newest(mac,origins=ORIGINS):
    """🆕️ The newest journal file of one Mac by its number."""
    f=sorted(x for x in glob.glob(f"{origins}{mac}/segments/*.jsonl") if not os.path.basename(x).startswith("."));return f[-1] if f else None
def round_(seen,origins=ORIGINS):
    """🔁️ One round over all Macs: {(mac, file): fault}; `seen` keeps the newest file of the round before, and of a file left behind until it is whole."""
    bad={};read=0
    for d in sorted(glob.glob(origins+"g1-*")):
        m=os.path.basename(d);f=newest(m,origins)
        if not f:continue
        now=[(f,True)]+[(x,False) for x in seen.get(m,[]) if x!=f];left=[f]
        for p,top in now:
            if not os.path.exists(p):continue
            read+=1;w=fault(p,top)
            if w:bad[m,os.path.basename(p)]=w
            if w and not top:left.append(p)
        seen[m]=left
    return bad,read
def store():
    """🐢️ The store's answer in ms, or None when it cannot be told."""
    try:
        v=subprocess.run([sys.executable,"-B",CALM[0],"store"],capture_output=True,text=True,timeout=60).stdout.split();return next(float(x) for x in v if x.replace(".","",1).isdigit())
    except Exception:return None
def test():
    """🧪️ Whole, half, broken, left behind."""
    with tempfile.TemporaryDirectory() as t:
        o=t+"/";s=o+"g1-m97/segments/";os.makedirs(s);w=lambda n,b:open(s+n,"wb").write(b);row=b'{"hlc":"1","path":"a"}\n';seen={}
        w("001.jsonl",row*3);w("._001.jsonl",b"\0");assert round_(seen,o)==({},1)
        w("001.jsonl",row*3+b'{"hlc":"2"');assert round_(seen,o)==({},1)
        w("002.jsonl",row);assert list(round_(seen,o)[0])==[("g1-m97","001.jsonl")] and list(round_(seen,o)[0])==[("g1-m97","001.jsonl")]
        w("001.jsonl",row*4);assert round_(seen,o)==({},2) and round_(seen,o)==({},1)
        w("002.jsonl",row+b"{broken}\n"+row);b,_=round_(seen,o);assert b["g1-m97","002.jsonl"].startswith("line 2 of 3")
        w("002.jsonl",row+b"\0"*9+b"\n");assert round_(seen,o)[0];w("002.jsonl",b"[]\n");assert "no hlc" in round_(seen,o)[0]["g1-m97","002.jsonl"]
        w("002.jsonl",row);os.chmod(s+"002.jsonl",0);assert "PermissionError" in round_(seen,o)[0]["g1-m97","002.jsonl"]
    print("all good")
if __name__=="__main__":
    a=sys.argv[1:]
    if a==["test"]:test();sys.exit(0)
    if a==["once"]:
        t=time.time();b,n=round_({});print(time.strftime("%T"),"store ms",store(),"files",n,"faults",b or "none",f"{time.time()-t:.1f} s");sys.exit(0)
    end=time.time()+float(a[0])*3600;seen={};before={};quiet=0
    def say(*x):
        with open(a[1],"a") as h:print(time.strftime("%d. %T"),*x,file=h)
        print(time.strftime("%d. %T"),*x,flush=True)
    say("watching the newest journals")
    while time.time()<end:
        ms=store()
        if ms is None or ms>250:
            quiet+=1
            if quiet%12==1:say("no round, the store answers in",ms,"ms")
            time.sleep(300);continue
        quiet=0;bad,n=round_(seen);twice={k:v for k,v in bad.items() if k in before}
        for k,v in bad.items():
            if k not in before:say("first time:",*k,v)
        if twice:
            for k,v in twice.items():say("RING unreadable twice:",*k,v)
            sys.exit(0)
        before=bad;time.sleep(300)
    say("time is over, no ring")
