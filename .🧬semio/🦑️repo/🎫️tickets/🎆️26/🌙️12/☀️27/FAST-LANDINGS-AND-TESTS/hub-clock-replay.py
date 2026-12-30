"""🎞️ Replays the refusals for outdated tools: when a hub job reaches a worker that is renewing and holds no version with the hub's tool files. Hub as today (its real publications) against the hub by the clock. Reads only. Usage: python3 -I hub-clock-replay.py <build minutes>"""
import glob,json,os,sys,time
R='/Users/ueli/Documents/semio/';B=R+'.🧬semio/🦑️repo/⚡️cache/implementation/';O='/Users/Shared/semio-store/v1/origins/';at=lambda s:time.mktime(time.strptime('2026-12-28 '+s,'%Y-%m-%d %H:%M'));a,z=at('18:00'),at('23:30');build=float(sys.argv[1])*60;u=set()
for f in glob.glob(B+'*/current.json'):u|={x['path'] for x in json.load(open(os.path.dirname(f)+'/'+json.load(open(f))['digest']+'.json',encoding='utf8'))['files']}
T=[]
for m in os.listdir(O):
    for f in glob.glob(O+m+'/**/*.jsonl',recursive=True):
        if os.path.getmtime(f)<a:continue
        with open(f,'rb') as h:
            h.seek(max(0,os.path.getsize(f)-12_000_000))
            for l in h:
                try:r=json.loads(l)
                except ValueError:continue
                if isinstance(r,dict) and 'hlc' in r and r.get('path') in u:
                    t=int(r['hlc'].split('-')[0])/1000
                    if a<=t<z:T.append(t)
T=sorted(T);W=[]
for t in T:
    if not W or t-W[-1]>=90:W.append(t)
    else:W[-1]=t
ver=lambda t:sum(w<=t for w in W)
pub=[json.loads(l)['atMs']/1000 for l in open(B+'421345dbf2f90e64/promotions.jsonl')];today=[p for p in pub if a<=p<z]
clock=[];last=a;v=0
for t in range(int(a),int(z),30):
    if ver(t-120)>v and int(t//1800)>int(last//1800):clock.append(t);last=t;v=ver(t-120)
SETTLE=120
def slots(v0=0):
    out=[];last=a;v=v0
    for t in range(int(a),int(z),10):
        if ver(t-SETTLE)>v and int(t//1800)>int(last//1800):out.append(t);last=t;v=ver(t-SETTLE)
    return out
def run(hubstarts,hubbuild,worker,delay=0):
    """worker: 'edit' builds after every quiet change, 'asked' when a hub job names a version it lacks and its files are that version, 'clock' in the first slot after a change. A build takes the files at its start and ends whatever happens after."""
    held=[0];busy=None;builds=0;refuse=n=0;hub=0;P=[(t+hubbuild,ver(t-SETTLE)) for t in hubstarts];S=[t+delay for t in slots()];A=[(t,ver(t-SETTLE)) for t in hubstarts]
    for t in range(int(a),int(z),10):
        n+=1
        while P and P[0][0]<=t:hub=P.pop(0)[1]
        now=ver(t)
        if busy and t>=busy[0]:held.append(busy[1]);builds+=1;busy=None
        if busy is None:
            if worker=='edit' and ver(t-SETTLE)==now and now!=held[-1]:busy=(t+build,now)
            elif worker=='asked' and hub not in held[-3:] and now==hub:busy=(t+build,now)
            elif worker=='exact' and hub not in held[-3:]:busy=(t+build,hub)
            elif worker=='ahead' and A and A[0][0]<=t:
                w=A.pop(0)[1]
                if w not in held[-3:]:busy=(t+build,w)
            elif worker=='clock' and S and S[0]<=t:
                S.pop(0)
                if ver(t-SETTLE)!=held[-1]:busy=(t+build,now)
        if held[-1]!=now and hub not in held[-3:]:refuse+=1
    return builds,round(refuse/6),round(100*refuse/n)
real=[(p-150) for p in today];tick=slots();print('waves',len(W),'| hub publications today',len(today),'| by the clock',len(tick))
for name,h,w in (('today',real,'edit'),('hub by the clock, workers as today',tick,'edit'),('hub by the clock, workers when asked',tick,'asked'),('every machine by the clock',tick,'clock'),('hub as today, worker builds exactly its version',real,'exact'),('hub by the clock, worker builds exactly its version',tick,'exact'),('the same, told when the hub begins to build',tick,'ahead')):
    b,m,c=run(h,150,w);print(f'  {name}: one worker renews {b} times, refuses hub jobs in {m} of 330 min ({c} %)')
if len(sys.argv)>2:
    for d in (60,120,300):print('  every machine by the clock, this worker',d,'s later:',run(tick,150,'clock',d))
