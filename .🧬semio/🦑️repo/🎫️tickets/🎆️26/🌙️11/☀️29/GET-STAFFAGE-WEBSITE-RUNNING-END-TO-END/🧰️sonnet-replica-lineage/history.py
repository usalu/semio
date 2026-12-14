import os,sys,json,glob,time,hashlib
V='/Volumes/semio-store/v1/'
target=sys.argv[1];days=int(sys.argv[2]) if len(sys.argv)>2 else 3
cut=time.time()-86400*days
rows=[]
for f in glob.glob(V+'origins/*/segments/*.jsonl'):
    try:
        if os.path.getmtime(f)<cut: continue
    except OSError: continue
    with open(f,'rb') as fh:
        for l in fh:
            if target.encode() not in l: continue
            try:e=json.loads(l)
            except Exception: continue
            if e.get('path')==target: rows.append(e)
rows.sort(key=lambda e:(int(e['hlc'].split('-',2)[0]),int(e['hlc'].split('-',2)[1])))
for e in rows:
    ms=int(e['hlc'].split('-',2)[0])
    print(time.strftime('%d %H:%M:%S',time.localtime(ms/1000)),e['hlc'].split('-',2)[2],e.get('operation'),(e.get('sha256') or '')[:8],'base',(e.get('base') or '-')[:8],e.get('bytes'))
