"""🪢️ Runs one command with a booked and guarded memory, for tests in scratch copies that nobody else books. Usage: python3 -I bounded.py [--memory=4096 MB] [--minutes=15] -- <command> <argument>...
Books the memory through `repo capacity run` (waiting does not count as time), runs the command niced in the folder it was called from, in a process group of its own, adds up once a second what the group and everything it started really use, compressed and swapped memory included, and ends only those. Exit: the command's own; 125 above the memory, 124 over the time, 2 wrong call. macOS and Linux. Killed with SIGKILL itself, it cannot end the command."""
import ctypes,os,signal,subprocess,sys,time
def options(argv):
    memory,minutes=4096,15.0
    while argv and argv[0]!='--':
        k,_,v=argv.pop(0).partition('=')
        if k=='--memory':memory=int(v)
        elif k=='--minutes':minutes=float(v)
        else:raise ValueError(k)
    if len(argv)<2 or memory<1 or minutes<=0:raise ValueError('command missing')
    return memory,minutes,argv[1:]
def used(pid):
    try:
        if sys.platform=='darwin':
            b=ctypes.create_string_buffer(512)
            return int.from_bytes(b.raw[72:80],'little') if ctypes.CDLL(None).proc_pid_rusage(pid,0,b)==0 else 0
        return sum(int(l.split()[1])*1024 for l in open(f'/proc/{pid}/status') if l.startswith(('VmRSS','VmSwap')))
    except (OSError,ValueError):return 0
def family(root,known):
    rows=[l.split(None,4) for l in subprocess.run(['ps','-Ao','pid=,ppid=,pgid=,stat=,lstart='],capture_output=True,text=True).stdout.split('\n') if l.strip()]
    now={int(p):(int(q),int(g),s) for p,q,g,z,s in rows if z[0]!='Z'};mine={p for p,s in known.items() if p in now and now[p][2]==s}|{p for p,(q,g,s) in now.items() if g==root}
    while True:
        more={p for p,(q,g,s) in now.items() if q in mine}-mine
        if not more:break
        mine|=more
    known.clear();known.update({p:now[p][2] for p in mine});return mine
def end(root,known,first):
    for sig,wait in ((first,3),(signal.SIGKILL,2)):
        for p in family(root,known):
            try:os.kill(p,sig)
            except OSError:pass
        for _ in range(wait*10):
            if not family(root,known):return
            time.sleep(.1)
def guard(memory,minutes,command):
    child=subprocess.Popen(['nice','-n','10',*command],start_new_session=True);known={};start=time.time();peak=0
    def stop(sig,_):end(child.pid,known,signal.SIGTERM);sys.exit(128+sig)
    for sig in (signal.SIGINT,signal.SIGTERM,signal.SIGHUP):signal.signal(sig,stop)
    while child.poll() is None:
        now=sum(map(used,family(child.pid,known)))>>20;peak=max(peak,now);why=125 if now>memory else 124 if time.time()-start>minutes*60 else 0
        if why:
            print(f'[bounded] ENDED: {now} MB in use, limit {memory}' if why==125 else f'[bounded] ENDED: over {minutes:g} minutes',f'| {" ".join(command)[:200]}',flush=True)
            end(child.pid,known,signal.SIGKILL if why==125 else signal.SIGTERM);child.wait();return why
        try:child.wait(1)
        except subprocess.TimeoutExpired:pass
    if family(child.pid,known):print('[bounded] left behind by the command, ended now:',len(known),flush=True);end(child.pid,known,signal.SIGTERM)
    print(f'[bounded] exit {child.returncode}, peak {peak} MB of {memory}, {time.time()-start:.0f} s',flush=True);return child.returncode if child.returncode>=0 else 128-child.returncode
if __name__=='__main__':
    try:memory,minutes,command=options(sys.argv[1:])
    except ValueError as e:print('[bounded]',e,'\n',__doc__);sys.exit(2)
    if os.environ.get('BOUNDED_BOOKED')==str(memory):
        os.chdir(os.environ.pop('BOUNDED_FOLDER',os.getcwd()));del os.environ['BOUNDED_BOOKED'];sys.exit(guard(memory,minutes,command))
    os.environ.update(BOUNDED_BOOKED=str(memory),BOUNDED_FOLDER=os.getcwd(),SEMIO_REPO_SELF_REINSTALL='off')
    script=os.path.abspath(__file__);os.chdir(script[:script.index('/.🧬semio/')])
    os.execvp('repo',['repo','capacity','run',f'--memory={memory}','--',sys.executable,'-I',script,*sys.argv[1:]])
