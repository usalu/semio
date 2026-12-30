"""⏳ Waits until <count> workers were seen outdated and then renewed since the start of this script; prints them. Reads only. Usage: python3 -I after-renewal.py <count> <HH:MM latest> ; exit 0 reached, 1 not by then."""
import json,os,sys,time
O='/Users/Shared/semio-store/v1/origins/';end=time.mktime(time.strptime(time.strftime('%Y-%m-%d ')+sys.argv[2],'%Y-%m-%d %H:%M'));behind=set();done={}
if end<time.time()-3600:end+=86400
while time.time()<end:
    for m in sorted(d for d in os.listdir(O) if d.startswith('g1-m')):
        try:v=json.load(open(O+m+'/serving.json'))
        except (OSError,ValueError):continue
        if time.time()-v['updatedMs']/1000>300:continue
        r=v['verdict'].get('reason')
        if r=='previous':behind.add(m);done.pop(m,None)
        elif r=='sealed' and m in behind and m not in done:done[m]=time.strftime('%H:%M:%S');print(m,'renewed',done[m],flush=True)
    if len(done)>=int(sys.argv[1]):sys.exit(0)
    time.sleep(10)
print('NOT reached',done);sys.exit(1)
