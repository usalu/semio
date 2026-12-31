"""🧪️ Runs the installed `repo` programs against scratch checkouts that differ from live only in the files of a stage, and compares every answer with the unchanged checkout. Writes only below the scratch folder (the kernel refuses the rest), no self-install, its own capacity folder. usage: native-trial.py <out folder> <stage>...  (the first stage is the control)"""
import concurrent.futures,json,os,re,shutil,subprocess,sys,time
H=os.path.expanduser("~");L=H+"/Documents/semio";X=H+"/.local/share/semio";O=os.path.realpath(sys.argv[1]);stages=sys.argv[2:]
K=X+"/native-trial-capacity"  # below the home folder: the program refuses a capacity folder below the world-writable /private/tmp
marker=json.load(open(next(os.path.join(a,"stale-contract.json") for a,_,f in os.walk(L+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/⌨️command") if "stale-contract.json" in f),encoding="utf-8"))
def own(root,rel):
    """Makes `rel` a folder of its own whose entries link to live."""
    p=root
    for n in [""]+rel.split("/"):
        p=os.path.join(p,n) if n else p
        if os.path.islink(p):os.unlink(p)
        if os.path.isdir(p):continue
        os.mkdir(p);src=L+p[len(root):]
        if os.path.isdir(src):
            for x in os.listdir(src):os.symlink(os.path.join(src,x),os.path.join(p,x))
def lay(stage):
    root=os.path.join(O,stage[:40]);os.makedirs(root)
    for x in os.listdir(L):
        s=os.path.join(L,x)
        if x in(".cache",".git"):continue
        if os.path.isfile(s):shutil.copy2(s,root)
        else:os.symlink(s,os.path.join(root,x))
    os.mkdir(root+"/.cache");os.mkdir(root+"/.cache/b");[os.symlink(L+"/.cache/b/"+x,root+"/.cache/b/"+x) for x in os.listdir(L+"/.cache/b") if x!="l"];by_file(L+"/.cache/b/l",root+"/.cache/b/l");os.symlink(L+"/.git",root+"/.git")
    own(root,".🧬semio/🦑️repo/⚡️cache/implementation");l=root+"/.🧬semio/🦑️repo/⚡️cache/implementation/leases"
    if os.path.lexists(l):os.unlink(l)
    os.mkdir(l);i=os.path.dirname(l)
    for x in os.listdir(i):
        s=os.path.realpath(os.path.join(i,x))
        if os.path.islink(os.path.join(i,x)) and os.path.isfile(s):os.unlink(os.path.join(i,x));shutil.copy2(s,os.path.join(i,x))
    T=f"{X}/{stage}/tree"
    for a,_,fs in os.walk(T):
        for f in fs:
            r=os.path.relpath(os.path.join(a,f),T);own(root,os.path.dirname(r));d=os.path.join(root,r)
            if os.path.lexists(d):os.unlink(d)
            shutil.copy2(os.path.join(a,f),d)
    return root
ONE=__import__("threading").RLock()
def by_file(a,b):
    """🐜 Copies file by file, one copy at a time in this program: a clone of a whole folder in one call holds up every other write on the volume and ended the hub's sync twice (30 December, 20:19 and 20:23). A file that vanishes meanwhile is left out."""
    with ONE:
        if not os.path.isdir(a) or os.path.islink(a):
            try:shutil.copy2(a,b,follow_symlinks=False)
            except FileNotFoundError:pass
            return
        for base,names,files in os.walk(a):
            to=os.path.normpath(os.path.join(b,os.path.relpath(base,a)));os.makedirs(to,exist_ok=True);shutil.copymode(base,to) if os.path.isdir(base) else None
            for x in files+[n for n in names if os.path.islink(os.path.join(base,n))]:
                try:shutil.copy2(os.path.join(base,x),os.path.join(to,x),follow_symlinks=False)
                except (FileNotFoundError,shutil.SpecialFileError):pass
def house(root,program):
    """🏠 A home of its own: every entry links to the real one, only the installation folder is a copy whose current program is `program`."""
    h=root+"/.cache/home-"+os.path.basename(os.path.dirname(program))[:6]
    if os.path.isdir(h):return h
    p,s=h,H
    for n in ("",".local","share","semio"):
        if n:p,s=p+"/"+n,s+"/"+n
        if os.path.islink(p):os.unlink(p)
        os.mkdir(p)
        for x in os.listdir(s):os.symlink(os.path.join(s,x),os.path.join(p,x))
    os.unlink(p+"/repo");os.mkdir(p+"/repo")
    for x in os.listdir(s+"/repo"):
        if x!="reinstall.log":by_file(s+"/repo/"+x,p+"/repo/"+x)
    c=p+"/repo/current.json";d=open(c).read();now=json.loads(d);old=next((v for v in re.findall(r"[0-9a-f]{64}",d) if os.path.isdir(s+"/repo/g/"+v)),None)
    if old:open(c,"w").write(d.replace(old,os.path.basename(os.path.dirname(program))))
    p,s=h,H
    for n in ("Library","Caches","semio"):
        p,s=p+"/"+n,s+"/"+n
        if os.path.islink(p):os.unlink(p)
        os.mkdir(p)
        for x in os.listdir(s):
            if n=="semio" and x not in ("runtimes","native","typecheck","repo","t","nx-engine-references"):by_file(s+"/"+x,p+"/"+x)
            else:os.symlink(os.path.join(s,x),os.path.join(p,x))
    return h
init='{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"trial","version":"1"}}}\n{"jsonrpc":"2.0","method":"notifications/initialized"}\n{"jsonrpc":"2.0","id":2,"method":"tools/list"}\n'
calls={"capacity status":["capacity","status"],"capacity run":["capacity","run","--memory=64","--","/bin/echo","hi"],"exec python -c":["tools","exec","python","--","-c","print(1)"],"exec light python":["tools","exec","--light","python","--","-c","print(1)"],"exec node -e":["tools","exec","node","--","-e","console.log(1)"],"exec rustfmt":["tools","exec","rustfmt","--","--version"],"exec cargo":["tools","exec","cargo","--","--version"],"tools list":["tools","list"],"test-file dry":["test-file","--dry-run","🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🧰️small-queries/🟦️.ts"],"cargo":["cargo","--store=shared","--configuration=prototype","--","--version"],"session":["session","list"],"mcp":["mcp"]}
def run(program,root,name):
    cap=f"{K}/{os.path.basename(root)[:22]}-{os.path.basename(os.path.dirname(program))[:6]}";tmp=root+"/.cache/tmp";os.makedirs(tmp,exist_ok=True)
    home=house(root,program);env={"HOME":home,"PATH":os.environ["PATH"],"USER":os.environ.get("USER",""),"TMPDIR":tmp,"SEMIO_LANGUAGE":"en","SEMIO_REPO_PROFILE":"1","SEMIO_REPO_SELF_REINSTALL":"off","SEMIO_HOST_CAPACITY_DIRECTORY":cap,"SEMIO_LAND_REMOTE":"never","BUN_RUNTIME_TRANSPILER_CACHE_PATH":"0"}
    profile=f'(version 1)(allow default)(deny file-write*)(allow file-write* (subpath "{O}") (subpath "{K}") (subpath "/dev"))(deny network-outbound (remote tcp))';t=time.time()
    try:r=subprocess.run(["/usr/bin/sandbox-exec","-p",profile,home+"/.local/share/semio/repo/g/"+os.path.basename(os.path.dirname(program))+"/repo",*calls[name]],cwd=root,env=env,input=init if name=="mcp" else "",capture_output=True,text=True,errors="replace",timeout=50);code,out,err=r.returncode,r.stdout,r.stderr
    except subprocess.TimeoutExpired as e:code,out,err="timeout",*[(b or b"").decode(errors="replace") if isinstance(b,bytes) else b or "" for b in(e.stdout,e.stderr)]
    both=(out+"\n"+err).replace(root,"ROOT");stale=[l[:260] for l in both.split("\n") if marker["marker"] in l or any(x in l for x in marker["reasons"]) or re.search(r"reinstall|self-install|outdated|out of date|stale",l,re.I)]
    return {"code":code,"seconds":round(time.time()-t,1),"out":out.replace(root,"ROOT")[:1500],"err":err.replace(root,"ROOT")[-2500:],"stale":stale[:4],"native":[l.strip()[:200] for l in both.split("\n") if re.search(r"native|refus|contract|registryChanged",l) and "jsonrpc" not in l][:8]}
if __name__=="__main__":
    os.makedirs(O,exist_ok=True);os.makedirs(K,mode=0o700,exist_ok=True);roots=[lay(s) for s in stages];programs=sorted((os.path.join(X,"repo/g",d,"repo") for d in os.listdir(X+"/repo/g") if os.path.isfile(os.path.join(X,"repo/g",d,"repo"))),key=os.path.getmtime);answers={}
    if os.environ.get("CALLS"):
        for n in list(calls):
            if n not in os.environ["CALLS"].split(","):del calls[n]
    def line(at):
        for p in programs:
            for name in calls:answers[(os.path.basename(os.path.dirname(p))[:6],name,at)]=run(p,roots[at],name)
    with concurrent.futures.ThreadPoolExecutor(len(roots)) as pool:list(pool.map(line,range(len(roots))))
    json.dump([{"program":k[0],"call":k[1],"stage":stages[k[2]],**v} for k,v in answers.items()],open(O+"/answers.json","w"),ensure_ascii=False,indent=1)
    for p in dict.fromkeys(k[0] for k in answers):
        for name in calls:
            print(p,f"{name:18}"," | ".join(f"{a['code']} {a['seconds']}s{' STALE' if a['stale'] else ''}" for a in(answers[(p,name,i)] for i in range(len(stages)))))
