"""🪢️ The watcher for missing NAMES beside half-watch-2.py (missing files). Every 20 s it takes what the journals gained and judges each sent TypeScript file 60 s later on live: does it import a name its target does not export, or did it drop a name a file within two folders above still imports? A break is written to names-watch.jsonl and printed; then whole-set.py collects the set from the sender, one at a time, again after 5, 10 and 20 minutes while it is still broken. Stages are called <m>-names-<n>; areas of code-holds.txt are only reported; lands nothing. Rust files too (rust-names.py: mounted modules, missing names and argument counts of path calls), reported only, no set is built for them.
Usage: python3 -u -I names-watch.py <hours> [minutes to look back] [--rust: a process of its own for Rust, since a first look at a crate takes up to 40 s]"""
import collections,glob,json,os,re,subprocess,sys,time
C=os.path.dirname(os.path.abspath(__file__));LOG=C+"/names-watch.jsonl";S=os.path.expanduser("~/.local/share/semio/");NO={"g1-server","g1-m01","g1-m14","g1-m12","g1-m05"}
s=open(C+"/half-watch-2.py",encoding="utf8").read();s=s[:s.index("pool=concurrent")];w={"__name__":"w","__file__":C+"/half-watch-2.py"};exec(compile(s,"w","exec"),w)
s=open(C+"/half-names.py",encoding="utf8").read();s=s[:s.index("puts=[(")].replace("for f in glob.glob(S+\"origins/*/segments/*.jsonl\"):","for f in ():");n={"__name__":"n"};old,sys.argv=sys.argv,["x","2000-01-01 00:00","2000-01-01 00:01"];exec(compile(s,"n","exec"),n);sys.argv=old
R=w["ROOT"];fresh=lambda p,t:open(R+p,encoding="utf8").read() if os.path.isfile(R+p) else None;n["at"]=fresh;blob=w["blob"]
import importlib.util as iu
z=iu.spec_from_file_location("rust_names",C+"/rust-names.py");rs=iu.module_from_spec(z);z.loader.exec_module(rs)
RUST="--rust" in sys.argv;looked={}
def still(k):
    if not k[0].endswith(".rs"):return k in n["lacks"](k[0],0,{k[2]})
    if time.time()-looked.get(k,0)<300:return True
    looked[k]=time.time();return k in rs.still(k)
def say(**r):
    r={"at":time.strftime("%d %H:%M:%S"),**r}
    with open(LOG,"a",encoding="utf8") as h:h.write(json.dumps(r,ensure_ascii=False)+"\n")
    print(r["at"],r["state"],r["machine"],r.get("text",""),flush=True)
def calm():
    """🤫️ Waits while the main session's mark file lies there."""
    while os.path.exists(os.path.expanduser("~/.local/share/semio/hub-slots/quiet")):time.sleep(10)
def breaks(p,sha,base):
    if p.endswith(".rs"):return rs.breaks(p,sha,base)
    x=blob(sha) or "";before=blob(base) if base else None;out=set(n["lacks"](p,0))
    if before:
        gone=n["own"](before)[0]-n["own"](x)[0]
        if gone:
            top=os.path.dirname(os.path.dirname(os.path.dirname(p)))
            for q in glob.iglob(R+glob.escape(top)+"/**/*.ts*",recursive=True):
                q=q[len(R):]
                if q.count("/")<top.count("/")+7 and not n["SKIP"].search(q):out|={k for k in n["lacks"](q,0,{p}) if k[1] in gone}
    return out
def main():
    end=time.time()+3600*float(sys.argv[1]);since=time.time()-60*float(sys.argv[2] if len(sys.argv)>2 and sys.argv[2][0]!="-" else 5);wait={};open_={};count=0
    while time.time()<end:
        calm()
        for hlc,o,p,op,sha,base in w["gained"](since):
            if (p.endswith(".rs") if RUST else n["TS"].search(p)) and not n["SKIP"].search(p) and op=="put" and sha:wait[p]=(int(hlc[:13])/1000,o,sha,wait[p][3] if p in wait else base)
        for p,(t,o,sha,base) in list(wait.items()):
            if time.time()-t<60:continue
            del wait[p]
            for k in breaks(p,sha,base):
                if k not in open_:open_[k]={"at":t,"machine":o,"next":0,"tries":0};say(state="broken",machine=o,text=f"{k[1]} from {k[2][-70:]} asked by {k[0][-70:]}",key=k)
        for k,r in list(open_.items()):
            if not still(k):say(state="whole",machine=r["machine"],text=f"{k[1]} after {int((time.time()-r['at'])/60)} min",key=k);del open_[k]
        held=[h for h in open(w["HOLDS"],encoding="utf8").read().split("\n") if h] if os.path.isfile(w["HOLDS"]) else []
        ready=[(k,r) for k,r in open_.items() if not k[0].endswith(".rs") and r["machine"] not in NO and not any(q.startswith(h) for h in held for q in(k[0],k[2])) and r["next"]<=time.time() and r["tries"]<4]
        if ready:
            m=ready[0][1]["machine"];mine=[(k,r) for k,r in ready if r["machine"]==m]
            while glob.glob(S+f"{m[3:]}-names-{count}-stage*"):count+=1
            for _,r in mine:r["tries"]+=1;r["next"]=time.time()+300*2**(r["tries"]-1)
            try:a=subprocess.run(["nice",sys.executable,"-I",C+"/whole-set.py",m[3:],f"{m[3:]}-names-{count}","Names that live asks for and lacks, whole from "+m,*sorted({x for k,_ in mine for x in(k[0],k[2])})],capture_output=True,text=True,timeout=900);text=(a.stdout+a.stderr)[-3000:];done=a.returncode==0
            except subprocess.TimeoutExpired:text,done="over 15 minutes",False
            say(state="STAGE" if done else "no set",machine=m,text=f"{m[3:]}-names-{count}" if done else next((l for l in text.split("\n") if l.startswith("STOP")),text[-160:]),answer=text)
            if done:
                for _,r in mine:r["tries"]=9
        time.sleep(20)
if __name__=="__main__":main()
