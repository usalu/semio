"""🪢️ Lists every content the save folders rely on and copies what only the store, git or the hub holds and no journal head names."""
import json,os,glob,hashlib,subprocess,collections,sys
ROOT='/Users/ueli/Documents/semio'; S=os.path.expanduser('~/.local/share/semio/'); STORE='/Users/Shared/semio-store/v1/'
OUT=S+'save-roots-2026-12-23/'; os.makedirs(OUT+'blobs',exist_ok=True)
SAVES=sorted(d for d in glob.glob(S+'unpublished-edits-*')+glob.glob(S+'m13-*')+glob.glob(S+'m07-unsent-*') if os.path.isdir(d))
def sha(f):
    h=hashlib.sha256()
    with open(f,'rb') as r:
        for b in iter(lambda:r.read(1<<20),b''): h.update(b)
    return h.hexdigest()
def blob(h): return f'{STORE}blobs/{h[:2]}/{h}'
def rows(o,key=None):
    if isinstance(o,dict):
        if isinstance(o.get('sha256'),str) and len(o['sha256'])==64: yield {'path':o.get('path',key),'sha256':o['sha256'],'git':o.get('git'),'state':o.get('state')}
        for k,v in o.items(): yield from rows(v,k)
    elif isinstance(o,list):
        for v in o: yield from rows(v)
heads={}
for seg in glob.glob(STORE+'origins/*/segments/*.jsonl'):
    for l in open(seg,errors='replace'):
        try: e=json.loads(l)
        except ValueError: continue
        k=(e.get('hlc',''),e.get('sha256'))
        if 'path' in e and k[0]>heads.get(e['path'],('',None))[0]: heads[e['path']]=k
named={h for _,h in heads.values() if h}
saved={}; relied=[]
for d in SAVES:
    for base,_,files in os.walk(d):
        for n in files:
            f=os.path.join(base,n)
            if os.path.islink(f): continue
            saved.setdefault(sha(f),f)
            if n.endswith(('.json','.jsonl')) and (base==d or n=='manifest.json'):
                try:
                    text=open(f,encoding='utf8').read()
                    docs=[json.loads(l) for l in text.splitlines() if l] if n.endswith('.jsonl') else [json.loads(text)]
                except (ValueError,UnicodeDecodeError): continue
                for doc in docs:
                    for r in rows(doc): relied.append((os.path.relpath(f,S),r))
out=[]; seen=set(); count=collections.Counter(); copied=0
for source,r in relied:
    h=r['sha256']; key=(source,r['path'],h)
    if key in seen: continue
    seen.add(key)
    row={'source':source,'path':r['path'],'sha256':h}
    if h in saved: row.update(where='saved',file=os.path.relpath(saved[h],S))
    else:
        data=None
        if os.path.exists(blob(h)): where='store'
        elif r.get('git') and subprocess.run(['git','cat-file','-e',r['git']],cwd=ROOT).returncode==0: where='git'
        elif r.get('path') and os.path.isfile(os.path.join(ROOT,r['path'])) and sha(os.path.join(ROOT,r['path']))==h: where='hub'
        else: where='missing' if r.get('state') in ('equal-hub','in-store','old-published','already-saved','in-git') else 'never-saved'
        if where in ('git','hub') or where=='store' and h not in named:
            if where=='store': data=open(blob(h),'rb').read()
            elif where=='git': data=subprocess.run(['git','cat-file','blob',r['git']],cwd=ROOT,capture_output=True).stdout
            else: data=open(os.path.join(ROOT,r['path']),'rb').read()
            if hashlib.sha256(data).hexdigest()!=h: where='missing'; data=None
        if data is not None:
            f=f'{OUT}blobs/{h[:2]}/{h}'; os.makedirs(os.path.dirname(f),exist_ok=True); open(f,'wb').write(data); copied+=len(data)
            saved[h]=f; row.update(where='saved',file=os.path.relpath(f,S))
        else: row.update(where=where)
    count[row['where']]+=1; out.append(row)
for h,f in saved.items(): out.append({'source':'file','sha256':h,'where':'saved','file':os.path.relpath(f,S)})
open(OUT+'roots.jsonl.new','w',encoding='utf8').write(''.join(json.dumps(r,ensure_ascii=False)+'\n' for r in out)); os.replace(OUT+'roots.jsonl.new',OUT+'roots.jsonl')
print('saves',len(SAVES),'relied rows',sum(count.values()),dict(count),'saved files',len(saved),'copied MB',copied>>20,'store-only still needed',len({r['sha256'] for r in out if r['where']=='store'}))
