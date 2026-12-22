#!/usr/bin/env python3
"""🔬 Independent oracle of the install-door custody on a real machine: a holder process takes the advisory lock `reinstall.lock` with `fcntl.flock`, records itself like the door (`{pid, nonce}`), forks a survivor that shares the locked file and starts a CPU-burning child. psutil (third-party) judges each phase on its own (holder alive with a start before its record, processor time of its whole tree grown by the step within the window; the step is small, so a burner starved by a loaded machine still counts and a stopped tree never does), the supervisor's probe judges the same files and table, and both must agree: running (progressing), the burner and holder stopped (silent), the holder killed while the survivor keeps the lock (gone). Arguments: the bun binary and the probe. Prints one JSON line of phases."""
import fcntl,json,os,shutil,signal,subprocess,sys,tempfile,threading,time
import psutil
NUMBERS={"stuckSeconds":2,"progressSampleSeconds":1,"maximumWaitSeconds":3600,"progressCpuMilliseconds":50}
WINDOW_MS=3000;TOLERANCE_S=15
def holder_main(lock):
    fd=os.open(lock,os.O_RDWR|os.O_CREAT,0o644);fcntl.flock(fd,fcntl.LOCK_EX)
    os.ftruncate(fd,0);os.write(fd,json.dumps({"pid":os.getpid(),"nonce":"oracle"}).encode())
    if os.fork()==0:
        while True:time.sleep(1)
    subprocess.Popen([sys.executable,"-I","-c","while True:\n pass"],stdin=subprocess.DEVNULL,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
    while True:time.sleep(1)
if sys.argv[1]=="holder":holder_main(sys.argv[2]);raise SystemExit
BUN,PROBE=sys.argv[1],sys.argv[2]
root=tempfile.mkdtemp(prefix="install-door-oracle-");lock=os.path.join(root,"reinstall.lock")
def tree_cpu(process):
    total=0.0
    for p in [process,*process.children(recursive=True)]:
        try:t=p.cpu_times();total+=t.user+t.system
        except psutil.NoSuchProcess:pass
    return total*1000
def oracle(pid):
    if not psutil.pid_exists(pid):return "gone"
    process=psutil.Process(pid)
    if process.create_time()>os.path.getmtime(lock)+TOLERANCE_S:return "gone"
    before=tree_cpu(process);time.sleep(WINDOW_MS/1000);after=tree_cpu(process)
    return "progressing" if after-before>=NUMBERS["progressCpuMilliseconds"] else "silent"
def lock_held():
    fd=os.open(lock,os.O_RDWR)
    try:fcntl.flock(fd,fcntl.LOCK_EX|fcntl.LOCK_NB);fcntl.flock(fd,fcntl.LOCK_UN);return False
    except BlockingIOError:return True
    finally:os.close(fd)
def probe():
    run=subprocess.run([BUN,PROBE,root,str(WINDOW_MS),json.dumps(NUMBERS)],capture_output=True,text=True,timeout=60,stdin=subprocess.DEVNULL)
    if run.returncode!=0:raise RuntimeError(run.stdout+run.stderr)
    return json.loads(run.stdout.strip().splitlines()[-1])
def phase(name,pid):
    out={};t=threading.Thread(target=lambda:out.__setitem__("probe",probe()));t.start()
    verdict=oracle(pid);t.join()
    return {"phase":name,"oracle":verdict,"probe":out["probe"]["kind"],"lockHeld":lock_held()}
holder=subprocess.Popen([sys.executable,"-I",__file__,"holder",lock],stdin=subprocess.DEVNULL,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
family=[];phases=[]
try:
    deadline=time.time()+20
    while time.time()<deadline and not(os.path.exists(lock) and os.path.getsize(lock)>0):time.sleep(0.05)
    pid=json.load(open(lock))["pid"]
    while time.time()<deadline and len(psutil.Process(pid).children(recursive=True))<2:time.sleep(0.05)
    family=psutil.Process(pid).children(recursive=True)
    time.sleep(NUMBERS["stuckSeconds"]+0.5)
    phases.append(phase("running",pid))
    for p in [*family,psutil.Process(pid)]:p.suspend()
    time.sleep(0.5);phases.append(phase("paused",pid))
    for p in family:
        p.resume()
        if p.cmdline()[-1].startswith("while True"):p.kill()
    holder.kill();holder.wait()
    time.sleep(0.5);phases.append(phase("holder-dead",pid))
finally:
    for p in family:
        try:p.kill()
        except psutil.Error:pass
    holder.kill()
    shutil.rmtree(root,ignore_errors=True)
print(json.dumps(phases))
