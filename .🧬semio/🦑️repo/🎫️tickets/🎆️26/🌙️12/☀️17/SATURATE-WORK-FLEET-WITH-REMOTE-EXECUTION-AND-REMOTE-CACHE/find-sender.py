"""🔎️ Finds who has a file that live's importer names and lacks: asks the machines for importer and file, prints whose importer equals live's. Usage: find-sender.py <importer> <missing path> [machine…]"""
import json,os,sys,subprocess,hashlib,base64,time
from concurrent.futures import ThreadPoolExecutor,as_completed
os.environ['SEMIO_REPO_SELF_REINSTALL']='off';R=os.path.expanduser('~/.local/share/semio/repo/g/f13dd8e56ed6eba9e05594ab897762c9965f540b17ab90b03841f32c0117909f/repo');P=[os.path.normpath(p) for p in sys.argv[1:3]];M=sys.argv[3:] or ['g1-m%02d'%i for i in(18,10,11,22,20,16,21,7,15,14)];L=hashlib.sha256(open(P[0],'rb').read()).hexdigest()
def ask(m):
    try:
        o=subprocess.run([R,'fleet','mesh','call',m,'read','--json','--language=en','--input='+json.dumps({'paths':P},ensure_ascii=False)],capture_output=True,text=True,timeout=90).stdout;assert '\ufffd' not in o,'damaged reply';r=json.loads(o[o.index('{'):]);return m,{x['path']:x for x in r.get('data',r).get('result',r)['rows'] if x.get('sha256')}
    except Exception as e:return m,type(e).__name__
with ThreadPoolExecutor(5) as x:
    for f in as_completed([x.submit(ask,m) for m in M]):
        m,r=f.result()
        if isinstance(r,str):print(m,r,flush=True);continue
        i,q=r.get(P[0]),r.get(P[1]);print(m,'importer = live' if i and i['sha256']==L else 'other importer','| HAS IT '+q['sha256'][:8]+time.strftime(' %d %T',time.localtime(q['mtimeMs']/1000)) if q else '| lacks it',flush=True)
