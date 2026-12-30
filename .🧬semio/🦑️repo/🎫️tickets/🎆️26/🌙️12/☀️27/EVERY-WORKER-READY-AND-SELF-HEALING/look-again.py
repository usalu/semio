"""👀️ A quick second look at a machine whose unsent files are known: lists the folders of those files, their parents and every folder below that neither the hub nor the list knows, and names what is new or written again since the last copy. Reads the machine only. Writes `<m><mark>-likely-own.json` for fast-save.py. Usage: look-again.py <m22> <mark> [words that come first, e.g. forms]"""
import json,os,subprocess,sys,time
S=os.path.expanduser('~/.local/share/semio/');U=S+'unsealed-2026-12-29/';m,x=sys.argv[1:3];first=sys.argv[3:];K={}
if os.path.exists(U+'g1-'+m+'.edits.json'):
    for p,v in json.load(open(U+'g1-'+m+'.edits.json'))['rows'].items(): K[p]=(v['bytes'],v['mtimeMs'])
if os.path.exists(U+m+'.saved.tsv'):
    for l in open(U+m+'.saved.tsv').read().split('\n')[1:]:
        c=l.split('\t')
        if len(c)>5 and (c[0] not in K or int(c[2])>K[c[0]][1]): K[c[0]]=(None,int(c[2]))
T=time.time();recent={p for p,v in K.items() if v[1]>(T-3*86400)*1000};D=set()
for p in recent:
    d=p.rsplit('/',1)[0] if '/' in p else ''
    for _ in range(3):
        D.add(d)
        if '/' not in d: break
        d=d.rsplit('/',1)[0]
skip={".git",".cache","node_modules","target","dist","📤️dist",".venv","__pycache__",".nx","🗑️generated","🗑generated","🤖️generated","🤖generated","⚡️cache",".DS_Store","test-results"};known={d for p in K for d in [p.rsplit('/',1)[0]] if '/' in p};todo=sorted(D);asked=set(todo);F={};env={**os.environ,'SEMIO_REPO_SELF_REINSTALL':'off'};bad=0
while todo:
    c,todo=todo[:1000],todo[1000:]
    while os.path.exists(S+'hub-slots/quiet-g1-'+m): time.sleep(5)
    try:t=subprocess.run(['repo','fleet','mesh','call','g1-'+m,'listing','--input=-','--json','--language=en'],input=json.dumps({'dirs':c},ensure_ascii=False).encode(),capture_output=True,timeout=120,env=env,cwd='/Users/ueli/Documents/semio').stdout.decode();R=json.JSONDecoder().raw_decode(t[t.index('{"'):])[0]['result']
    except Exception as e:
        bad+=1;todo=c+todo;time.sleep(5)
        if bad>8: raise SystemExit('no answer')
        continue
    got=set()
    for r in R['rows']:
        got.add(r['dir'])
        for n,k,z,w in r.get('entries') or []:
            p=f"{r['dir']}/{n}" if r['dir'] else n
            if n in skip: continue
            if k=='f': F[p]=(z,w)
            elif k=='d' and p not in asked and (p in known or not os.path.isdir('/Users/ueli/Documents/semio/'+p)): asked.add(p);todo.append(p)
    if got: todo+=[q for q in c if q not in got]
def live(p):
    try:s=os.stat('/Users/ueli/Documents/semio/'+p);return s.st_size,s.st_mtime*1000
    except OSError:return None
own={}
for p,(z,w) in F.items():
    k=K.get(p)
    if k and abs(k[1]-w)<2: continue
    l=live(p)
    if k or l is None or l[0]!=z or (w>(T-2*86400)*1000 and abs(l[1]-w)>120000): own[p]=[z,w]
json.dump({"dirs":[],"files":dict(sorted(own.items(),key=lambda r:(not any(q in r[0].lower() for q in first),-r[1][1]))),"other":[],"errors":[],"left":{}},open(S+m+x+'-likely-own.json','w'),ensure_ascii=False)
print(time.strftime('%H:%M:%S'),m,len(asked),'folders,',len(F),'files; new or written again since the last copy:',len(own),round(sum(v[0] for v in own.values())/1e6,1),'MB; above 1 MB:',sum(v[0]>1048576 for v in own.values()),'; newest',time.strftime('%H:%M',time.localtime(max([v[1] for v in own.values()] or [0])/1000)))
