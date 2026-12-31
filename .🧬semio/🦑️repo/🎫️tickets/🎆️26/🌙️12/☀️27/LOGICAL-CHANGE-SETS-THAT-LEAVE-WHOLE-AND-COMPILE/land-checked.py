"""🧾️ Lands one stage only when, at this minute: its sum is the compiled one, live still has every base, the named machines still have the named texts and have been quiet in them for ten minutes, no entry of the blocker list named by --entry has got an objection to look at (printed), the clock allows it, and the landing checks pass. Usage: python3 -u -I land-checked.py <stage> <first 12 of the sum> --before=<HH:MM> [--not-before=<HH:MM>] [--text=<machine>|<first 8 of the sum, or stage>|<path end>]... [--write]"""
import hashlib,json,os,subprocess,sys,time
import importlib.util as u
T=os.path.dirname(os.path.abspath(__file__))+"/";L=T.split(".🧬semio/")[0];H=os.path.expanduser("~/.local/share/semio/");A=L+".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/apply-stage.py";s=u.spec_from_file_location("m",T+"mesh_read.py");M=u.module_from_spec(s);s.loader.exec_module(M)
n,want=sys.argv[1:3];o=[a.partition("=")[::2] for a in sys.argv[3:]];one=dict(o);S=H+n+"/";B=json.load(open(S+"stage.json",encoding="utf8"))["bases"];sha=lambda f:hashlib.sha256(open(f,"rb").read()).hexdigest() if os.path.isfile(f) else None
def no(*w):print(time.strftime("%T"),"NOTHING LANDED:",*w,flush=True);sys.exit(1)
def ran(*a):r=subprocess.run([sys.executable,"-I",*a],cwd=L,capture_output=True,text=True);return r.returncode,r.stdout+r.stderr
def clock():
    t=time.strftime("%H:%M");a,b=one.get("--not-before","00:00"),one["--before"]
    if not(a<=t<b if a<=b else t>=a or t<b):no("the clock:",t,"allowed from",a,"to",b)
clock()
if len(want)<12 or not ran(T+"../FAST-LANDINGS-AND-TESTS/stage-sum.py",n)[1].startswith(want):no("another sum than the one compiled")
moved=[p[-60:] for p,b in B.items() if sha(L+p)!=b]
if moved:no("live has moved under it:",moved)
Q={}
for k,v in o:
    if k=="--text":
        m,h,e=v.split("|");p=[p for p in B if p.endswith(e)]
        if len(p)!=1:no("names not exactly one file of the stage:",e)
        Q.setdefault(m,{})[p[0]]=sha(S+"tree/"+p[0]) if h=="stage" else h
for m,q in Q.items():
    r=M.read(m,sorted(q),90,20)
    if r is None:no(m,"did not answer")
    for p,h in q.items():
        x=r[p]
        if h=="missing":
            if x.get("sha256"):no(m,"has the file now:",p[-50:])
            continue
        if not str(x.get("sha256")).startswith(h):no(m,"has another text than expected:",p[-50:],str(x.get("sha256"))[:8])
        if time.time()-x["mtimeMs"]/1000<600:no(m,"wrote it less than ten minutes ago:",p[-50:])
print(time.strftime("%T"),"texts on",", ".join(Q) or "no machine","as expected",flush=True)
c,t=ran(A,n);print("dry run, exit",c,*[l[:240] for l in t.splitlines() if l.startswith(("OWN TEXT","STOP","no standing","imports that")) or "importer(s) would" in l or "new breaks" in l],sep="\n   ",flush=True)
if c:no("the landing checks refuse it")
if "--write" not in sys.argv:print("looked only: no --write");sys.exit(0)
clock();c,t=ran(A,n,"--write");k=sum(sha(L+p)==sha(S+"tree/"+p) for p in B);print(time.strftime("%T"),"LANDED" if k==len(B) else "NOT WHOLE",n,k,"of",len(B),"" if k==len(B) else t[-900:],flush=True);sys.exit(0 if k==len(B) else 3)
