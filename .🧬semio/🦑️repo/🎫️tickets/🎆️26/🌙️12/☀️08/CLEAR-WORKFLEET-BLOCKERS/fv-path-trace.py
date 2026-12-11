import os,sys,json,time
root='/Users/Shared/semio-store/v1/origins'
pat=sys.argv[1]; since=float(sys.argv[2])*1000 if len(sys.argv)>2 else 0
rows=[]
for o in sorted(os.listdir(root)):
    seg=os.path.join(root,o,'segments')
    if not os.path.isdir(seg): continue
    for f in os.listdir(seg):
        if not f.endswith('.jsonl') or f.startswith('._'): continue
        p=os.path.join(seg,f)
        if os.path.getmtime(p)*1000<since: continue
        for l in open(p,errors='replace'):
            if pat not in l: continue
            try: j=json.loads(l)
            except Exception: continue
            if j.get('path')!=pat: continue
            ms=int(j['hlc'].split('-')[0])
            if ms<since: continue
            rows.append((ms,o,j))
rows.sort(key=lambda r:r[0])
for ms,o,j in rows:
    print(time.strftime('%H:%M:%S',time.gmtime(ms/1000)),o,j.get('operation'),(j.get('sha256') or '')[:10],j.get('bytes'),'base='+str(j.get('base'))[:10],'hlc='+j['hlc'][:28],{k:j[k] for k in j if k not in('version','hlc','operation','path','sha256','bytes','base','executable')})
