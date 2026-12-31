"""⏳️ Rings when the sync of a sending Mac nears its own limit of 20 minutes without progress: one step without a progress mark for <minutes>, or a whole round that long. Reads the published records only. Usage: stall-bell.py <minutes> <hours> <g1-m10>…"""
import json,sys,time
lim,hours=float(sys.argv[1])*60000,float(sys.argv[2]);M=sys.argv[3:];end=time.time()+hours*3600
print(time.strftime('%T'),'watching',M,flush=True)
while time.time()<end:
    for m in M:
        try:b=json.load(open(f'/Users/Shared/semio-store/v1/origins/{m}/activity.json'))
        except (OSError,ValueError):continue
        if time.time()-b['wallMs']/1000>600:continue
        s=b['wallMs']-max(b['sinceMs'],b.get('progressMs') or 0);t=b.get('turnMs') or 0
        if s>=lim and b['stage']!='sync-paused' or t>=lim:print(time.strftime('%T'),'RING',m,'step',b['stage'],f'without progress {s/60000:.1f} min, last round {t/60000:.1f} min; it ends itself at 20');sys.exit()
    time.sleep(10)
print('no ring')
