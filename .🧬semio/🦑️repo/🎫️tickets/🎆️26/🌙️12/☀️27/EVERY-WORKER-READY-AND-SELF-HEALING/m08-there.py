"""🧷 Do m08's unsent texts still stand in place there? Lists every folder of its new, edited and held files through the gate and compares name and size with the hub's copy: in place, changed, gone; norm counted apart. Gone names go to `m08-there-gone.json`. Usage: m08-there.py"""
import collections,json,os,subprocess,sys,time
U=os.path.expanduser('~/.local/share/semio/unsealed-2026-12-29/');R='/Users/ueli/Documents/semio/';W={};only=set(json.load(open(sys.argv[1]))) if len(sys.argv)>1 else None;t0=time.time()
for k in 'abc':
    for e in json.load(open(U+f'bring-m08/{k}.json')):
        try:W[e['path']]=(k,os.path.getsize(e['text']))
        except (OSError,KeyError): W[e['path']]=(k,None)
W={p:v for p,v in W.items() if only is None or p in only or '/' not in p}
D=sorted({os.path.dirname(p) for p in W});H={};ans=set();env={**os.environ,'SEMIO_REPO_SELF_REINSTALL':'off'}
for i in range(0,len(D),1500):
    for _ in range(4):
        c=[d for d in D[i:i+1500] if d not in ans]
        if not c: break
        try:
            t=subprocess.run(['repo','fleet','mesh','call','g1-m08','listing','--input=-','--json','--language=en'],input=json.dumps({'dirs':c},ensure_ascii=False).encode(),capture_output=True,timeout=120,env=env,cwd=R).stdout.decode()
            for r in json.JSONDecoder().raw_decode(t[t.index('{"'):])[0]['result']['rows']:
                ans.add(r['dir'])
                for n,k,z,w in r.get('entries') or []: H[(r['dir']+'/'+n).lstrip('/')]=(z,w)
        except Exception as e: print('no answer',type(e).__name__,flush=True)
C=collections.Counter();gone=[];other=[]
for p,(k,z) in W.items():
    d=os.path.dirname(p);s='folder not answered' if d not in ans else 'GONE' if p not in H else 'in place' if z is None or H[p][0]==z else 'other size'
    C[(k,'norm' if '📕️norm' in p else 'rest',s)]+=1
    if s=='GONE': gone.append(p)
    if s=='other size': other.append(p)
json.dump(other,open(U+'m08-there-other.json','w'),ensure_ascii=False);json.dump(gone,open(U+'m08-there-gone.json','w'),ensure_ascii=False)
print(time.strftime('%T'),len(W),'files in',len(D),'folders,',len(ans),'answered,',round(time.time()-t0),'s')
for x,n in sorted(C.items()): print('  ',*x,n)
[print('   GONE',p[-120:]) for p in gone[:8]]
