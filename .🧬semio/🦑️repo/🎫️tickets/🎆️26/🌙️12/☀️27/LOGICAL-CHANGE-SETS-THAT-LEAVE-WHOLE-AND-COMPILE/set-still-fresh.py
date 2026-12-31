"""👀️ Tells once when a machine's text of any file in a stage is no longer what the stage was made from, or when new files appear in the folder; otherwise silent until the end. Usage: python3 -u -I set-still-fresh.py <machine> <stage> <folder> <minutes> [--mended=<path end>]"""
import hashlib,json,os,subprocess,sys,time
import importlib.util as u
T=os.path.dirname(os.path.abspath(__file__))+"/";s=u.spec_from_file_location("m",T+"mesh_read.py");M=u.module_from_spec(s);s.loader.exec_module(M)
m,n,root,mins=sys.argv[1:5];S=os.path.expanduser("~/.local/share/semio/")+n+"/";X=json.load(open(S+"stage.json",encoding="utf8"))["bases"];skip=[a[9:] for a in sys.argv if a.startswith("--mended=")];first={};bad=0
for _ in range(int(mins)):
    r=M.read(m,sorted(X),60,25)
    if r is None:
        bad+=1
        if bad==5:print(time.strftime("%T"),m,"has not answered five times",flush=True)
    else:
        bad=0;w=[]
        for p in X:
            h=r[p].get("sha256")
            if any(p.endswith(k) for k in skip):
                if first.setdefault(p,h)!=h:w.append(p[len(root)+1:])
            elif h!=hashlib.sha256(open(S+"tree/"+p,"rb").read()).hexdigest():w.append(p[len(root)+1:])
        if w:print(time.strftime("%T"),"THE AUTHOR HAS WRITTEN AGAIN:",w[:8],flush=True);sys.exit(0)
    time.sleep(60)
print(time.strftime("%T"),"unchanged to the end of the watch")
