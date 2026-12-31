"""📬️ Says for a list of paths which machines have them as the hub has them now. Usage (repo root): who-has.py [--ask] [--stage <stage name>] [--only m03,m15] <path>...
Published records first: a machine without waiting files that has read the hub's journal past these files and whose record is younger than the files by a minute has them (inferred); a content in its list of waiting files waits. With --ask every other machine gets ONE `read` over the mesh, which compares the checksum and is a measurement. Changes nothing anywhere.
`MISSING (refused)`: the mesh program of g1-m03 answers `refused` for a file that is not there and for one the sync does not share, and does not say which (tried on 31 December with a path that exists nowhere). For a path that is shared it means missing.
Exit 0: every machine asked for has all of them; 1: at least one lacks one or is unknown.
@see ./fleet-heals-itself-2026-12-30.md"""
import concurrent.futures,hashlib,json,os,subprocess,sys,time
S='/Users/Shared/semio-store/v1/origins/';A=sys.argv[1:];ask='--ask' in A;only=None;paths=[];i=0
while i<len(A):
    if A[i]=='--stage':
        i+=1;n=A[i];n=n if n.endswith('-stage') else n+'-stage'
        paths+=[p for p in json.load(open(os.path.expanduser('~/.local/share/semio/')+n+'/stage.json'))['bases'] if os.path.exists(p) and '🧪️' not in p]
    elif A[i]=='--only':i+=1;only={'g1-'+x for x in A[i].split(',')}
    elif A[i]!='--ask':paths.append(A[i])
    i+=1
paths=list(dict.fromkeys(paths));missing=[p for p in paths if not os.path.isfile(p)]
if missing or not paths:sys.exit('not on the hub: '+', '.join(missing) if missing else __doc__)
H={p:hashlib.sha256(open(p,'rb').read()).hexdigest() for p in paths};T=max(os.path.getmtime(p) for p in paths)
def rec(m,n):
    try:return json.load(open(S+m+'/'+n))
    except(OSError,ValueError):return None
def read(m):
    c=subprocess.run(['repo','fleet','mesh','call',m,'read','--input='+json.dumps({'paths':paths},ensure_ascii=False)],capture_output=True,text=True,timeout=120,env={**os.environ,'SEMIO_LANGUAGE':'en'})
    t=c.stdout
    for k in range(len(t)):
        if t[k]=='{':
            try:d=json.JSONDecoder().raw_decode(t[k:])[0]
            except ValueError:continue
            if 'rows' in d:return {r['path']:('has' if r.get('sha256')==H.get(r['path']) else 'OTHER TEXT' if 'sha256' in r else 'MISSING' if r['error']=='missing' else 'MISSING (refused)' if r['error']=='refused' else 'no answer: '+r['error']) for r in d['rows']}
    return {p:'no answer: '+((c.stderr or t).strip().split('\n')[-1][:140] or f'exit {c.returncode}') for p in paths}
def unread(a,until):
    """📖️ Whether the machine has not yet read an entry of the hub's journal that is as old as `until` or older: its queue then says nothing about these files."""
    c=(a.get('cursors')or{}).get('g1-server');d=S+'g1-server/segments/'
    if not c:return True
    for n in sorted(x for x in os.listdir(d) if x.endswith('.jsonl') and not x.startswith('._')):
        if int(n[:-6])<c['segment']:continue
        with open(d+n,'rb') as f:
            f.seek(c['bytes'] if int(n[:-6])==c['segment'] else 0)
            for l in f:
                try:e=json.loads(l)
                except ValueError:continue
                if e.get('path'):return int(e['hlc'].split('-')[0])/1000<=until+30
    return False
out={};todo=[]
for m in sorted(os.listdir(S)):
    a=rec(m,'attest.json');r=rec(m,'ready.json')
    if m=='g1-server' or only and m not in only or not a or not r or time.time()*1000-max(a['wallMs'],0)>6e5 or time.time()*1000-r['updatedMs']>9e5:continue
    q=a['queue'];b=q.get('blobs') or [];age=a['wallMs']/1000-T;late=unread(a,T)
    out[m]=(q['checkout'],{p:'WAITS' if H[p] in b else 'has (record)' if q['checkout']==0 and age>60 and not late else '?' for p in paths},'record')
    if ask and any(v=='?' or v=='WAITS' for v in out[m][1].values()):todo.append(m)
with concurrent.futures.ThreadPoolExecutor(4) as E:
    for m,v in zip(todo,E.map(lambda m:read(m),todo)):out[m]=(out[m][0],{p:v.get(p,'no answer') for p in paths},'read '+time.strftime('%T'))
print(time.strftime('%T'));bad=0
for k,p in enumerate(paths,1):print(f'{k:3} {H[p][:8]}',time.strftime('%T',time.localtime(os.path.getmtime(p))),p[-88:])
for m,(q,v,how) in out.items():
    g={}
    for k,p in enumerate(paths,1):g.setdefault(v[p],[]).append(k)
    ok=all(x.startswith('has') for x in g);bad+=not ok;print(('ok  ' if ok else 'NOT ')+m[3:],f'queue {q}',how,'|','; '.join(f'{s}: {",".join(map(str,l)) if len(g)>1 else "all"}' for s,l in g.items()))
sys.exit(1 if bad else 0)
