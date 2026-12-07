"""🔐️ Shared precheck: at most PRECHECK_PARALLEL (3) computations at a time, identical requests deduplicated by a per-key lock, result reused by every caller with the same queue text and arguments for 120 s; the work itself is conflicts_core.py. usage as before: conflicts.py QUEUE [N] [TRAINLOG]"""
import fcntl,hashlib,io,os,runpy,sys,time,contextlib
here=os.path.dirname(os.path.abspath(__file__));cache=os.path.join(here,"..","..","🗑️generated","precheck-cache");os.makedirs(cache,exist_ok=True)
def stamps(q):
    out=[]
    for l in open(q,encoding="utf8",errors="replace"):
        f=l.split()
        if len(f)<2:continue
        for n in("stage.json","base","tree"):
            try:out.append(str(os.stat(os.path.join(f[1],n)).st_mtime_ns))
            except OSError:out.append("-")
    return ",".join(out)
if "--tip" in sys.argv or "--proof-stage" in sys.argv:runpy.run_path(os.path.join(here,"conflicts_core.py"),run_name="__main__");sys.exit(0)
key=hashlib.sha256((open(sys.argv[1],"rb").read().decode(errors="replace")+"\0"+stamps(sys.argv[1])+"\0"+"\0".join(sys.argv[2:])+"\0"+os.environ.get("PRECHECK_ROOT","")+"\0"+os.environ.get("PRECHECK_ORDER","")).encode()).hexdigest()[:24]
out=os.path.join(cache,key+".out");err=os.path.join(cache,key+".err");ttl=float(os.environ.get("PRECHECK_TTL","120"))
fresh=lambda:os.path.exists(out) and time.time()-os.path.getmtime(out)<ttl
def slot():
    while True:
        for i in range(int(os.environ.get("PRECHECK_PARALLEL","3"))):
            f=open(os.path.join(cache,"slot%d"%i),"w")
            try:fcntl.flock(f,fcntl.LOCK_EX|fcntl.LOCK_NB);return f
            except OSError:f.close()
        time.sleep(1)
with open(os.path.join(cache,key+".lock"),"w") as lk:
    fcntl.flock(lk,fcntl.LOCK_EX)
    if not fresh():
        sl=slot()
        o,e=io.StringIO(),io.StringIO()
        with contextlib.redirect_stdout(o),contextlib.redirect_stderr(e):runpy.run_path(os.path.join(here,"conflicts_core.py"),run_name="__main__")
        for p,s in((out,o),(err,e)):open(p+".tmp","w").write(s.getvalue());os.replace(p+".tmp",p)
    res=(open(out).read(),open(err).read())
for f in os.listdir(cache):
    k,_,x=f.partition(".")
    if x not in("out","err") or k==key:continue
    try:
        with open(os.path.join(cache,k+".lock"),"a") as kl:
            fcntl.flock(kl,fcntl.LOCK_EX|fcntl.LOCK_NB)
            p=os.path.join(cache,f)
            if time.time()-os.path.getmtime(p)>3600:os.remove(p)
    except OSError:pass
sys.stderr.write(res[1]);sys.stdout.write(res[0])
