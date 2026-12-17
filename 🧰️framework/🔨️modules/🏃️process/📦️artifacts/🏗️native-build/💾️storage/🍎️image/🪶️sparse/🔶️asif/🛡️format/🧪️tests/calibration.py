import json,sys
rows=json.load(sys.stdin)
out={}
for row in rows:
 c,h=row['calibration'],row['host']
 ok=c is not None and h['platform']=='darwin' and all(h[a]==c[b] for a,b in [('release','darwinRelease'),('filesystemBytes','filesystemBytes')])
 out[row['id']]={'peakBirthBytes':c['peakBirthBytes'],'hostFloorBytes':c['hostFloorBytes']} if ok else None
print(json.dumps(out))
