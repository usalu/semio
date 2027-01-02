"""🔄️ Takes the author's newest text into one of my stages right before a landing: reads every new file of the stage on the named Mac and, where it differs, lays the stage again with it, but only if nobody has touched that file there for ten minutes. Files the Mac does not have stay as they are. Says what came; changes nothing with --dry. Usage, from the checkout root: python3 -I refresh-stage.py <stage without -stage> <g1-mNN> [--dry]"""
import hashlib,json,os,subprocess,sys,tempfile,time
D=os.path.dirname(os.path.abspath(__file__));sys.path.insert(0,D);import ask_mac
n,m=sys.argv[1:3];S=os.path.expanduser('~/.local/share/semio/')+n+'-stage/';d=json.load(open(S+'stage.json',encoding='utf8'));h=lambda f:hashlib.sha256(open(f,'rb').read()).hexdigest()
if 'live-is-whole' not in d.get('laidBy',''):sys.exit('not mine')
P=[p for p,b in d['bases'].items() if b is None];R=ask_mac.read(m,P);T=tempfile.mkdtemp(dir=os.environ.get('REFRESH_DIR'));new={};wait=0
for p in P:
    r=R.get(p);f=S+'tree/'+p
    if not r or r['sha256']==h(f):continue
    old=(time.time()-r['mtimeMs']/1000)/60;a=set(open(f,encoding='utf8',errors='replace').read().split('\n'));b=set(r['data'].decode('utf8','replace').split('\n'));print(('TAKEN' if old>=10 else 'STILL WARM'),f'{old:.0f} min',r['sha256'][:8],f'+{len(b-a)} -{len(a-b)}',p[-100:])
    if old<10:wait+=1;continue
    g=os.path.join(T,r['sha256']);open(g,'wb').write(r['data']);new[p]=g
print(len(P),'new files,',len(new),'renewed,',wait,'still warm')
if wait:sys.exit(4)
if new and '--dry' not in sys.argv:
    full={}
    for i,p in enumerate(d['bases']):
        g=os.path.join(T,'keep%d'%i);f=S+'tree/'+p
        if p in new:full[p]=new[p]
        elif os.path.isfile(f):open(g,'wb').write(open(f,'rb').read());full[p]=g
        else:full[p]=None
    j=os.path.join(T,'set.json');json.dump(full,open(j,'w',encoding='utf8'),ensure_ascii=False);sys.exit(subprocess.run([sys.executable,'-I',os.path.join(D,'lay-set.py'),n,d.get('title') or n,j,'--anew']).returncode)
