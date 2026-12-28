"""🗺️ Shows which machine has each file the interface lacks right now, all in one question per machine; with --fetch creates those that exist in ONE version only (or in the version of the machine whose importer equals live's). Usage: who-has.py [--fetch]"""
import json,os,re,sys,subprocess,hashlib,base64,time
from concurrent.futures import ThreadPoolExecutor,as_completed
os.environ['SEMIO_REPO_SELF_REINSTALL']='off';T=os.path.dirname(os.path.abspath(__file__));H=os.path.expanduser('~/');R=H+'.local/share/semio/repo/g/f13dd8e56ed6eba9e05594ab897762c9965f540b17ab90b03841f32c0117909f/repo';B=H+'Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun';E='🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/'
r=subprocess.run(['nice',B,T+'/ui-bundle-check.ts'],capture_output=True,text=True,timeout=90);o=r.stdout+r.stderr;need={}
for q,i in re.findall(r'Could not resolve: "(\.[^"]+)" <- (\S.*)',o):
    i=i.strip();i=i if os.path.exists(i) else E+i;p=os.path.normpath(os.path.join(os.path.dirname(i),q))
    if os.path.exists(i) and not os.path.exists(p):need.setdefault(p,i)
if not need:print('nothing missing' if ' bundles' in o and 'FAILS' not in o else o[-500:]);sys.exit(0)
I=sorted(set(need.values()));P=list(need)+I;live={i:hashlib.sha256(open(i,'rb').read()).hexdigest() for i in I};A={}
def ask(m):
    try:
        o=subprocess.run([R,'fleet','mesh','call',m,'read','--json','--language=en','--input='+json.dumps({'paths':P},ensure_ascii=False)],capture_output=True,text=True,timeout=120).stdout;assert '\ufffd' not in o;r=json.loads(o[o.index('{'):]);return m,{x['path']:x for x in r.get('data',r).get('result',r)['rows'] if x.get('sha256')}
    except Exception as e:return m,None
with ThreadPoolExecutor(6) as x:
    for f in as_completed([x.submit(ask,'g1-m%02d'%i) for i in(18,7,10,22,11,21,15,16,20,14,17,2,3,8)]):m,v=f.result();A[m]=v
print('no answer',[m for m in A if A[m] is None])
for p,i in need.items():
    V={}
    for m,v in A.items():
        if v and p in v:V.setdefault(v[p]['sha256'],[]).append(m)
    s=[m for m,v in A.items() if v and v.get(i,{}).get('sha256')==live[i] and p in v];print(p[-64:],{k[:6]:v for k,v in V.items()} or 'NOBODY','| importer as live and has it:',s,flush=True)
    pick=next(iter(V)) if len(V)==1 else A[s[0]][p]['sha256'] if s else None
    if '--fetch' in sys.argv and pick:
        m=V[pick][0];b=base64.b64decode(A[m][p]['base64']);assert hashlib.sha256(b).hexdigest()==pick;os.makedirs(os.path.dirname(p),exist_ok=True);t=p+'.tmp-main';open(t,'wb').write(b)
        try:os.link(t,p);print('   ',time.strftime('%T'),'LIVE from',m)
        except FileExistsError:print('    already there')
        finally:os.unlink(t)
