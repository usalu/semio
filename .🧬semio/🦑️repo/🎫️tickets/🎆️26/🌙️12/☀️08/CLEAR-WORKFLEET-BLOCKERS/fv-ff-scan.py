import os,json,time,re
root='/Users/Shared/semio-store/v1/origins'
cut=time.time()-3*3600
pat=re.compile('bestest-[69]00FF')
for o in sorted(os.listdir(root)):
    seg=os.path.join(root,o,'segments')
    if not os.path.isdir(seg): continue
    c={}
    for f in os.listdir(seg):
        p=os.path.join(seg,f)
        if not f.endswith('.jsonl') or f.startswith('._') or os.path.getmtime(p)<cut: continue
        for l in open(p,errors='replace'):
            if not pat.search(l): continue
            try: j=json.loads(l)
            except Exception: continue
            k=j.get('operation','?')+' '+time.strftime('%H:%M',time.gmtime(int(j['hlc'].split('-')[0])/1000))
            c[k]=c.get(k,0)+1
    if c: print(o,c)
