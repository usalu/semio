"""🔔 Rings when one of the hub's own services (`tech.semio.*`) keeps failing at its start: it had at least <starts> different processes, or none at all while its job says it must run, within five minutes. Reads only. Usage: hub-service-bell.py <hours> <starts> [known label…]"""
import os,plistlib,subprocess,sys,time
hours,starts,known=float(sys.argv[1]),int(sys.argv[2]),set(sys.argv[3:]);D=os.path.expanduser('~/Library/LaunchAgents/');seen={};end=time.time()+hours*3600
def keep(label):
    try:return plistlib.load(open(D+label+'.plist','rb')).get('KeepAlive') is True
    except (OSError,ValueError,plistlib.InvalidFileException):return False
must={f[:-6] for f in os.listdir(D) if f.startswith('tech.semio.') and f.endswith('.plist') and keep(f[:-6])}-known
print(time.strftime('%T'),'watching',sorted(must),'known faults left out',sorted(known),flush=True)
while time.time()<end:
    rows={l.split('\t')[2]:l.split('\t')[0] for l in subprocess.run(['launchctl','list'],capture_output=True,text=True).stdout.split('\n') if l.count('\t')==2};now=time.time()
    for s in must:
        h=seen[s]=[x for x in seen.get(s,[]) if now-x[0]<=300]+[(now,rows.get(s,'-'))]
        pids={p for _,p in h if p!='-'};full=now-h[0][0]>=280
        if len(pids)>=starts or full and not pids:print(time.strftime('%T'),'RING',s,f'{len(pids)} processes in five minutes, now {h[-1][1]}');sys.exit()
    time.sleep(10)
print('no ring')
