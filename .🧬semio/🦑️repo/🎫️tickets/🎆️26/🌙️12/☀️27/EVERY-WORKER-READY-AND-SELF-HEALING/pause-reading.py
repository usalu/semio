"""⏸️ DOES NOT HOLD on this hub: the self-heal of the mesh service (`Policy.paused`: looks every 10 s, from 15 s stopped) sends SIGCONT after about 25 s. Use `~/.local/share/semio/hub-slots/quiet` or `quiet-g1-mXX` instead. Pauses or continues our own reading programs on this hub by pid (never another session's). Usage: pause-reading.py stop|cont <m18> [<m02> …]   With stop, own open calls to m18 are ended too."""
import os,signal,subprocess,sys
T='EVERY-WORKER-READY-AND-SELF-HEALING/';W=sys.argv[2:];S=signal.SIGSTOP if sys.argv[1]=='stop' else signal.SIGCONT
def ps():
    o=subprocess.run(['ps','-axo','pid=,ppid=,stat=,command='],capture_output=True,env={**os.environ,'LC_ALL':'en_US.UTF-8'}).stdout.decode(errors='replace')
    return {r[0]:r for r in (l.split(None,3) for l in o.splitlines()) if len(r)==4}
R=ps();hit=set()
for p,r in R.items():
    c=r[3]
    if 'Python' in c and T in c and any(f'fast-save.py {m} ' in c or f'side-by-side.py g1-{m} ' in c for m in W): os.kill(int(p),S);hit.add(p)
def under(p):
    while p in R and p!='1':
        if p in hit: return True
        p=R[p][1]
    return False
if S==signal.SIGSTOP:
    for p,r in R.items():
        if p not in hit and 'mesh call g1-m18' in r[3] and under(p): os.kill(int(p),signal.SIGTERM);print('ended own call to m18',p)
R=ps()
for p in sorted(hit): print(p,R.get(p,['','','gone',''])[2],R.get(p,['','','',''])[3][-95:])
print('calls still open:',[(p,r[2],r[3][r[3].index('mesh call'):][:26]) for p,r in R.items() if 'mesh call g1-m' in r[3] and under(p)])
