"""✋️ The very call the installed `repo` makes for its background reinstall, in a scratch copy, once with the user's hold file and once with one that releases this scratch machine. Run it only through install-hold-trial.sh: it refuses to start when it can write outside the scratch folder.
usage: install-hold-trial.sh <new scratch folder>"""
import glob,json,os,shutil,signal,subprocess,sys,time
S=os.path.realpath(sys.argv[1]);U="/Users/ueli/";L=U+"Documents/semio/";D=U+".local/share/semio/repo/";R=S+"/root";H=S+"/home";V=S+"/store"
for p in(U+"Documents/semio/.cache/f/trial-probe",U+".local/share/semio/repo/trial-probe","/Users/Shared/semio-store/trial-probe","/Users/Shared/semio-store/v1/native/trial-probe","/Users/Shared/semio-store/v1/bootstrap/trial-probe",U+".local/bin/trial-probe",U+"Library/LaunchAgents/trial-probe",U+".cargo/trial-probe"):
    try:open(p,"w").close()
    except OSError:continue
    os.unlink(p);sys.exit("NOT SANDBOXED, nothing started")
print("sandbox holds: nothing outside the scratch folder can be written",flush=True)
HOLDS="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/✋️holds/🔣️holds.json";IMPL=".🧬semio/🦑️repo/⚡️cache/implementation"
SCHEMA="🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json";STAGE=U+".local/share/semio/capacity-schema-fits-the-program-stage/tree/"+SCHEMA
POLICY="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json";OWN=os.path.dirname(os.path.abspath(__file__))+"/🗑️generated/own-contract/"
own=["package.json","📋️project.json",HOLDS,SCHEMA,POLICY,"🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📋️project.json"];parts={"/".join(p.split("/")[:n]) for p in own+[IMPL] for n in range(1,len(p.split("/")))}
def fill(rel):
    os.makedirs(R+"/"+rel,exist_ok=True)
    for n in os.listdir(L+rel):
        r=(rel+"/"+n).lstrip("/")
        if r==".cache" or r==IMPL:continue
        if r in parts:fill(r)
        elif r in own:shutil.copy2(L+r,R+"/"+r)
        else:os.symlink(L+r,R+"/"+r)
fill("");subprocess.run(["cp","-Rc",L+IMPL,R+"/"+IMPL],stderr=subprocess.DEVNULL)
os.makedirs(R+"/.cache/f");json.dump({"version":1,"originId":"g9-m99","groupId":"g9","storeRoot":V},open(R+"/.cache/f/machine.json","w"))
os.makedirs(R+"/.cache/b");os.symlink(L+".cache/b/t",R+"/.cache/b/t");os.makedirs(V+"/v1")
gen=json.load(open(D+"current.json"))["generation"];I=H+"/.local/share/semio/repo";os.makedirs(I+"/g");subprocess.run(["cp","-Rc",D+"g/"+gen,I+"/g/"+gen]);shutil.copy2(D+"current.json",I)
os.makedirs(H+"/Library/Caches/semio");os.symlink(U+"Library/Caches/semio/runtimes",H+"/Library/Caches/semio/runtimes");os.makedirs(S+"/tmp")
real=json.load(open(L+HOLDS));free=json.loads(json.dumps(real))
for k in("native","self-reinstall"):free["holds"][k]["released"]=["g9-m99"]
base={"HOME":H,"PATH":"/usr/bin:/bin:/usr/sbin:/sbin:/opt/homebrew/bin","TMPDIR":S+"/tmp","LANG":"en_US.UTF-8","USER":"ueli","SEMIO_LANGUAGE":"en","SEMIO_WORKSPACE_ROOT":R,"SEMIO_FLEET_STORE_ROOT":V,"SEMIO_HOST_CAPACITY":"off","SEMIO_HOST_CAPACITY_DIRECTORY":H+"/capacity","SEMIO_REPO_CHANGES":"off"}
mark={"SEMIO_REPO_SELF_REINSTALL_ATTEMPTED":"2","SEMIO_REPO_INSTALL_SOURCE":"heal"}
DOOR=R+"/"+IMPL+"/f4f42a1b35aea802"
def files(top):return sorted(os.path.relpath(a+"/"+n,top) for a,_,ns in os.walk(top) for n in ns)
def compilers(pgid):return [l for l in subprocess.run(["/bin/ps","-Ao","pgid=,command="],capture_output=True,text=True,errors="replace").stdout.splitlines() if l.split(None,1)[0]==str(pgid) and any(w in l for w in("rustc","/cargo ","cargo build","repo-mcp:build","script.ts build"))]
def run(name,holds,extra,limit,args=("run","repo-mcp:install")):
    if os.path.exists(R+"/"+HOLDS):os.unlink(R+"/"+HOLDS)
    if holds=="unreadable":open(R+"/"+HOLDS,"w").write("{ this is no json")
    elif holds is not None:json.dump(holds,open(R+"/"+HOLDS,"w"),ensure_ascii=False)
    old=set(glob.glob(R+"/.cache/f/runs/*/output.log"));there=set(files(I));before=files(V);log=S+f"/{name}.log";began=time.time();why="ended by itself";seen=[]
    fds=()
    if "--door" in sys.argv:
        d=os.open(DOOR+"/"+json.load(open(DOOR+"/current.json"))["digest"]+".json",os.O_RDONLY)
        if d!=3:os.dup2(d,3);os.close(d)
        fds=(3,)
    with open(log,"w") as f:
        p=subprocess.Popen(([U+"Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun",DOOR+"/fa5764192b231570e04374c044495dc11249b11c7e10ec31840bdc8032074279.loader.js",json.load(open(DOOR+"/current.json"))["digest"],"--semio-role=door","repo",*args] if "--door" in sys.argv else [I+"/g/"+gen+"/repo",*args]),cwd=R,env={**base,**extra},stdin=subprocess.DEVNULL,stdout=f,stderr=subprocess.STDOUT,start_new_session=True,pass_fds=fds)
        while p.poll() is None:
            time.sleep(.4);seen=compilers(p.pid) or seen
            if seen:why="STOPPED BY THE TRIAL: a build had begun";break
            if time.time()-began>limit:why=f"STOPPED BY THE TRIAL after {limit} s";break
        if p.poll() is None:
            os.killpg(p.pid,signal.SIGTERM);time.sleep(3)
            try:os.killpg(p.pid,signal.SIGKILL)
            except OSError:pass
        p.wait()
    text=open(log,errors="replace").read()
    for o in sorted(set(glob.glob(R+"/.cache/f/runs/*/output.log"))-old):text+="\n"+open(o,errors="replace").read()
    for n in os.listdir(I):
        if n=="reinstall-run.log":text+="\n"+open(I+"/"+n,errors="replace").read()
    print(f"\n== {name}: exit {p.returncode}, {time.time()-began:.1f} s, {why}\n   build seen: {seen[0][:160] if seen else 'none'}\n   new in the scratch store: {[x for x in files(V) if x not in before] or 'nothing'}")
    said=[l for l in dict.fromkeys(text.split("\n")) if "hold native" in l or "self-reinstall (" in l or "Sperre" in l]
    print("   THE HOLD SPEAKS:",said[0][:300].replace(S,"<scratch>") if said else "no","\n   new in the scratch installation:",[x[:60] for x in files(I) if x not in there and "reinstall" not in x and "lock" not in x] or "nothing")
    for l in [x for x in dict.fromkeys(text.strip().split("\n")) if x.strip()][-7:]:print("   |",l[:330].replace(S,"<scratch>"))
    sys.stdout.flush()
if "--seam" in sys.argv:
    def seam(name,holds,extra):
        if os.path.exists(R+"/"+HOLDS):os.unlink(R+"/"+HOLDS)
        if holds=="unreadable":open(R+"/"+HOLDS,"w").write("{ this is no json")
        elif holds is not None:json.dump(holds,open(R+"/"+HOLDS,"w"),ensure_ascii=False)
        before=files(S);p=subprocess.run([U+"Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun",os.path.dirname(os.path.abspath(__file__))+"/install-hold-seam.ts",R],cwd=R,env={**base,**extra},stdin=subprocess.DEVNULL,capture_output=True,text=True,timeout=120)
        print(f"\n== {name}: exit {p.returncode}");[print("  ",l[:330]) for l in (p.stdout+p.stderr).replace(S,"<scratch>").strip().split("\n")[:12]]
        print("   new files:",[f for f in files(S) if f not in before and not f.startswith("tmp/")] or "none",flush=True)
    m={"SEMIO_REPO_INSTALL_SOURCE":"heal"}
    seam("held, with the mark of the program",real,m);seam("held, without the mark",real,{});seam("hold file missing, with the mark",None,m);seam("hold file unreadable, with the mark","unreadable",m);seam("CONTROL: this machine released",free,m)
    sys.exit()
os.makedirs(H+"/.local/bin",exist_ok=True);subprocess.run(["cp","-Rc",U+".local/share/semio/launcher",H+"/.local/share/semio/launcher"]);shutil.copy2(U+".local/bin/repo",H+"/.local/bin/repo")
if "--contract" not in sys.argv:run("held-with-the-mark",real,mark,150)
if "--contract" not in sys.argv:run("held-without-the-mark",real,{},150)
if "--contract" not in sys.argv:run("hold-file-missing-with-the-mark",None,mark,150);run("hold-file-unreadable-with-the-mark","unreadable",mark,150);run("CONTROL-released-with-the-mark",free,mark,150)
def outdated(name,schema,policy=L+POLICY):
    shutil.copy2(schema,R+"/"+SCHEMA);shutil.copy2(policy,R+"/"+POLICY)
    for n in os.listdir(I):
        if n.startswith("reinstall"):os.unlink(I+"/"+n)
    run(name,real,{},90,("cargo","--","--version"));t=open(S+f"/{name}.log",errors="replace").read()
    print("   THE PROGRAM SAYS:","OUTDATED" if "does not match the checkout's contract" in t else "nothing about being outdated","| began a reinstall:",os.path.exists(I+"/reinstall-last.json") or os.path.exists(I+"/reinstall-run.log"),flush=True)
    time.sleep(6);l=I+"/reinstall-run.log"
    if os.path.exists(l):print("   its log:",open(l,errors="replace").read()[-700:].replace(S,"<scratch>"),flush=True)
if "--contract" in sys.argv:
    outdated("CONTROL-live-schema-live-policy",L+SCHEMA);outdated("own-schema-own-policy",OWN+"schema.json",OWN+"policy.json");outdated("own-schema-live-policy",OWN+"schema.json");outdated("stage-schema-own-policy",STAGE,OWN+"policy.json");outdated("stage-schema-live-policy",STAGE);outdated("CONTROL-again",L+SCHEMA)
print("\nscratch installation still on",json.load(open(I+"/current.json"))["generation"][:12],"| generations:",[g[:12] for g in os.listdir(I+"/g")])
