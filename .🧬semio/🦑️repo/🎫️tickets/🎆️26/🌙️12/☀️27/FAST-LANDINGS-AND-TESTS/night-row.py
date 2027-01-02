#!/usr/bin/env python3
"""🚞️ night-row.py <row.json> | --dry <row.json> | test: brings approved stages to live one after the other, as the coordinating session wants it for 2 January 2027 ("one set, two minutes' look, the next"). Since 03:53 it need not wait for the end of change-sets' trial, but waits itself before each stage while the hub has less than 4 GB available or its memory pressure is not normal, or under 26 GiB of disk are free (coordinating session). The row is read anew before every step: a list of {"stage","sum","look":"new"|"full","opens","needs":[stages that have to be live as judged],"proof": what shows that it compiles, or its types}. For each: would-promote (full look, and only when it may change a `repo` tool; coordinating session, 2 January, 05:33), the last look, which alone may lift the hold, then it waits up to ten minutes until live holds the stage, lets the next stage begin its look at once but lift only two minutes after that (LIFT_NOT_BEFORE), and goes on once the small Macs' wait for the store is below the pause. It never lands and never lifts by itself. A row whose number `again` has changed gets another look. A stage that stays held is passed over with its reason, and with it whatever needs it. Ends at once when a lifted stage does not reach live, when `night-row.stop` lies in 🗑️generated, or at 7:40, since the guard goes at 8:00.
@see clear-for-landing.sh, clear-new-files.py, hub-calm.py"""
import hashlib,json,os,re,subprocess,sys,time
T=os.path.dirname(os.path.abspath(__file__));G=T+"/🗑️generated/";S=os.path.expanduser("~/.local/share/semio/");L=os.path.expanduser("~/Documents/semio/");END=os.environ.get("ROW_END","2027-01-02 07:40")
sha=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest() if os.path.isfile(p) else None
def packed():
    """📦️ Every file of the packed `repo` tools."""
    import glob;out=set()
    for x in glob.glob(L+".🧬semio/🦑️repo/⚡️cache/implementation/*/current.json"):
        try:out|={r["path"] for r in json.load(open(os.path.dirname(x)+"/"+json.load(open(x))["digest"]+".json",encoding="utf8"))["files"]}
        except(OSError,ValueError,KeyError):pass
    return out
def tools(paths,held):
    """🧰️ Whether a stage may change a `repo` tool, so that would-promote has to judge it: a packed file, anything below repo or the process module, or when the packed files cannot be read."""
    return not held or any(p in held or "/🦑️repo/" in p or "/🏃️process/" in p for p in paths)
def live(stage):
    """🟢️ Whether live holds the stage; a stage whose folder is gone (laid anew under another name) is not live and never ends the row."""
    if not os.path.isfile(S+stage+"/stage.json"):return False
    d=json.load(open(S+stage+"/stage.json",encoding="utf8"));gone=set(d.get("deletes") or []);return all(sha(L+p)==(None if p in gone else sha(S+stage+"/tree/"+p)) for p in d["bases"])
def wrong(r):
    """🧾️ What a row lacks."""
    return [k for k,ok in(("sum",re.fullmatch(r"[0-9a-f]{64}",str(r.get("sum")))),("look",r.get("look") in("new","full")),("opens",len(str(r.get("opens") or ""))>=30),("proof",str(r.get("proof") or "").strip()),("stage",str(r.get("stage") or "").endswith("-stage"))) if not ok]
def turn(rows,done,islive):
    """🔢️ The first row not done whose needs are live; the ones that cannot go because a needed one was passed over."""
    out=[r["stage"] for r in rows if r["stage"] not in done and any(n in done and not islive(n) for n in r.get("needs",[]))];return next((r for r in rows if r["stage"] not in done and r["stage"] not in out and all(islive(n) for n in r.get("needs",[]))),None),out
def run(*a,**k):return subprocess.run(list(a),capture_output=True,text=True,**k)
def tool(n,*w):return run(sys.executable,"-I",T+"/"+n,*w)
def over():return time.strftime("%F %H:%M")>=END or os.path.exists(G+"night-row.stop")
def available(vm):
    """🧠️ GB that a new process can have without paging out a program: free, speculative, purgeable and file-backed pages of `vm_stat`."""
    size=int(re.search(r"page size of (\d+)",vm)[1]);n=lambda k:int(re.search(re.escape(k)+r":\s+(\d+)",vm)[1]);return (n("Pages free")+n("Pages speculative")+n("Pages purgeable")+n("File-backed pages"))*size/1e9
def tight(gb=4.0):
    """🚥️ Why nothing may begin now by the hub's memory, or None."""
    p=run("sysctl","-n","kern.memorystatus_vm_pressure_level").stdout.strip();a=available(run("vm_stat").stdout);import shutil;free=shutil.disk_usage("/System/Volumes/Data").free/(1<<30);return f"{a:.1f} GB available, pressure level {p}, {free:.0f} GiB of disk free" if p!="1" or a<gb or free<26 else None
say=lambda *w:print(time.strftime("%T"),*w,flush=True)
def look(r):
    """🔎️ would-promote where it is needed, and the last look. Gives whether the hold was lifted, and why not."""
    if r["look"]=="new":x=tool("clear-new-files.py",r["stage"]+"="+r["sum"])
    else:
        at=time.strftime("%T")
        if tools(json.load(open(S+r["stage"]+"/stage.json",encoding="utf8"))["bases"],packed()):
            had=judged(r)
            if had:at=had;say("would-promote of",had,"counts for",r["stage"]);return clear(r,at)
            p=run("/bin/zsh",T+"/promote-row.sh",r["stage"]);say("would-promote",r["stage"],"| exit",p.returncode)
            if p.returncode:return False,p.stdout[-600:]
        return clear(r,at)
    return told(r,x)
def clear(r,at):return told(r,run("/bin/zsh",T+"/clear-for-landing.sh",r["stage"],r["sum"],at,r["opens"]))
def judged(r,now=None):
    """🎓️ The start of a would-promote of this very sum that ran ahead (promote-ahead.sh) and is at most 40 minutes old, or None. The last look names every tool file that is younger than it, as always."""
    try:a=json.load(open(G+"ahead-"+r["stage"]+".json",encoding="utf8"))
    except(OSError,ValueError):return None
    return time.strftime("%T",time.localtime(a["at"])) if a.get("sum")==r["sum"] and a.get("exit")==0 and 0<=(now or time.time())-a["at"]<=2400 else None
def told(r,x):
    open(G+"row-"+r["stage"]+".log","w",encoding="utf8").write(x.stdout+x.stderr);return x.returncode==0 and "HOLD LIFTED" in x.stdout," / ".join(l[:260] for l in x.stdout.split("\n") if re.match(r"STILL HELD|OWN TEXT,|NEW ON BOTH|NO ANSWER|EXPOSED",l))[:900] or x.stderr[-300:]
def test():
    global G;keep=G;import tempfile
    with tempfile.TemporaryDirectory() as d:
        G=d+"/";w=lambda **k:json.dump({"sum":"s","exit":0,"at":1e6,**k},open(G+"ahead-a-stage.json","w"));r={"stage":"a-stage","sum":"s"};assert judged(r,1e6) is None;w();assert judged(r,1e6+2000)==time.strftime("%T",time.localtime(1e6)) and judged(r,1e6+2500) is None and judged({**r,"sum":"t"},1e6+10) is None;w(exit=1);assert judged(r,1e6+10) is None
    G=keep
    a,b,c=({"stage":n+"-stage","needs":k} for n,k in(("a",[]),("b",["a-stage"]),("c",[])));no=lambda n:False;yes=lambda n:True
    assert turn([a,b,c],set(),no)[0] is a and turn([a,b,c],{"a-stage"},no)==(c,["b-stage"]) and turn([a,b,c],{"a-stage"},yes)==(b,[]) and turn([b],set(),no)==(None,[]) and turn([],set(),no)==(None,[])
    g={"stage":"a-stage","sum":"1"*64,"look":"new","opens":"x"*30,"proof":"types"};assert tools(["a"],set()) and tools(["a"],{"a"}) and tools(["🧰️framework/🛍️products/🦑️repo/x"],{"b"}) and not tools(["✏️s/x.rs"],{"b"});v="(page size of 16384 bytes)\nPages free: 100000.\nPages speculative: 10000.\nPages purgeable: 5000.\nFile-backed pages: 200000.\n";assert round(available(v),2)==5.16;assert wrong(g)==[] and wrong({**g,"proof":" ","sum":"1"*16,"look":"quick"})==["sum","look","proof"];print("all good")
def main(f,dry):
    done=set();tried={};through=False
    while True:
        rows=json.load(open(f,encoding="utf8"));bad={r.get("stage"):wrong(r) for r in rows if wrong(r)}
        if bad:say("THE ROW IS NOT WHOLE",bad);return 2
        if dry:
            for r in rows:x=tool("stage-sum.py",r["stage"]).stdout.split(" ")[0];print("ok  " if x==r["sum"] else "OTHER SUM",r["look"],r["stage"],"| needs",*r.get("needs",["nothing"]),"| live" if live(r["stage"]) else "|",tool("who-stands-for-it.py",r["stage"]).returncode and "NOT APPROVED" or "")
            return 0
        for r in rows:
            if r["stage"] not in done and live(r["stage"]):done.add(r["stage"])
        done-={r["stage"] for r in rows if r["stage"] in tried and tried[r["stage"]]!=r.get("again",0) and not live(r["stage"])}
        r,out=turn(rows,done,live)
        if r is None:
            if not through:say("the row is through | passed over for a needed one:",*(out or ["nobody"]))
            through=True
            if not os.environ.get("ROW_STAY") or over():return 0
            time.sleep(5);continue
        through=False
        if over():say("STOPPED before",r["stage"],"(time or stop file)");return 3
        w=tight()
        if w:say("waits for memory:",w)
        while w and not over():time.sleep(20);w=tight()
        if over():continue
        done.add(r["stage"]);tried[r["stage"]]=r.get("again",0);began=time.time();good,why=look(r)
        if not good:say("STAYS HELD",r["stage"],"|",why);continue
        say("LIFTED",r["stage"],r["sum"],f"| look {time.time()-began:.0f} s");t=time.time()
        while not live(r["stage"]) and time.time()-t<600:time.sleep(5)
        if not live(r["stage"]):say("NOT LIVE ten minutes after the lift:",r["stage"]);return 1
        say("LIVE",r["stage"],f"| landing {time.time()-t:.0f} s");os.environ["LIFT_NOT_BEFORE"]=str(int(time.time()+120))
        while tool("hub-calm.py","over").returncode==0:
            if over():say("STOPPED, the Macs wait too long for the store");return 3
            time.sleep(60)
        say("the hub:",tool("hub-calm.py","store").stdout.strip()[:160])
if __name__=="__main__":sys.exit(test() if sys.argv[1:]==["test"] else main(sys.argv[-1],"--dry" in sys.argv) if len(sys.argv)>1 else __doc__)
