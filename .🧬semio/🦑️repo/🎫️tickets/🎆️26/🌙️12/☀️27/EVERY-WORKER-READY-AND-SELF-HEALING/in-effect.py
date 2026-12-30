"""✅️ On how many machines each landing is in effect. Product files are in effect when they arrived; tools only when the machine renewed its command tools after the arrival (`promotedAtMs` of its current version). One file per landing, the smallest that live still holds as it was landed, stands for the whole landing: a machine that holds an own text of another file of it is not seen. Reads only. Usage: in-effect.py [tools|all] [since 2026-12-30T00:00]"""
import os;os.environ['SEMIO_REPO_SELF_REINSTALL']='off'
import base64,collections,glob,hashlib,json,subprocess,sys,time
from concurrent.futures import ThreadPoolExecutor
W=sys.argv[1] if len(sys.argv)>1 else 'tools';T0=time.mktime(time.strptime(sys.argv[2] if len(sys.argv)>2 else time.strftime('%Y-%m-%dT00:00'),'%Y-%m-%dT%H:%M'));D=os.path.expanduser('~/.local/share/semio/');R='/Users/ueli/Documents/semio/'
M='m01 m02 m03 m06 m07 m08 m10 m11 m14 m15 m16 m17 m18 m20 m21 m22'.split();C='.🧬semio/🦑️repo/⚡️cache/implementation/b5e4440be21acca0/current.json';tool=lambda p:p.startswith('🧰️framework/') and any(x in p for x in('/📚️library/','/🏃️process/','/🤝️shared-worktree/'))
L=[];gone=[]
for r in glob.glob(D+'*rollback*'):
    t=os.path.getmtime(r)
    if t<T0:continue
    s=r.split('-rollback')[0];f=next((x for x in(s+'/stage.json',r+'/stage.json') if os.path.exists(x)),None)
    if not f:gone.append((t,os.path.basename(s),'no list'));continue
    P=[p for p in (json.load(open(f)).get('bases') or {}) if os.path.isfile(os.path.dirname(f)+'/tree/'+p)];k=any(tool(p) for p in P)
    if W=='tools' and not k:continue
    for z,p in sorted((os.path.getsize(os.path.dirname(f)+'/tree/'+p),p) for p in P if tool(p) or not k):
        h=hashlib.sha256(open(os.path.dirname(f)+'/tree/'+p,'rb').read()).hexdigest()
        if z<200000 and os.path.isfile(R+p) and hashlib.sha256(open(R+p,'rb').read()).hexdigest()==h:L.append((t,os.path.basename(s),p,h,k));break
    else:gone.append((t,os.path.basename(s),'every file changed since'))
L.sort();Q=[x[2] for x in L]+[C]
def ask(m):
    got={};todo=list(dict.fromkeys(Q))
    try:
        while todo:
            o=subprocess.run(['repo','fleet','mesh','call','g1-'+m,'read','--json','--language=en','--input=-'],input=json.dumps({'paths':todo},ensure_ascii=False).encode(),capture_output=True,timeout=80,cwd=R).stdout.decode(errors='replace');r=json.JSONDecoder().raw_decode(o[o.index('{"ok"'):])[0]['result'];n=len(todo)-len(r['rest'])
            if n<1 or len(r['rows'])!=n:return None
            got.update(zip(todo,r['rows']));todo=r['rest']
        return got
    except Exception:return None
with ThreadPoolExecutor(5) as x:A=dict(zip(M,x.map(ask,M)))
U={m:(json.loads(base64.b64decode(a[C]['base64']))['promotedAtMs'] if a and 'base64' in a[C] else None) for m,a in A.items()}
silent=[m for m in M if A[m] is None];N=len(M)-len(silent)
print(time.strftime('%d %b %H:%M'),'| answered',N,'of',len(M),'| no answer:',*(silent or ['none']));print('command tools renewed:',' '.join(f"{m} {time.strftime('%d.%H:%M',time.localtime(U[m]/1000))}" if U[m] else m+' ?' for m in M if m not in silent))
for t,s,p,h,k in L:
    here=[];wait=[];late=[];dark=[]
    for m in M:
        if A[m] is None:continue
        y=A[m].get(p) or {}
        if y.get('sha256')!=h:late.append(m)
        elif k and not U[m]:dark.append(m)
        elif k and not(U[m]>max(y['mtimeMs'],t*1000)):wait.append(m)
        else:here.append(m)
    print(time.strftime('%H:%M',time.localtime(t)),f'in effect on {len(here)} of {N}',s[:-6] if s.endswith('-stage') else s,'| there, tools older:' if wait else '',*wait,'| not there:' if late else '',*late,'| renewal not readable:' if dark else '',*dark)
print('not judged:',len(gone),collections.Counter(g[2] for g in gone).most_common(3),[g[1][:-6] for g in sorted(gone)][:12])
