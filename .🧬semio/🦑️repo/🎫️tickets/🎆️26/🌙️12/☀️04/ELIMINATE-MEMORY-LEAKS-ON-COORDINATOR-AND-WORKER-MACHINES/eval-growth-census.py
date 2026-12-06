"""🧫️ Samples every bun-eval repo command in the fleet memory mirrors and reports per-process megabyte growth."""
import json,glob,sys,time
root,samples,interval=sys.argv[1],int(sys.argv[2]),int(sys.argv[3])
seen={}
for i in range(samples):
    for f in glob.glob(root+'/*/memory.json'):
        try:d=json.load(open(f))
        except Exception:continue
        for r in d.get('tree') or []:
            if 'inflateRawSync' in r['command']:seen.setdefault((f.split('/')[-2],r['pid']),[]).append((r['elapsedSeconds'],r['megabytes']))
    if i<samples-1:time.sleep(interval)
for (m,p),v in sorted(seen.items()):
    if len(v)>1:print(f"{m:9} {p:>8} age={v[-1][0]:>6}s first={v[0][1]:>5} max={max(x[1] for x in v):>5} last={v[-1][1]:>5} delta={v[-1][1]-v[0][1]:+5} n={len(v)}")
