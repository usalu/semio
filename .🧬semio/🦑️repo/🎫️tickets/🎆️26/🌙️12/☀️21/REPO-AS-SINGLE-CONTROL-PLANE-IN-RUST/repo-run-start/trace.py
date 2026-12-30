import os,sys,time,subprocess,threading,signal,ctypes
lib=ctypes.CDLL('/usr/lib/libproc.dylib')
def footprint(pid):
    b=(ctypes.c_uint64*40)()
    return b[9] if lib.proc_pid_rusage(pid,2,ctypes.byref(b))==0 else 0
limit=float(sys.argv[2]); out=open(sys.argv[1],'w'); cmd=sys.argv[3:]
env={k:v for k,v in os.environ.items() if k not in ('CLAUDECODE',)}
env['SEMIO_REPO_PROFILE']='1'
t0=time.perf_counter()
p=subprocess.Popen(cmd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,env=env,cwd='/Users/ueli/Documents/semio',start_new_session=True)
def reader():
    for line in p.stdout:
        out.write('%8.0f %s'%((time.perf_counter()-t0)*1000,line.decode('utf-8','replace')));out.flush()
th=threading.Thread(target=reader);th.start()
peak=0;seen={}
def tree():
    r=subprocess.run(['ps','-axo','pid=,ppid=,rss=,command='],capture_output=True,text=True).stdout.splitlines()
    rows={};kids={}
    for l in r:
        a=l.split(None,3); rows[int(a[0])]=(int(a[2]),a[3] if len(a)>3 else '');kids.setdefault(int(a[1]),[]).append(int(a[0]))
    todo=[p.pid];res=[]
    while todo:
        x=todo.pop()
        if x in rows: res.append((x,rows[x]));todo+=kids.get(x,[])
    return res
stopped=None
while p.poll() is None:
    now=(time.perf_counter()-t0)*1000
    rows=tree();total=sum(footprint(r[0]) for r in rows)/1048576
    peak=max(peak,total)
    for pid,(rss,c) in rows:
        if pid not in seen: seen[pid]=[now,now,c[:160]]
        else: seen[pid][1]=now
    if total>1200 or now>limit*1000:
        stopped='footprint %d MB'%total if total>1200 else 'time'
        os.killpg(p.pid,signal.SIGINT);time.sleep(5)
        if p.poll() is None: os.killpg(p.pid,signal.SIGKILL)
        break
    time.sleep(0.1)
p.wait();th.join(10)
print('exit',p.returncode,'total ms',round((time.perf_counter()-t0)*1000),'peak MB',round(peak),'stopped',stopped)
for pid,(a,b,c) in sorted(seen.items(),key=lambda r:r[1][0])[:60]: print(f'{a:8.0f} {b:8.0f} {pid} {c}')
