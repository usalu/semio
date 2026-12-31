"""📉️ Follows the free disk of one machine by its own record and says at every change of at least <MB> what ran there: owners of the running subjects, swap, and records written in between. Reads only. Usage: disk-trace.py <g1-m03> <minutes> [MB=300]"""
import json,os,sys,time
m=sys.argv[1];end=time.time()+60*float(sys.argv[2]);step=float(sys.argv[3]) if len(sys.argv)>3 else 300;S=f'/Users/Shared/semio-store/v1/origins/{m}/';last=None;seen=0;prev={}
def owners(d):return {t['pid']:f"{t['kind']} {t['owner'].split('🏗️build/')[-1][:95]} {t['elapsedSeconds']}s" for t in (d.get('subjects')or{}).get('top',[])}
while time.time()<end:
    try:d=json.load(open(S+'memory.json'))
    except(OSError,ValueError):time.sleep(2);continue
    if d['atMs']!=seen:
        seen=d['atMs'];f=d['host']['swapVolumeFreeMegabytes'];o=owners(d)
        if last is None or abs(f-last)>=step:
            print(time.strftime('%T',time.localtime(seen/1000)),f'{f} MB',f'({f-last:+})' if last is not None else '','swap',d['host']['swapUsedMegabytes'],'| new:',[v for k,v in o.items() if k not in prev],'| gone:',[v for k,v in prev.items() if k not in o],'| running:',list(o.values())[:5],flush=True);last=f;prev=o
    time.sleep(4)
