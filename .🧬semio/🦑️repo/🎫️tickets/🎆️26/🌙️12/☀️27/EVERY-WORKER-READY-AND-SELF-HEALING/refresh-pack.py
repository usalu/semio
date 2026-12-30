"""🔄 Brings a machine's packed copy up to date without looking at the whole disk: lists the folders where it wrote since its last look (`<m>-look.json`), their parents and every new folder below, adds what is newer to the look, then pack-copy.py. Usage: refresh-pack.py <m05>"""
import collections,json,os,re,subprocess,sys,time
m=sys.argv[1];U=os.path.expanduser('~/.local/share/semio/unsealed-2026-12-29/');R='/Users/ueli/Documents/semio/';L=json.load(open(U+m+'-look.json'));env={**os.environ,'SEMIO_REPO_SELF_REINSTALL':'off'};H=os.path.dirname(os.path.abspath(__file__));skip={".git",".cache","node_modules","target","dist","📤️dist",".venv","__pycache__",".nx","🗑️generated","🗑generated","🤖️generated","🤖generated","⚡️cache",".DS_Store","test-results"};D=set();t0=time.time()
for p in L:
    d=os.path.dirname(p)
    for _ in range(3):
        D.add(d)
        if '/' not in d: break
        d=os.path.dirname(d)
since=max(w for z,w in L.values())-30*60000;todo=sorted(D);asked=set(todo);new=chg=0;again=collections.Counter()
while todo:
    c,todo=todo[:1200],todo[1200:];got=set()
    try:
        t=subprocess.run(['repo','fleet','mesh','call','g1-'+m,'listing','--input=-','--json','--language=en'],input=json.dumps({'dirs':c},ensure_ascii=False).encode(),capture_output=True,timeout=200,env=env,cwd=R).stdout.decode();rows=json.JSONDecoder().raw_decode(t[t.index('{"'):])[0]['result']['rows']
    except Exception: rows=[]
    for r in rows:
        got.add(r['dir'])
        for n,k,z,w in r.get('entries') or []:
            if n in skip: continue
            p=f"{r['dir']}/{n}" if r['dir'] else n
            if k=='f' and w>since and (p not in L or abs(L[p][1]-w)>2): new+=p not in L;chg+=p in L;L[p]=[z,w]
            elif k=='d' and p not in asked and not os.path.isdir(R+p): asked.add(p);todo.append(p)
    for d in c:
        if d not in got:
            again[d]+=1
            if again[d]<4: todo.append(d)
json.dump(L,open(U+m+'-look.json.part','w'),ensure_ascii=False);os.replace(U+m+'-look.json.part',U+m+'-look.json');print(time.strftime('%T'),m,len(asked),'folders; new',new,'changed',chg,'; no answer',sum(v>3 for v in again.values()),round(time.time()-t0),'s',flush=True)
subprocess.run([sys.executable,'-I',H+'/pack-copy.py',m,'all'])
