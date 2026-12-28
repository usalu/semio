"""🧲️ Creates missing files from ONE named sender, with the relative TS/JSON imports they need, only where nothing exists and git saw no deletion. Usage: fetch-from-sender.py <machine> <path>…"""
import json,os,re,sys,subprocess,hashlib,base64,time
os.environ['SEMIO_REPO_SELF_REINSTALL']='off';R=os.path.expanduser('~/.local/share/semio/repo/g/f13dd8e56ed6eba9e05594ab897762c9965f540b17ab90b03841f32c0117909f/repo');m,todo=sys.argv[1],[os.path.normpath(p) for p in sys.argv[2:]];F={}
while todo:
    o=subprocess.run([R,'fleet','mesh','call',m,'read','--json','--language=en','--input='+json.dumps({'paths':todo},ensure_ascii=False)],capture_output=True,text=True,timeout=150).stdout;assert '\ufffd' not in o,'damaged reply, ask again';r=json.loads(o[o.index('{'):]);A={x['path']:x for x in r.get('data',r).get('result',r)['rows'] if x.get('sha256')};nx=[]
    for p in todo:
        if p not in A:print('NOT ON',m,p);sys.exit(4)
        b=base64.b64decode(A[p]['base64']);assert hashlib.sha256(b).hexdigest()==A[p]['sha256'];F[p]=b
        if p.endswith(('.ts','.tsx')):
            for q in re.findall(r'(?:from|import)\s*\(?\s*"(\.[^"]+)"',b.decode()):
                q=os.path.normpath(os.path.join(os.path.dirname(p),q))
                if not os.path.exists(q) and q not in F and q not in nx:nx.append(q)
    todo=nx
g=subprocess.run(['git','-c','core.quotepath=off','log','--diff-filter=D','--name-only','--format=','--since=2026-11-01','--']+list(F),capture_output=True,text=True,timeout=40,env={**os.environ,'GIT_OPTIONAL_LOCKS':'0'})
if g.returncode or g.stdout.strip():print('STOP, deletion check:',g.returncode,g.stdout.strip());sys.exit(5)
for p,b in reversed(list(F.items())):
    os.makedirs(os.path.dirname(p),exist_ok=True);t=p+'.tmp-main';open(t,'wb').write(b)
    try:os.link(t,p);print(time.strftime('%T'),'LIVE',len(b),p[-80:],flush=True)
    except FileExistsError:print('already there',open(p,'rb').read()==b,p[-80:])
    finally:os.unlink(t)
