"""🔭️ After a landing: tells at once when live no longer has the text of a landed stage, with the machine that sent the newer one, and every five minutes which of the named own texts a machine no longer has. Reads only. Usage: python3 -u -I after-landing-watch.py <minutes> <own texts: machine|first of sum|path end>... -- <stage>..."""
import glob,hashlib,json,os,sys,time
import importlib.util as u
T=os.path.dirname(os.path.abspath(__file__))+"/";L=T.split(".🧬semio/")[0];H=os.path.expanduser("~/.local/share/semio/");s=u.spec_from_file_location("m",T+"mesh_read.py");M=u.module_from_spec(s);s.loader.exec_module(M)
k=sys.argv.index("--");mins=int(sys.argv[1]);own=[a.split("|") for a in sys.argv[2:k]];sha=lambda f:hashlib.sha256(open(f,"rb").read()).hexdigest() if os.path.isfile(f) else None
X={p:sha(H+n+"/tree/"+p) for n in sys.argv[k+1:] for p in json.load(open(H+n+"/stage.json",encoding="utf8"))["bases"]};told={};gone=set();end=time.time()+60*mins;nxt=0
def who(p):
    R=[]
    for g in glob.glob("/Users/Shared/semio-store/v1/origins/g1-*/segments/*.jsonl"):
        if time.time()-os.path.getmtime(g)>7200:continue
        for l in open(g,"rb"):
            if p.encode() in l:
                d=json.loads(l)
                if d["path"]==p:R.append((d["hlc"],g.split("/")[6],str(d.get("sha256"))[:8]))
    return max(R)[1:] if R else ("?","?")
while time.time()<end:
    for p,h in X.items():
        n=sha(L+p)
        if n!=told.get(p,h):told[p]=n;print(time.strftime("%T"),"LIVE HAS ANOTHER TEXT:",p[-70:],str(n)[:8],"instead of",h[:8],"| last sent by",*who(p),flush=True)
    if time.time()>nxt:
        nxt=time.time()+300
        for m in {o[0] for o in own}:
            q={p:o for o in own if o[0]==m for p in X if p.endswith(o[2])};r=M.read(m,sorted(q),60,10) or {}
            for p,o in q.items():
                h=str((r.get(p) or {}).get("sha256"))
                if r and not h.startswith(o[1]) and (m,p) not in gone:gone.add((m,p));print(time.strftime("%T"),m,"no longer has its own text of",p[-60:],"| now",h[:8],"= the landed one" if h==X[p] else "another",flush=True)
    time.sleep(20)
print(time.strftime("%T"),"end of the watch;",len(told),"live texts changed,",len(gone),"own texts gone")
