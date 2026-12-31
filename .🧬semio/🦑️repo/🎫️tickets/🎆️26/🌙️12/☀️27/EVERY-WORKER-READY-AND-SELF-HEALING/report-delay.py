"""⏳️ How long the sync of each machine takes between the start of a report (the time inside) and its arrival in the store (the time of the file on the hub), and whether new code was waiting there at that moment. Reads only. The clocks may differ by some seconds; the activity report, written at once, shows by how much. Usage: report-delay.py <minutes>"""
import collections,glob,json,os,statistics as S,sys,time
B='/Users/Shared/semio-store/v1/origins/';seen={};r=collections.defaultdict(list);end=time.time()+60*float(sys.argv[1])
while time.time()<end:
    for f in glob.glob(B+'g1-m*/attest.json')+glob.glob(B+'g1-m*/activity.json'):
        try:s=os.stat(f);k=(s.st_mtime_ns,s.st_ino)
        except OSError:continue
        if seen.get(f)==k:continue
        first=f not in seen;seen[f]=k
        try:d=json.load(open(f))
        except (OSError,ValueError):continue
        r[(f.split('/')[-2],os.path.basename(f)[:3])].append((s.st_mtime-d['wallMs']/1000,d.get('pending') is not None))
    time.sleep(1)
print('machine | clock and write (activity, median s) | report: count, median s, longest s | with new code waiting: count, median s | without: count, median s')
for m in sorted({k[0] for k in r}):
    a=[x for x,_ in r[(m,'act')]];t=r[(m,'att')];w=[x for x,p in t if p];o=[x for x,p in t if not p];q=lambda v:'%d, %.1f'%(len(v),S.median(v)) if v else '-'
    if t:print(m,'| %.1f'%S.median(a) if a else '| -','| %s, %.1f'%(q([x for x,_ in t]),max(x for x,_ in t)),'|',q(w),'|',q(o))
