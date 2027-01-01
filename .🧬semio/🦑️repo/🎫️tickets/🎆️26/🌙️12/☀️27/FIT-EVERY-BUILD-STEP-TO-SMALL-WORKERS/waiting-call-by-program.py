import subprocess,os,sys,time,ctypes,signal,json,glob
lib=ctypes.CDLL("/usr/lib/libproc.dylib")
def foot(pid):
    b=(ctypes.c_uint64*64)();return b[9]/1048576 if lib.proc_pid_rusage(pid,4,ctypes.byref(b))==0 else 0
D=sys.argv[1];os.makedirs(D,exist_ok=True);env={**os.environ,sys.argv[2]:D,"SEMIO_REPO_SELF_REINSTALL":"off"}
for cmd in json.loads(sys.argv[3]):
    t=time.time();p=subprocess.Popen(cmd,env=env,stdin=subprocess.DEVNULL,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,start_new_session=True);found=None
    while time.time()-t<45 and p.poll() is None:
        q=glob.glob(D+"/queue/*.json")
        if q:found=json.load(open(q[0]));break
        time.sleep(.2)
    time.sleep(6);rows={}
    for l in subprocess.run(["ps","-axww","-o","pid=,ppid=,pgid=,command="],capture_output=True,text=True,errors="replace").stdout.splitlines():
        a=l.split(None,3)
        if len(a)==4:rows[int(a[0])]=(int(a[1]),int(a[2]),a[3])
    mine={p.pid};ch=True
    while ch:
        ch=False
        for k,v in rows.items():
            if v[0] in mine and k not in mine:mine.add(k);ch=True
    print("==",cmd[:9],"| asked after",round(time.time()-t-6,1),"s, by pid",found and found.get("pid"),found and (found["request"].get("operation"),found["request"].get("fixedMegabytes")))
    for k in sorted(mine):
        if k in rows:print("   ",k,"<",rows[k][0],f"{foot(k):5.0f} MB","ASKS" if found and k==found.get("pid") else "    ",rows[k][2][-120:])
    print("    sum",round(sum(foot(k) for k in mine)),"MB")
    try:os.killpg(p.pid,signal.SIGINT)
    except ProcessLookupError:pass
    try:out=p.communicate(timeout=25)[0]
    except subprocess.TimeoutExpired:os.killpg(p.pid,signal.SIGKILL);out=p.communicate()[0]
    print("    last words:",[x[:170] for x in out.decode(errors="replace").splitlines() if x and not x.startswith("[script]")][-2:])
