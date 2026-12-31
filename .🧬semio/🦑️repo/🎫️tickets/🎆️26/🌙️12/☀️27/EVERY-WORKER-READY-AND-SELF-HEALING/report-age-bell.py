"""⏰️ Rings at the first of these on a named machine: its report and its progress record are both older than <minutes>, or the report twice that (one long batch keeps the progress record young; the healer may act when health record and heartbeat are both 10 minutes old, or the report 20), its sync runs as another process than at the start, or it may send although it only received. Ends at the first ring; a machine already too old at the start is left out. Reads two small records per machine and minute. Usage: report-age-bell.py <minutes> <hours> <g1-m06>..."""
import json,sys,time
S='/Users/Shared/semio-store/v1/origins/';lim,end,M=60*float(sys.argv[1]),time.time()+3600*float(sys.argv[2]),sys.argv[3:];f=lambda t:time.strftime('%d. %T',time.localtime(t/1000)) if t else '-'
def look(m):
    try:a=json.load(open(f'{S}{m}/attest.json'));b=json.load(open(f'{S}{m}/activity.json'))
    except(OSError,ValueError):return None
    return time.time()-a['wallMs']/1000,b.get('startedMs'),a.get('publishGround'),time.time()-b['wallMs']/1000
A={m:look(m) for m in M};W=[m for m in M if A[m] and A[m][0]<=lim]
print(time.strftime('%T'),'watching',{m:(f(A[m][1]),A[m][2]) for m in W},'left out',[m for m in M if m not in W],flush=True)
while time.time()<end:
    for m in W:
        n=look(m)
        if not n:continue
        why=[]
        if n[0]>lim and n[3]>lim or n[0]>2*lim:why.append(f'report {n[0]/60:.1f} min old, progress record {n[3]/60:.1f}')
        if n[1] and A[m][1] and abs(n[1]-A[m][1])>5000:why.append(f'new sync process since {f(n[1])}, before {f(A[m][1])}')
        if n[2]!=A[m][2]:why.append(f'was {A[m][2]}, now {n[2]}')
        if why:print(time.strftime('%T'),'RING',m,'; '.join(why));sys.exit(0)
    time.sleep(30)
print('end without a ring')
