import ctypes,subprocess,sys,time,os,signal
lib=ctypes.CDLL('/usr/lib/libproc.dylib')
def usage(pid):
    b=(ctypes.c_uint64*64)()
    if lib.proc_pid_rusage(pid,4,ctypes.byref(b)): return None
    return b[2+7]>>20,b[2+28]>>20
out=open(sys.argv[1],'w');c=subprocess.Popen(sys.argv[2:],stdout=out,stderr=out,stdin=subprocess.DEVNULL,start_new_session=True)
seen={};t=time.time()
while c.poll() is None:
    rows=[r.split(None,3) for r in subprocess.run(['ps','-Ao','pid=,ppid=,pgid=,command='],capture_output=True,text=True).stdout.splitlines()]
    tree={c.pid}
    for _ in range(12):
        tree|={int(r[0]) for r in rows if int(r[1]) in tree or int(r[2])==c.pid}
    for r in rows:
        p=int(r[0])
        if p in tree:
            u=usage(p)
            if u:
                s=seen.setdefault(p,[0,r[3] if len(r)>3 else '']);s[0]=max(s[0],u[1])
                if u[0]>3200 or time.time()-t>900: os.killpg(c.pid,signal.SIGTERM)
    time.sleep(0.25)
print('exit',c.returncode,'seconds',round(time.time()-t,1))
for p,(m,cmd) in sorted(seen.items(),key=lambda x:-x[1][0])[:5]: print(p,'peakFootprintMB',m,cmd[-150:])
