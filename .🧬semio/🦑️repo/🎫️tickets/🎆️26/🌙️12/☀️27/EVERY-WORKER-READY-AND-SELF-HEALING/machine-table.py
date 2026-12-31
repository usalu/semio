"""📋️ One row per machine for the before/after table: ready, free disk, swap, sync round, files waiting, and how far it is behind live (median and 95th percentile of the time from publishing to applying, over its last up to 100 files, as it publishes them itself). Reads only. Usage: machine-table.py [--save <file>]"""
import json,os,sys,time
S='/Users/Shared/semio-store/v1/origins/';now=time.time();out=[]
def j(m,n):
    try:return json.load(open(f'{S}{m}/{n}.json'))
    except(OSError,ValueError):return {}
for m in sorted(os.listdir(S)):
    if m.startswith('.') or m=='g1-server':continue
    r,h,a,t=j(m,'ready'),j(m,'memory').get('host',{}),j(m,'activity'),j(m,'attest');fresh=bool(r) and now-r.get('updatedMs',0)/1000<1800;l=(t.get('latency')or{}).get('applyMs')or{}
    out.append(dict(machine=m[3:],fresh=fresh,ready=r.get('ready') if fresh else None,why='' if fresh and r.get('ready') else (f"record {round((now-r['updatedMs']/1000)/3600)} h old" if r and not fresh else 'no record' if not r else (r.get('refusal')or r.get('reason')or{}).get('code')),free=round(h.get('swapVolumeFreeMegabytes',0)/1024,1) if fresh else None,swap=h.get('swapUsedMegabytes') if fresh else None,round=round(a.get('turnMs',0)/1000,1) if fresh else None,waiting=(t.get('queue')or{}).get('incoming') if fresh else None,behind=round(l['p50']/6e4,1) if fresh and l.get('p50') else None,behind95=round(l['p95']/6e4,1) if fresh and l.get('p95') else None,samples=((t.get('latency')or{}).get('samples')or{}).get('apply')))
print(time.strftime('%d. %T'),'| machine | ready | free GiB | swap MB | round s | waiting | minutes behind: median / 95 % |')
for r in out:print('|',r['machine'],'|',r['ready'] if r['fresh'] else '–',r['why'],'|',r['free'],'|',r['swap'],'|',r['round'],'|',r['waiting'],'|',r['behind'],'/',r['behind95'],f"({r['samples']})",'|')
if '--save' in sys.argv:json.dump({'at':time.strftime('%Y-%m-%dT%T'),'rows':out},open(sys.argv[sys.argv.index('--save')+1],'w'),indent=1)
