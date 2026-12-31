"""🪢️ Runs one command with a booked and guarded memory, for tests in scratch copies that nobody else books. Usage: python3 -I bounded.py [--memory=4096 MB] [--minutes=15] -- <command> <argument>...
Books the memory through `repo capacity run` (waiting does not count as time), runs the command niced in the folder it was called from, in a process group of its own, adds up once a second what the group and everything it started really use, compressed and swapped memory included, and ends only those. Exit: the command's own; 125 above the memory, 124 over the time, 2 wrong call. macOS and Linux. Killed with SIGKILL itself, it cannot end the command.
The command and everything below it may not start the service manager, not even to read: launchd is one per user and ignores HOME, so a test's plist once took the place of the hub's real mesh (28 December 2026, 14 hours). macOS: the kernel refuses `launchctl` by name, by path and from scripts (a sandbox profile, inherited by every child; programs with set-uid, such as sudo, crontab and at, do not start either, `ps` does; a command that applies a sandbox of its own ends with `sandbox_apply: Operation not permitted`). Linux: stand-ins that refuse come first on PATH, so a call by absolute path is NOT caught. BOUNDED_ALSO_REFUSE=<path>:<path> adds programs, nothing takes one away.
BOUNDED_NO_WRITE=<folder>[:<folder>...] closes folders for the command and everything below it: no writing, creating, renaming, deleting or changing of rights there, by whatever path or link; BOUNDED_WRITE_STILL=<folder>[:...] leaves parts of them open. With BOUNDED_WRITE_KILLS=1 the kernel ends the program that tries (exit 137). macOS only (the kernel refuses). A closed folder that does not exist, an exception that is no part of a closed one, and any other system end the call with 2 before anything runs. Not seen by it: a hard link outside to a file inside.
BOUNDED_NO_READ=<file>[:<file>...] closes exactly these files for reading, by whatever path or link: a test in a linked copy that would load live's text instead of the stage's fails at once. Their names and sizes stay visible. BOUNDED_NO_READ_FOLDERS=<folder>[:...] closes every file below these folders for reading in the same way. With BOUNDED_READ_KILLS=1 the kernel ends the reading program (exit 137), so a test cannot swallow the refusal and pass. A file that is not there is allowed and named in a line; a folder, or any system but macOS, ends the call with 2 before anything runs.
"""
import ctypes,fcntl,json,os,signal,subprocess,sys,tempfile,time
SERVICES={'darwin':['/bin/launchctl'],'linux':['systemctl','loginctl','service']}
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
def real(path):
    """The one path the kernel knows a folder by: links resolved, upper and lower case and accents as on the disk."""
    handle=os.open(path,os.O_RDONLY|os.O_DIRECTORY)
    try:return os.fsdecode(fcntl.fcntl(handle,50,bytes(1024)).split(b'\0',1)[0]) if sys.platform=='darwin' else os.path.realpath(path)
    finally:os.close(handle)
def unread():
    """The rule for the files the command may not read, and the named ones that are not there."""
    named=[p for p in os.environ.get('BOUNDED_NO_READ','').split(':') if p];found,gone=[],[]
    if named and sys.platform!='darwin':raise ValueError('BOUNDED_NO_READ is not possible on this system')
    for p in named:
        p=os.path.abspath(p)
        if os.path.isdir(p):raise ValueError('BOUNDED_NO_READ takes files, this is a folder: '+p)
        if os.path.isfile(p):
            handle=os.open(p,os.O_RDONLY)
            try:found.append(os.fsdecode(fcntl.fcntl(handle,50,bytes(1024)).split(b'\0',1)[0]))
            except OSError as e:raise ValueError(f'BOUNDED_NO_READ: {e}')
            finally:os.close(handle)
        else:gone.append(p);found.append(os.path.join(os.path.realpath(os.path.dirname(p)),os.path.basename(p)))
    folders=[os.path.realpath(p) for p in os.environ.get('BOUNDED_NO_READ_FOLDERS','').split(':') if p]
    if any(not os.path.isdir(p) for p in folders):raise ValueError('BOUNDED_NO_READ_FOLDERS takes folders that are there')
    return ('(deny file-read-data '+' '.join(['(literal '+json.dumps(p,ensure_ascii=False)+')' for p in found]+['(require-all (subpath '+json.dumps(p,ensure_ascii=False)+') (vnode-type REGULAR-FILE))' for p in folders])+(' (with send-signal SIGKILL)' if os.environ.get('BOUNDED_READ_KILLS')=='1' else '')+')' if found or folders else ''),gone
def closed():
    """The rules for the folders the command may not write to; empty without BOUNDED_NO_WRITE."""
    names=lambda key:[p for p in os.environ.get(key,'').split(':') if p]
    if not names('BOUNDED_NO_WRITE'):
        if names('BOUNDED_WRITE_STILL'):raise ValueError('BOUNDED_WRITE_STILL without BOUNDED_NO_WRITE')
        return ''
    if sys.platform!='darwin':raise ValueError('BOUNDED_NO_WRITE is not possible on this system')
    try:shut_,still=[real(p) for p in names('BOUNDED_NO_WRITE')],[real(p) for p in names('BOUNDED_WRITE_STILL')]
    except OSError as e:raise ValueError(f'BOUNDED_NO_WRITE: {e}')
    for p in still:
        if any(p==q or q.startswith(p+'/') for q in shut_) or not any(p.startswith(q+'/') for q in shut_):raise ValueError('BOUNDED_WRITE_STILL must be a part of a closed folder: '+p)
    row=lambda verb,paths:f'({verb} file-write* '+' '.join('(subpath '+json.dumps(p,ensure_ascii=False)+')' for p in paths)+')' if paths else ''
    return row('deny',shut_)[:-1]+(' (with send-signal SIGKILL))' if os.environ.get('BOUNDED_WRITE_KILLS')=='1' else ')')+row('allow',still)
def shut(command,folder):
    also=[os.path.realpath(p) for p in os.environ.get('BOUNDED_ALSO_REFUSE','').split(':') if p]
    if sys.platform=='darwin':
        deny=' '.join('(literal '+json.dumps(p,ensure_ascii=False)+')' for p in SERVICES['darwin']+also)
        return ['/usr/bin/sandbox-exec','-p','(version 1)(allow default)(deny process-exec* '+deny+')(allow process-exec* (with no-sandbox) (literal "/bin/ps"))'+closed()+unread()[0],*command]
    closed();unread()
    for name in SERVICES['linux']+[os.path.basename(p) for p in also]:
        with open(os.path.join(folder,name),'w') as f:f.write('#!/bin/sh\necho "[bounded] refused: '+name+' $*" >&2\nexit 126\n')
        os.chmod(os.path.join(folder,name),0o755)
    os.environ['PATH']=folder+':'+os.environ.get('PATH','');return command
def guard(memory,minutes,command):
    with tempfile.TemporaryDirectory(prefix='bounded-') as folder:return watched(memory,minutes,shut(command,folder))
def watched(memory,minutes,command):
    child=subprocess.Popen(['nice','-n',os.environ.get('BOUNDED_NICE','10'),*command],start_new_session=True);known={};start=time.time();peak=0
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
    try:memory,minutes,command=options(sys.argv[1:]);closed();gone=unread()[1]
    except ValueError as e:print('[bounded]',e,'\n',__doc__);sys.exit(2)
    if os.environ.get('BOUNDED_BOOKED')==str(memory):
        for p in gone:print('[bounded] not there, nothing to close for reading:',p,flush=True)
        os.chdir(os.environ.pop('BOUNDED_FOLDER',os.getcwd()));del os.environ['BOUNDED_BOOKED'];sys.exit(guard(memory,minutes,command))
    os.environ.update(BOUNDED_BOOKED=str(memory),BOUNDED_FOLDER=os.getcwd(),SEMIO_REPO_SELF_REINSTALL='off',SEMIO_CAPACITY_RUN_PRIVATE='on')
    script=os.path.abspath(__file__);os.chdir(script[:script.index('/.🧬semio/')])
    os.execvp('repo',['repo','capacity','run',f'--memory={memory}','--',sys.executable,'-I',script,*sys.argv[1:]])
