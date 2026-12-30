"""⚖️ Compares paths on every reachable machine with live by checksum. Reads only. Usage: sum-compare.py <path>… (or --machines=m08,m21 first)"""
import json,os,sys,subprocess,hashlib,time
from concurrent.futures import ThreadPoolExecutor
os.environ['SEMIO_REPO_SELF_REINSTALL']='off'
A=sys.argv[1:];M=['g1-m%02d'%i for i in(1,2,3,6,7,8,10,11,14,15,16,17,18,20,21,22)]
if A and A[0].startswith('--machines='):M=['g1-'+x for x in A.pop(0)[11:].split(',')]
P=[os.path.normpath(p) for p in A]
def ask(m):
    got,todo={},list(P)
    try:
      while todo:
        o=subprocess.run(['repo','fleet','mesh','call',m,'read','--json','--language=en','--input='+json.dumps({'paths':todo},ensure_ascii=False)],capture_output=True,text=True,timeout=50);r=json.loads(o.stdout[o.stdout.index('{'):]);a=r.get('data',r).get('result',r);got.update({x['path']:x for x in a['rows']});left=[p for p in todo if p not in got]
        if len(left)==len(todo):return m,'answers without '+str(len(left))+' of the asked files'
        todo=left
      return m,got
    except Exception as e:return m,type(e).__name__+' '+(o.stdout+o.stderr)[-160:].replace('\n',' ') if 'o' in dir() else type(e).__name__
with ThreadPoolExecutor(16) as x:R=list(x.map(ask,M))
for m,r in R:
    if isinstance(r,str):print('no answer',m,r)
for p in P:
    l=hashlib.sha256(open(p,'rb').read()).hexdigest()[:8]+time.strftime(' %d %H:%M',time.localtime(os.path.getmtime(p))) if os.path.exists(p) else 'ABSENT';V={}
    for m,r in R:
        if isinstance(r,str):continue
        q=r.get(p) or {};V.setdefault(q['sha256'][:8]+time.strftime(' %d %H:%M',time.localtime(q['mtimeMs']/1000)) if q.get('sha256') else 'lacks' if q.get('error') in('missing','not-found','absent') else 'NOT READ: '+str(q.get('error')),[]).append(m[3:])
    print('\n'+p,'\n  live',l);[print('  ',k,*v) for k,v in sorted(V.items())]
