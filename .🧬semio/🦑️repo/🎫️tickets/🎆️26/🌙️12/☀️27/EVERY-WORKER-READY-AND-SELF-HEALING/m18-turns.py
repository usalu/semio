"""⏱️ Follows g1-m18's sync turns: ends at once when a turn passes 15 minutes, when it starts anew, or when an hour in a row stayed below 60 s. Reads published records only."""
import json,time
S='/Users/Shared/semio-store/v1/origins/g1-m18/activity.json';t0=ok=time.time();last=None;fresh=time.time();L=[]
while time.time()-t0<8*3600:
    try:a=json.load(open(S))
    except (OSError,ValueError): time.sleep(5);continue
    n=time.time();long=0
    begun=globals().setdefault('begun',a.get('startedMs'))
    if a.get('startedMs')!=begun: print(time.strftime('%H:%M:%S'),'EVENT m18 started anew; turns before',L[-4:]);raise SystemExit
    if a.get('turnMs')!=last:
        if last is not None: long=(a.get('turnMs') or 0)/1000;L.append((time.strftime('%H:%M:%S'),round(long)))
        last=a.get('turnMs');fresh=n
    if a.get('stage')=='pause': fresh=n
    run=n-fresh
    if max(long,run)>=60: ok=n
    if run>900: print(time.strftime('%H:%M:%S'),f'ALARM m18: running turn {run:.0f} s, stage',a.get('stage'),'; turns before',L[-4:],flush=True);raise SystemExit
    if n-ok>=3600: print(time.strftime('%H:%M:%S'),'one hour below 60 s');raise SystemExit
    time.sleep(5)
print('eight hours over',L[-6:])
