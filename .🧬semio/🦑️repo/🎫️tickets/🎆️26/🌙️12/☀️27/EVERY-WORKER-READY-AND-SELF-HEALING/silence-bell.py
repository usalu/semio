"""🔔️ Ends as soon as the sync of one machine has reported nothing for the given minutes (age of its attest.json on the hub, and the time inside it), or has a new process, or a healer orders something that touches its sync, or its free disk falls below the given GiB; else after the given hours. Reads only. Usage: silence-bell.py <g1-m02> <minutes> <hours> [GiB]"""
import glob,json,os,sys,time
m,limit,end=sys.argv[1],60*float(sys.argv[2]),time.time()+3600*float(sys.argv[3]);S='/Users/Shared/semio-store/v1/';begin=time.time()*1000
LOW=float(sys.argv[4]) if len(sys.argv)>4 else 0
ORDERS={'restart-replica','restart-wedged','rebaseline','direct-restart','adopt-code','sync-on'}
def load(p):
    try:return json.load(open(p))
    except (OSError,ValueError):return {}
first=load(f'{S}origins/{m}/activity.json').get('startedMs')
while time.time()<end:
    said=[]
    try:
        age=time.time()-os.stat(f'{S}origins/{m}/attest.json').st_mtime
        if age>limit:said.append(f'no report for {age/60:.1f} min')
    except OSError:
        said.append('attest.json cannot be read')
    now=load(f'{S}origins/{m}/activity.json').get('startedMs')
    if first is not None and now is not None and now!=first:said.append(f'the sync started anew at {time.strftime("%T",time.localtime(now/1000))}')
    free=(load(f'{S}origins/{m}/memory.json').get('host') or {}).get('swapVolumeFreeMegabytes')
    if LOW and free is not None and free/1024<LOW:said.append(f'only {free/1024:.1f} GiB free')
    for f in glob.glob(S+'fleet/heal/audit/*.jsonl'):
        try:
            with open(f,'rb') as h:h.seek(max(0,os.path.getsize(f)-40000));rows=h.read().decode(errors='replace').split('\n')
        except OSError:continue
        for l in rows:
            if m not in l:continue
            try:d=json.loads(l)
            except ValueError:continue
            if d.get('peer')==m and d.get('action') in ORDERS and d.get('atMs',0)>begin:said.append(f"{d['healer']} {d['action']} {d['outcome']}")
    if said:print(time.strftime('%T'),m,'; '.join(said),flush=True);sys.exit(1)
    time.sleep(20)
print('quiet end',m)
