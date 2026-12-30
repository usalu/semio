"""🏃️ First, short look at a worker that has just come back: lists only the folders in which that machine itself published something in the last weeks (and what is new below them), then picks its likely own edits. Reads the worker only. Usage: m13-quick.py <m13> <mark> [dry]"""
import glob,json,os,subprocess,sys,time
S=os.path.expanduser('~/.local/share/semio/');T=os.path.dirname(os.path.abspath(__file__));m,x=sys.argv[1:3];Q=S+'hub-slots/';a=S+f'{m}-listing-{x}/';os.makedirs(a,exist_ok=True);E=[]
for g in glob.glob(f'/Users/Shared/semio-store/v1/origins/g1-{m}/segments/*.jsonl'):
    if '/._' in g: continue
    for l in open(g,errors='replace'):
        try:e=json.loads(l)
        except ValueError: continue
        if e.get('path') and e.get('hlc'): E.append((e['hlc'],e['path']))
E.sort(reverse=True);order=[];seen=set()
for _,p in E:
    d=p.rsplit('/',1)[0] if '/' in p else ''
    if d not in seen: seen.add(d);order.append(d)
print(time.strftime('%H:%M:%S'),len(E),'own events, newest',time.strftime('%d. %H:%M',time.localtime(int(E[0][0][:13])/1000)) if E else '-',len(order),'folders',flush=True)
known=set()
for d in order:
    while d: 
        known.add(d);d=d.rsplit('/',1)[0] if '/' in d else ''
if len(sys.argv)>3: raise SystemExit
skip={".git",".cache","node_modules","target","dist","📤️dist",".venv","__pycache__",".nx","🗑️generated","🗑generated","🤖️generated","🤖generated","⚡️cache",".DS_Store"};hub=set()
F={};todo=order[:30000];asked=set(todo)|known;env={**os.environ,'SEMIO_REPO_SELF_REINSTALL':'off'};bad=0
while todo:
    c,todo=todo[:1000],todo[1000:]
    while [n for n in('quiet','quiet-g1-'+m) if os.path.exists(Q+n)]: time.sleep(5)
    try:
        t=subprocess.run(['repo','fleet','mesh','call','g1-'+m,'listing','--input=-','--json','--language=en'],input=json.dumps({'dirs':c},ensure_ascii=False).encode(),capture_output=True,timeout=150,env=env,cwd='/Users/ueli/Documents/semio').stdout.decode();R=json.JSONDecoder().raw_decode(t[t.index('{"'):])[0]['result'];bad=0
    except Exception as e:
        bad+=1;print('again',type(e).__name__,flush=True);todo=c+todo;time.sleep(5)
        if bad>40: raise SystemExit('no answer any more')
        continue
    got=set()
    for r in R['rows']:
        got.add(r['dir'])
        for n,k,z,w in r.get('entries') or []:
            if n in skip: continue
            p=f"{r['dir']}/{n}" if r['dir'] else n
            if k=='f': F[p]=[z,w]
            elif k=='d' and p not in asked and not os.path.isdir('/Users/ueli/Documents/semio/'+p): asked.add(p);todo.append(p)
    if got: todo+=[q for q in c if q not in got]
    print(time.strftime('%H:%M:%S'),len(F),'files,',len(todo),'folders left',flush=True)
json.dump({"dirs":[],"files":F,"other":[],"errors":[],"left":{}},open(a+'walk-whole.json','w'),ensure_ascii=False);D=f'{m}-unpublished-likely-own-2026-12-29';os.makedirs(S+D,exist_ok=True)
if not os.path.exists(S+D+'/manifest.tsv'): open(S+D+'/manifest.tsv','w').write('path\tsha256\tbytes\tmtime_ms\tsha256_live\tclass\tstate\n')
sys.exit(subprocess.run([sys.executable,'-I',T+'/likely-own.py',m,D,a+'walk-whole.json',x],env={**os.environ,'ONLY_DIFFERENT':'1','SINCE_MS':str(int(time.mktime((2026,12,1,0,0,0,0,0,-1))*1000))}).returncode)
