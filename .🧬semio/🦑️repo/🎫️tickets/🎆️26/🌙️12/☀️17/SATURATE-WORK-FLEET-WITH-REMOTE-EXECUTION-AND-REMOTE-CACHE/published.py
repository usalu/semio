"""📤️ Shows which paths of landed stages the hub has not published: a path counts only when a journal segment of g1-server written since the landing names it. Usage: published.py <stage> [...] [--again: rewrites the missing new files with the same content so that the sync sees them once more]"""
import json,os,sys,glob,time
H=os.path.expanduser('~/.local/share/semio/');O='/Users/Shared/semio-store/v1/origins/g1-server';miss=[]
for s in [a for a in sys.argv[1:] if not a.startswith('--')]:
    j=json.load(open(H+s+'/stage.json'));D=set(j.get('deletes') or []);at=min([os.path.getmtime(H+s+'-rollback-'+d+'/rollback.json') for d in [time.strftime('%Y-%m-%d')] if os.path.exists(H+s+'-rollback-'+d+'/rollback.json')] or [time.time()-7200])-5
    F=[q for r,_,fs in os.walk(O) for q in (os.path.join(r,f) for f in fs if not f.endswith('.tmp')) if os.path.exists(q) and os.path.getmtime(q)>=at];seen=set();want=set(j['bases'])|D
    for f in F:
        with open(f,'rb') as h:
            h.seek(max(0,os.path.getsize(f)-60_000_000))
            for l in h:
                if b'"path"' not in l:continue
                try:e=json.loads(l)
                except ValueError:continue
                p=e.get('path');w=e.get('atMs') or e.get('ms') or e.get('time') or 0
                if p in want and (not isinstance(w,(int,float)) or w==0 or w>=at*1000):seen.add(p)
    m=[p for p in want if p not in seen];miss+=[(s,p) for p in m];print(s,len(want),'paths,',len(m),'not published;',sum(j['bases'].get(p,1) is None for p in m),'of them new,',sum(p in D for p in m),'deletes')
for s,p in miss[:12]:print('  ',p[-100:])
if '--again' in sys.argv:
    n=0
    for s,p in miss:
        if os.path.isfile(p):t=p+'.tmp-main';open(t,'wb').write(open(p,'rb').read());os.chmod(t,os.stat(p).st_mode&0o777);os.replace(t,p);n+=1
    print(time.strftime('%T'),'rewritten',n)
