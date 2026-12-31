"""📦️ Does the sync send a released set as a whole? Opens a set of files `set-trial/<round>-<n>.txt` in this ticket folder with `repo land change begin`, writes them, waits <hold> seconds and checks that none has left the hub, releases them with `publish`, waits until the hub's journal names them all, and reads from other machines when each arrived (time and size by the mesh verb `listing`, which also names large files: the receiver's own write time, whose clock may differ from the hub's, so only the distances on ONE machine count). Also reads how far apart the hub's own journal entries are. Harmless text files only; never live code. --big=<bytes> makes the first file that large (its content comes by another way). --edit changes the files of an earlier round instead of making new ones. Usage: python3 -I sent-together.py [--big=N] [--edit] <round name> <files> <hold seconds> g1-m07 [g1-m10 …]"""
import glob,hashlib,json,os,subprocess,sys,time
import importlib.util as u
F=os.path.dirname(os.path.abspath(__file__))+"/";R=F.split(".🧬semio/")[0];s=u.spec_from_file_location("m",F+"mesh_read.py");M=u.module_from_spec(s);s.loader.exec_module(M)
big=next((int(a[6:]) for a in sys.argv if a.startswith("--big=")),0);A=[a for a in sys.argv[1:] if not a.startswith("--")];name,count,hold,machines=A[0],int(A[1]),float(A[2]),A[3:]
os.makedirs(F+"set-trial",exist_ok=True);files=[F+f"set-trial/{name}-{i}.txt" for i in range(count)];paths=[f[len(R):] for f in files]
def change(*w):
    t0=time.time();r=subprocess.run(["repo","--language=en","land","change",*w],cwd=R,capture_output=True,text=True);t=[x for x in (r.stdout+r.stderr).split("\n") if x and not x.startswith(("Run ","[land]"))];print(time.strftime("%T"),w[0],"exit",r.returncode,round(time.time()-t0,1),"s |"," / ".join(t)[:400],flush=True);return r.returncode
def journal(since):
    found={}
    for f in sorted(glob.glob("/Users/Shared/semio-store/v1/origins/g1-server/segments/*.jsonl"),key=os.path.getmtime)[-3:]:
        for l in open(f,encoding="utf8",errors="replace"):
            if "set-trial/"+name in l:
                d=json.loads(l)
                if d["path"] in want and d.get("sha256")==want[d["path"]]:found[d["path"]]=int(d["hlc"].split("-")[0])
    return found
if "--edit" not in sys.argv and any(os.path.exists(f) for f in files):sys.exit("this round name was used")
if change("begin",*paths):sys.exit(1)
want={}
for i,f in enumerate(files):
    b=f"harmless trial file {i} of {count}, round {name}, {time.time()}\n".encode()+(os.urandom(big//2).hex().encode() if i==0 else b"");open(f,"wb").write(b);want[paths[i]]=hashlib.sha256(b).hexdigest()
wrote=time.time();time.sleep(hold);early=journal(wrote);print(time.strftime("%T"),"left the hub while held:",len(early),"of",count,flush=True)
if change("publish"):print("not released: the set stays; give it up with: repo land change release --reason=trial");sys.exit(1)
out=time.time()
while time.time()-out<180:
    j=journal(wrote)
    if len(j)==count:break
    time.sleep(1)
t=sorted(j.values());print(time.strftime("%T"),"hub journal:",len(j),"of",count,"| after the release",[round(x/1000-out,2) for x in t],"s | apart",round((t[-1]-t[0])/1000,3) if t else "-","s",flush=True)
time.sleep(8);size={os.path.basename(f):os.path.getsize(f) for f in files}
for m in machines:
    end=time.time()+90;a={}
    while time.time()<end and len(a)<count:
        q=subprocess.run([M.REPO,"fleet","mesh","call",m,"listing","--json","--language=en","--input="+json.dumps({"dirs":[os.path.dirname(paths[0])]},ensure_ascii=False)],capture_output=True,text=True,timeout=100).stdout
        try:a={e[0]:e[3] for r in json.loads(q[q.index("{"):])["result"]["rows"] for e in r["entries"] if size.get(e[0])==e[2]}
        except (ValueError,KeyError,IndexError):a={}
        if len(a)<count:time.sleep(4)
    v=sorted(a.values());print(time.strftime("%T"),m,len(a),"of",count,"| written apart",round(v[-1]-v[0],2) if v else "-","ms | first",round(v[0]/1000-out,1) if v else "-","s after the release (clocks may differ)",flush=True)
