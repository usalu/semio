#!/usr/bin/env python3
"""⏳️ Writes once a minute, for 14 hours, what waits for memory on every Mac: time, machine, count, longest wait, waits below 1 GB and their longest, grantable, free, swap. Reads only the published records."""
import glob,json,os,time
O=os.path.expanduser('~/.local/share/semio/rce-logs/20261231/waiters.tsv')
if not os.path.exists(O):open(O,'w').write('time\tmachine\twaiting\tlongest_s\tsmall\tsmall_longest_s\tgrantable_mb\tfree_mb\tswap_mb\treasons\n')
end=time.time()+14*3600
while time.time()<end:
    L=[]
    for f in sorted(glob.glob('/Users/Shared/semio-store/v1/origins/g1-*/waiters.json')):
        try:
            if time.time()-os.path.getmtime(f)>600:continue
            d=json.load(open(f));h=json.load(open(f.replace('waiters','host')))['memory']
        except Exception:continue
        g=d.get('longest') or [];s=[x for x in g if x.get('leastMegabytes',9e9)<1024]
        L.append('\t'.join(map(str,[time.strftime('%d %H:%M'),f.split('/')[-2],d.get('count',0),max([x['waitingSeconds'] for x in g] or [0]),len(s),max([x['waitingSeconds'] for x in s] or [0]),d.get('grantableMegabytes',''),h['availableMegabytes'],h['swapUsedMegabytes'],','.join(sorted({x['reason'] for x in g}))])))
    open(O,'a').write('\n'.join(L)+'\n');time.sleep(60)
