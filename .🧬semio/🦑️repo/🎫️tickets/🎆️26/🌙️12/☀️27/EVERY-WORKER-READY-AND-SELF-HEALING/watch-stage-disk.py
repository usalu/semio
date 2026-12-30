"""💽️ Watches the free disk of a machine while one of its readiness stages runs, from published records only: prints each new low, and ends when the disk falls below a floor or when a run of the stage that began after the start of this watch has ended. Usage: watch-stage-disk.py g1-m20 dependencies [floor GiB=2.0] [minutes=60]"""
import json,sys,time
m,stage=sys.argv[1:3];floor=float(sys.argv[3]) if len(sys.argv)>3 else 2.0;end=time.time()+60*(float(sys.argv[4]) if len(sys.argv)>4 else 60);S=f'/Users/Shared/semio-store/v1/origins/{m}/'
def read(n):
    try:return json.load(open(S+n))
    except (OSError,ValueError):return {}
runs=lambda:[r for r in read('ready-timings.json').get('runs',[]) if r['stage']==stage]
known=max([r['endedMs'] for r in runs()] or [0]);low=99
while time.time()<end:
    h=read('host.json');free=((h.get('disk') or {}).get('freeBytes') or 9e10)/2**30
    if free<low-0.2:low=free;print(time.strftime('%T'),f'{free:.2f} GiB free',flush=True)
    if free<floor:print(time.strftime('%T'),f'BELOW {floor} GiB: {free:.2f} GiB');sys.exit(0)
    new=[r for r in runs() if r['endedMs']>known]
    if new:
        r=new[-1];print(time.strftime('%T'),'RUN ENDED',r['outcome'],'after',r['seconds'],'s, growth',r.get('growthMegabytes'),'MB, lowest seen',f'{low:.2f} GiB, free now {free:.2f} GiB');sys.exit(0)
    time.sleep(10)
print('time over',f'{low:.2f} GiB lowest')
