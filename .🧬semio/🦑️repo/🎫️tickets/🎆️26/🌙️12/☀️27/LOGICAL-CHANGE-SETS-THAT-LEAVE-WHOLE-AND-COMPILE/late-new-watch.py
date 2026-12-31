"""⏳️ Watches new files that a changed file on live already names but whose machine has not sent them: takes them from gaps-watch.out (GAP <machine> | <file>:<line> | <what it names>, from <HH:MM> on), looks each <seconds> whether they are on live, and each ten minutes asks the machine when they were last written. Prints: ARRIVED (with the minutes since they were last seen written) and STANDS STILL (unchanged on its machine for an hour and still missing). Reads only, fetches nothing. Usage: python3 -I late-new-watch.py <HH:MM> <seconds> <minutes>"""
import os,posixpath,re,sys,time
import importlib.util as u
T=os.path.dirname(os.path.abspath(__file__))+"/";L=T.split(".🧬semio/")[0];s=u.spec_from_file_location("m",T+"mesh_read.py");M=u.module_from_spec(s);s.loader.exec_module(M)
since,W,end=sys.argv[1],float(sys.argv[2]),time.time()+float(sys.argv[3])*60;wait={};said=set();asked=0
def named():
    for l in open(T+"🗑️generated/gaps-watch.out",encoding="utf8").read().split("\n"):
        m=re.match(r"(\d\d:\d\d):\d\d GAP (m\d\d) \| ([^|]+?):\d+ \| (.+)$",l)
        if not m or m[1]<since:continue
        t=re.sub(r"^include ","",m[4].strip());d=posixpath.dirname(m[3].strip())
        if t.startswith("mod "):p=d+"/"+t[4:]+".rs"
        elif re.search(r"\.\w+$",t):p=posixpath.normpath(d+"/"+t)
        else:continue
        yield "g1-"+m[2],p
F=lambda t:time.strftime("%H:%M",time.localtime(t))
while time.time()<end:
    for m,p in named():
        if (m,p) not in wait and (m,p) not in said and not os.path.exists(L+p):wait[m,p]=None
    if time.time()-asked>600:
        asked=time.time()
        for m in {m for m,_ in wait}:
            ps=[p for n,p in wait if n==m];r=M.call(m,ps,60)
            for p in ps:
                x=r.get(p) or {}
                if x.get("mtimeMs"):
                    wait[m,p]=x["mtimeMs"]/1000
                    if time.time()-wait[m,p]>3600 and ("still",p) not in said:said.add(("still",p));print(F(time.time()),"STANDS STILL",m,"written",F(wait[m,p]),p[-90:],flush=True)
    for (m,p),t in list(wait.items()):
        if os.path.exists(L+p):del wait[m,p];said.add((m,p));print(F(time.time()),"ARRIVED",m,("%d min after it was written"%((time.time()-t)/60)) if t else "",p[-80:],flush=True)
    time.sleep(W)
print(F(time.time()),"end; still missing:",[(m,p[-50:]) for m,p in wait],flush=True)
