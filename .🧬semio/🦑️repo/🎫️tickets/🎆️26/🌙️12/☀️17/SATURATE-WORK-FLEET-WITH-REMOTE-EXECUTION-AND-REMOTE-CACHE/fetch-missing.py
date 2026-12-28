"""🧲️ Fetches files that a live importer needs and live lacks: asks all machines, follows relative imports on the sender, and puts the set live create-only when the sender's version has no rival and no path was ever in git. Usage: fetch-missing.py <importer> <specifier> [...]"""
import json,subprocess,os,base64,hashlib,re,time,sys
from concurrent.futures import ThreadPoolExecutor
os.environ['SEMIO_REPO_SELF_REINSTALL']='off';h=lambda b:hashlib.sha256(b).hexdigest();N=os.path.normpath;J=os.path.join;D=os.path.dirname
R=os.path.expanduser('~/.local/share/semio/repo/g/f13dd8e56ed6eba9e05594ab897762c9965f540b17ab90b03841f32c0117909f/repo')
M=['g1-m%02d'%i for i in (1,2,3,6,7,8,10,11,14,15,16,17,18,20,21,22)]
def read(m,P):
    try:
        o=subprocess.run([R,'fleet','mesh','call',m,'read','--json','--language=en','--input='+json.dumps({'paths':P},ensure_ascii=False)],capture_output=True,text=True,timeout=80).stdout;assert '\ufffd' not in o,'damaged reply, ask again';r=json.loads(o[o.index('{'):]);return m,{x['path']:x for x in r.get('data',r).get('result',r)['rows']}
    except Exception:return m,None
def everybody(P):
    with ThreadPoolExecutor(5) as x:return dict(x.map(lambda m:read(m,P),M))
imp=sys.argv[1];want=[N(J(D(imp),s)) for s in sys.argv[2:]];live=h(open(imp,'rb').read());A=everybody([imp]+want)
print('no answer:',[m for m in M if A[m] is None])
who=[m for m in M if A[m] and all((A[m].get(p) or {}).get('sha256') for p in want)]
S=[m for m in who if (A[m].get(imp) or {}).get('sha256')==live] or who
if not S:print('NOBODY HAS IT',{m:(A[m].get(want[0]) or {}).get('error') for m in M if A[m]});sys.exit(3)
s=min(S,key=lambda m:A[m][want[0]]['mtimeMs']);print('sender',s,'of',who);got={p:A[s][p] for p in want};todo=list(want);extra=[]
while todo:
    nx=[]
    for p in todo:
        if p.endswith(('.ts','.tsx','.mjs','.mts')):
            for q in re.findall(r'(?:from|import)\s*\(?\s*"(\.[^"]+)"',base64.b64decode(got[p]['base64']).decode('utf8','replace')):
                q=N(J(D(p),q))
                if q not in got and not os.path.exists(q) and q not in nx:nx.append(q)
    if nx:
        r=read(s,nx)[1] or {}
        for q in nx:
            if not (r.get(q) or {}).get('sha256'):print('MISSING ON SENDER TOO',q);sys.exit(4)
            got[q]=r[q];extra.append(q)
    todo=nx
if extra:
    for m,a in everybody(extra).items():
        if a and A[m] is not None:A[m].update(a)
bad=[(m,p[-60:],A[m][p]['sha256'][:8]) for m in M if A[m] for p in got if (A[m].get(p) or {}).get('sha256') not in (None,got[p]['sha256'])]
bad+=[('git',p[-60:]) for p in got if subprocess.run(['git','-c','core.quotepath=off','log','--oneline','-n1','--',p],capture_output=True,text=True,env={**os.environ,'GIT_OPTIONAL_LOCKS':'0'}).stdout.strip()]
if bad:print('STOP, rivals or deleted before:',bad);sys.exit(5)
for p in reversed(list(got)):
    b=base64.b64decode(got[p]['base64']);assert h(b)==got[p]['sha256']
    if os.path.exists(p):print('already there',h(open(p,'rb').read())==h(b),p[-70:]);continue
    os.makedirs(D(p),exist_ok=True);t=p+'.tmp-main';open(t,'wb').write(b)
    try:os.link(t,p);print(time.strftime('%T'),'LIVE',h(b)[:8],p[-90:])
    finally:os.unlink(t)
f=J(D(os.path.abspath(__file__)),'coordinator-day-2026-12-26.md');open(f,'a').write('- '+time.strftime('%H:%M')+' fetch-missing: from '+s+' live: '+', '.join(p[-70:]+' '+got[p]['sha256'][:8] for p in got)+'\n')
