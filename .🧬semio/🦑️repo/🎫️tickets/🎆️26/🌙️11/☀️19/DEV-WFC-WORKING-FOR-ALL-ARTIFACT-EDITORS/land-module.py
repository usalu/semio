import json,os,subprocess,base64,hashlib,glob,sys,shutil
apply=sys.argv[1]=='apply'; parts=sys.argv[2:]
env={**os.environ,'SEMIO_LANGUAGE':'en','SEMIO_OFFLOAD':'never'}
head={};seen={}
for f in glob.glob('/Volumes/semio-store/v1/origins/*/segments/*.jsonl'):
    for l in open(f,encoding='utf-8',errors='replace'):
        if any(p in l for p in parts):
            try: e=json.loads(l)
            except ValueError: continue
            p=e.get('path') or ''
            if not any(q in p for q in parts): continue
            seen.setdefault(p,set()).update({e.get('sha256'),e.get('base')})
            if p not in head or e['hlc']>head[p]['hlc']: head[p]=e
sha=lambda p:hashlib.sha256(open(p,'rb').read()).hexdigest() if os.path.exists(p) else None
todo=[]
for p,e in sorted(head.items()):
    h=sha(p)
    if e.get('sha256') is None: 
        if h: print('DELETED-ELSEWHERE',p)
        continue
    if h==e['sha256']: continue
    ok=h is None or h in seen[p]
    print('take' if ok else 'LOCAL-EDIT',e['hlc'][-9:],(h or 'absent')[:8],'->',e['sha256'][:8],p)
    if ok: todo.append((p,e))
print(len(head),'heads',len(todo),'to take')
if apply and todo:
    got={}
    for o in ('g1-server','g1-m07','g1-m10','g1-m17','g1-m22'):
        need=[p for p,e in todo if p not in got]
        if not need: break
        try:
            r=subprocess.run(['repo','fleet','mesh','call',o,'read','--input=-','--json'],input=json.dumps({'paths':need},ensure_ascii=False).encode(),capture_output=True,env=env,timeout=40)
            for x in json.loads(r.stdout)['result']['rows']:
                if x.get('base64') is None: continue
                b=base64.b64decode(x['base64'])
                if hashlib.sha256(b).hexdigest()==head[x['path']]['sha256']: got[x['path']]=(b,x['mtimeMs'])
        except Exception as ex: print(o,repr(ex)[:80])
    miss=[p for p,_ in todo if p not in got]
    if miss: print('INCOMPLETE, nothing written',*miss,sep='\n '); sys.exit(1)
    bk=os.path.expanduser('~/.cache/semio-backup-20261222/landdir')
    for p,(b,m) in got.items():
        if os.path.exists(p): os.makedirs(os.path.dirname(f'{bk}/{p}'),exist_ok=True); shutil.copy2(p,f'{bk}/{p}'); mode=os.stat(p).st_mode
        else: os.makedirs(os.path.dirname(p),exist_ok=True); mode=0o644
        q=p+'.tmp'; open(q,'wb').write(b); os.chmod(q,mode); os.utime(q,(m/1000,m/1000)); os.replace(q,p)
    print('written',len(got))
