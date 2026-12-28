"""📦️ Collects complete new Rust packages that live's workspaces name and lack: finds the machines that have each manifest, follows targets, `mod`, `#[path]`, `include…!` and path dependencies there, and writes `new-packages-<HHMM>-stage`. Whole packages only; anything incomplete is named and left out. Usage: fetch-packages.py"""
import json,os,re,sys,subprocess,hashlib,base64,time,tempfile
from concurrent.futures import ThreadPoolExecutor
os.environ['SEMIO_REPO_SELF_REINSTALL']='off';H=os.path.expanduser('~/.local/share/semio/');T=os.path.dirname(os.path.abspath(__file__));N=os.path.normpath;J=os.path.join;D=os.path.dirname
R=H+'repo/g/f13dd8e56ed6eba9e05594ab897762c9965f540b17ab90b03841f32c0117909f/repo';M=['g1-m%02d'%i for i in (18,21,22,11,10,7,15,16,1,2,6,8,14,17,20,3)]
gaps=[l.split('\t')[0] for l in subprocess.run(['python3','-I',T+'/cargo-gaps.py'],capture_output=True,text=True).stdout.split('\n') if 'Cargo.toml' in l];print(len(gaps),'manifests missing')
if not gaps:sys.exit(0)
def read(m,P):
    out={}
    for i in range(0,len(P),80):
        try:
            o=subprocess.run([R,'fleet','mesh','call',m,'read','--json','--language=en','--input='+json.dumps({'paths':P[i:i+80]},ensure_ascii=False)],capture_output=True,text=True,timeout=100).stdout;assert '\ufffd' not in o,'damaged reply, ask again';r=json.loads(o[o.index('{'):])
            for x in r.get('data',r).get('result',r)['rows']:
                if x.get('sha256'):b=base64.b64decode(x['base64']);assert hashlib.sha256(b).hexdigest()==x['sha256'];out[x['path']]=(b,x['mtimeMs'])
        except Exception as e:print('  ',m,type(e).__name__)
    return m,out
with ThreadPoolExecutor(4) as x:A=dict(x.map(lambda m:read(m,gaps),M))
def wants(p,t,root):
    d=D(p);w=[]
    if p.endswith('Cargo.toml'):
        w+=[(J(d,q),True) for q in re.findall(r'(?m)^\s*path\s*=\s*"([^"]+\.rs)"',t)]+[(J(d,q,'Cargo.toml'),True) for q in re.findall(r'\bpath\s*=\s*"([^"]+)"\s*[,}]',t) if not q.endswith('.rs')]
        if not re.search(r'(?m)^\s*path\s*=\s*"[^"]+\.rs"',t):w.append((J(d,'src/lib.rs'),True))
        if re.search(r'(?m)^\s*build\s*=\s*"([^"]+)"',t):w.append((J(d,re.search(r'(?m)^\s*build\s*=\s*"([^"]+)"',t)[1]),True))
    elif p.endswith('.rs'):
        c=re.sub(r'(?m)^\s*//.*$','',t)
        for a,n in re.findall(r'(?:#\[path\s*=\s*"([^"]+)"\]\s*(?:#\[[^\]]*\]\s*)*)?(?:pub(?:\([^)]*\))?\s+)?mod\s+([A-Za-z_]\w*)\s*;',c):
            if a:w.append((J(d,a),True))
            else:w.append((J(d,n+'.rs'),False))
        w+=[(J(d,q),True) for q in re.findall(r'include(?:_str|_bytes)?!\(\s*"([^"]+)"',c)]
    return [(N(q),s) for q,s in w]
F={};bad={};who={}
for g in gaps:
    have=[m for m in M if g in A[m]]
    if not have:bad[g]='on no machine';continue
    done=False
    for m in sorted(have,key=lambda m:-A[m][g][1]):
        S={g:A[m][g][0]};todo=[g];miss=[]
        for _ in range(12):
            nx=[]
            for p in todo:
                for q,s in wants(p,S[p].decode('utf8','replace'),g):
                    if q not in S and not os.path.exists(q) and q not in F and (q,s) not in nx:nx.append((q,s))
            if not nx:break
            r=read(m,[q for q,_ in nx])[1];todo=[]
            for q,s in nx:
                if q in r:S[q]=r[q][0];todo.append(q)
                elif s:miss.append(q)
        if not miss:F.update(S);who[g]=(m,len(S),[x for x in have if x!=m and A[x][g][0]!=A[m][g][0]]);done=True;break
        bad[g]=m+' lacks '+', '.join(q[-70:] for q in miss[:4])
    if done:bad.pop(g,None)
for g,v in who.items():print('COMPLETE',g[-95:],'from',v[0],v[1],'files; other text on',v[2])
for g,v in bad.items():print('INCOMPLETE',g[-95:],v)
dl=set(filter(None,subprocess.run(['git','-c','core.quotepath=off','log','--diff-filter=D','--name-only','--format=','--since=2026-11-01','--']+list(F),capture_output=True,text=True,env={**os.environ,'GIT_OPTIONAL_LOCKS':'0'}).stdout.split('\n'))) if F else set();print('files',len(F),'deleted before',[p[-80:] for p in dl])
if F and not dl:
    n='new-packages-'+time.strftime('%H%M')+'-stage';C=H+n+'/'
    for p,b in F.items():os.makedirs(D(C+'tree/'+p),exist_ok=True);open(C+'tree/'+p,'wb').write(b)
    json.dump({'version':1,'id':n,'lane':'main','title':'Complete new Rust packages that live names and lacks','bases':{p:None for p in F},'deletes':[]},open(C+'stage.json','w'),ensure_ascii=False,indent=1);print(time.strftime('%T'),'written',n)
