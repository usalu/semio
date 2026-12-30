"""🕰️ Adds files written in an earlier span to a machine's look: lists the code folders whole through the gate, skips what live has with the same size and a time within two minutes, keeps names in `<m>-look.json`; then pack-copy.py fetches them. Usage: earlier-look.py <m05> <DD.HH:MM from> <DD.HH:MM to> <root> …"""
import json,os,subprocess,sys,time
m,a,b,*roots=sys.argv[1:];ms=lambda x:time.mktime((2026,12,int(x[:2]),int(x[3:5]),int(x[6:8]),0,0,0,-1))*1000;A,B=ms(a),ms(b);U=os.path.expanduser('~/.local/share/semio/unsealed-2026-12-29/');R='/Users/ueli/Documents/semio/';env={**os.environ,'SEMIO_REPO_SELF_REINSTALL':'off'};skip={".git",".cache","node_modules","target","dist","📤️dist",".venv","__pycache__",".nx","🗑️generated","🗑generated","🤖️generated","🤖generated","⚡️cache",".DS_Store","test-results"}
todo=list(roots);seen=set(todo);X={};n=0;t0=last=time.time();tries={}
while todo:
    c,todo=todo[:2000],todo[2000:];got=set()
    try:
        t=subprocess.run(['repo','fleet','mesh','call','g1-'+m,'listing','--input=-','--json','--language=en'],input=json.dumps({'dirs':c},ensure_ascii=False).encode(),capture_output=True,timeout=200,env=env,cwd=R).stdout.decode();rows=json.JSONDecoder().raw_decode(t[t.index('{"'):])[0]['result']['rows']
    except Exception: rows=[]
    for r in rows:
        got.add(r['dir'])
        for x,k,z,w in r.get('entries') or []:
            if x in skip or 'cache' in x and '⚡' in x: continue
            p=r['dir']+'/'+x
            if k=='d' and p not in seen: seen.add(p);todo.append(p)
            elif k=='f':
                n+=1
                if A<=w<B:
                    try:
                        s=os.stat(R+p)
                        if s.st_size==z and abs(s.st_mtime*1000-w)<=120000: continue
                    except OSError: pass
                    X[p]=[z,w]
    for d in c:
        if d not in got:
            tries[d]=tries.get(d,0)+1
            if tries[d]<4: todo.append(d)
    if time.time()-last>120: last=time.time();print(time.strftime('%T'),len(seen),'folders',len(todo),'to go',n,'files',len(X),'in the span',flush=True)
f=U+m+'-look.json';L=json.load(open(f));add={p:v for p,v in X.items() if p not in L};L.update(add);json.dump(L,open(f+'.part2','w'),ensure_ascii=False);os.replace(f+'.part2',f);print(time.strftime('%T'),'DONE',len(seen),'folders',n,'files',len(X),'in the span,',len(add),'new to the look; no answer',sum(v>3 for v in tries.values()),round(time.time()-t0),'s',flush=True)
subprocess.run([sys.executable,'-I',os.path.dirname(os.path.abspath(__file__))+'/pack-copy.py',m,'all'])
