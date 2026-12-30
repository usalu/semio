"""🎟️ One hub slot for the whole session fast-landings, its agents included. Steps of the session wait here by rank, then by age; the first one queues in hub-slot.py once no other step of the session holds a slot. Usage: [ONE_SLOT_RANK=<1..9, default 5>] python3 -I one-slot.py <command> [arguments...]; `one-slot.py status` shows the line; exit code of the command. Ranks: 1 kernel-guard and service-home, 2 group 2, 5 steps of the agents, 8 measurements."""
import fcntl,json,os,subprocess,sys,time
H='/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/hub-slot.py'
D=os.environ.get('ONE_SLOT_DIRECTORY') or os.path.expanduser('~/.local/share/semio/fast-landings-line');os.makedirs(D,exist_ok=True)
def line():
    rows=[]
    for n in os.listdir(D):
        if not n.endswith('.json'):continue
        try:r=json.load(open(D+'/'+n));os.kill(r['pid'],0);rows.append((r['rank'],r['since'],r['pid'],r['command']))
        except ProcessLookupError:
            try:os.unlink(D+'/'+n)
            except FileNotFoundError:pass
        except (FileNotFoundError,ValueError,PermissionError):pass
    return sorted(rows)
held=lambda:any(l.startswith('slot') and '"session": "fast-landings"' in l for l in subprocess.run([sys.executable,'-I',H,'status'],capture_output=True,text=True).stdout.split('\n'))
if __name__=='__main__':
    if len(sys.argv)<2:sys.exit(__doc__)
    if sys.argv[1:]==['status']:
        for r in line():print(r[0],time.strftime('%H:%M:%S',time.localtime(r[1])),r[2],r[3][:160])
        sys.exit(0)
    me=f'{D}/{os.getpid()}.json';json.dump({'rank':int(os.environ.get('ONE_SLOT_RANK','5')),'since':time.time(),'pid':os.getpid(),'command':' '.join(sys.argv[1:])[-300:]},open(me+'.tmp','w'));os.replace(me+'.tmp',me)
    try:
        print('[one-slot] waiting for the other steps of this session',flush=True);lock=open(D+'/lock','w')
        while True:
            if line()[0][2]==os.getpid():
                try:fcntl.flock(lock,fcntl.LOCK_EX|fcntl.LOCK_NB);break
                except BlockingIOError:pass
            time.sleep(float(os.environ.get('ONE_SLOT_POLL','5')))
        os.unlink(me)
        while held():time.sleep(10)
        sys.exit(subprocess.call([sys.executable,'-I',H,'fast-landings',*sys.argv[1:]]))
    finally:
        if os.path.exists(me):os.unlink(me)
