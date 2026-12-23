"""🧪️ Runs test files one at a time in a scratch clone of the staged overlay, re-runs every red one in an unchanged control, and stops when memory pressure leaves `normal`."""
import ctypes,json,os,re,shutil,signal,subprocess,sys,time
S,listing,out=sys.argv[1],sys.argv[2],sys.argv[3]; live="/Users/ueli/Documents/semio/"
staged=list(json.load(open(os.path.expanduser("~/.local/share/semio/cache-hits/stage-check-all/stage.json")))["bases"])
if not os.path.exists(S+"/ov3-control"):
    ctypes.CDLL(None).clonefile((S+"/ov3").encode(),(S+"/ov3-control").encode(),0)
    for p in staged:
        t=S+"/ov3-control/"+p
        if os.path.exists(live+p): shutil.copyfile(live+p,t)
        elif os.path.exists(t): os.remove(t)
def pressure(): return int(subprocess.run(["sysctl","-n","kern.memorystatus_vm_pressure_level"],capture_output=True,text=True).stdout)
def run(side,file):
    env=dict(os.environ,SEMIO_TEST_CHECKOUT=live.rstrip("/"))
    log=out+".part"
    with open(log,"w") as sink:
        p=subprocess.Popen(["nice","-n","15","bun","test","./"+file,"--timeout","90000"],cwd=S+"/"+side,env=env,stdout=sink,stderr=subprocess.STDOUT,start_new_session=True)
        start=time.time()
        while p.poll() is None:
            time.sleep(3)
            if pressure()!=1 or time.time()-start>420:
                os.killpg(p.pid,signal.SIGKILL); p.wait()
                return {"stopped":"pressure" if time.time()-start<=420 else "timeout"}
    text=open(log,errors="replace").read()
    count=lambda word: sum(int(n) for n in re.findall(rf"^ *(\d+) {word}$",text,re.M))
    return {"exit":p.returncode,"pass":count("pass"),"fail":count("fail"),"red":sorted({re.sub(r" \[[\d.]+ms\]$","",l) for l in text.splitlines() if l.startswith("(fail)")})[:12],"error":next((l[:200] for l in text.splitlines() if l.startswith("error:")),"")}
with open(out,"w") as results:
    for file in open(listing).read().split("\n"):
        if not file: continue
        waited=time.time()
        while pressure()!=1 and time.time()-waited<600: time.sleep(20)
        row={"file":file,"staged":run("ov3",file)}
        if row["staged"].get("exit")!=0 and "stopped" not in row["staged"]: row["control"]=run("ov3-control",file)
        results.write(json.dumps(row,ensure_ascii=False)+"\n");results.flush()
print("done")
