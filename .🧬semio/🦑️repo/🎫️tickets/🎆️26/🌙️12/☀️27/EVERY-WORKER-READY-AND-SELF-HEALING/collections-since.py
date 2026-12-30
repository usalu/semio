"""🧹️ The disk collections the healers started since a time, with their result. Reads the shared healing log only. Usage: collections-since.py <YYYY-MM-DD HH:MM:SS>"""
import json,glob,sys,time
t0=time.mktime(time.strptime(sys.argv[1],'%Y-%m-%d %H:%M:%S'))*1000;R=[]
for f in glob.glob('/Users/Shared/semio-store/v1/fleet/heal/audit/*.jsonl'):
    if '/._' in f: continue
    with open(f,'rb') as h:
        h.seek(0,2);h.seek(max(0,h.tell()-8_000_000))
        for l in h.read().decode(errors='replace').split('\n'):
            if '"collect-disk"' in l:
                try:d=json.loads(l)
                except ValueError: continue
                if d['atMs']>t0: R.append((d['atMs'],d['healer'],d['peer'],d['outcome'],str((d['notice'].get('params') or {}).get('error',''))[:210]))
for r in sorted(R): print(time.strftime('%H:%M:%S',time.localtime(r[0]/1000)),*r[1:])
