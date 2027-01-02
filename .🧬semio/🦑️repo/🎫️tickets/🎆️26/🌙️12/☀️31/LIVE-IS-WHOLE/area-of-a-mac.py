"""🗺️ Reads what one Mac wrote since a time, from the secured copies on the hub: the newest text of each file whose path contains one of the words, whether live has another text, and which files they name that neither live nor this work has. Writes the set as JSON (path to copy). Reads only. Usage, from the checkout root: python3 -I area-of-a-mac.py <g1-mNN> <YYYY-MM-DDTHH:MM> <out.json> <word>…"""
import glob,hashlib,json,os,re,sys,time
m,since,out,*W=sys.argv[1:];K=os.path.expanduser('~/.local/share/semio/own-texts-secured/')+m+'/';t0=time.mktime(time.strptime(since,'%Y-%m-%dT%H:%M'));N={}
for f in glob.glob(K+'*.path'):
    t=open(f,encoding='utf8',errors='replace').read();p=t.split('\n')[0].strip();x=re.search(r'(\d\d)\.(\d\d)\.(\d{4}) (\d\d):(\d\d)',t)
    if not x or '🎫️tickets' in p or not any(w in p for w in W):continue
    w=time.mktime(tuple(map(int,(x[3],x[2],x[1],x[4],x[5],0,0,0,-1))))
    if p not in N or w>N[p][0]:N[p]=(w,f[:-5])
N={p:v for p,v in N.items() if v[0]>=t0};h=lambda f:hashlib.sha256(open(f,'rb').read()).hexdigest();same=[p for p,v in N.items() if os.path.isfile(p) and h(p)==h(v[1])]
for p in same:del N[p]
there=lambda p:p in N or os.path.isfile(p);absent=[]
for p,(w,f) in N.items():
    d=os.path.dirname(p);t=open(f,encoding='utf8',errors='replace').read();want=set()
    if p.endswith('.rs'):want=set(re.findall(r'#\[path\s*=\s*"([^"]+)"\]',t))|set(re.findall(r'include_(?:str|bytes)!\(\s*"([^"]+)"',t))
    elif p.endswith(('.ts','.tsx')):want=set(re.findall(r'(?:from|import)\s*\(?\s*"(\.{1,2}/[^"?]+)"',t))
    elif p.endswith('Cargo.toml'):want={x+'/Cargo.toml' for x in re.findall(r'^[\w-]+\s*=\s*\{[^}\n]*?path\s*=\s*"([^"]+)"',t,re.M)}
    for w_ in want:
        q=os.path.normpath(os.path.join(d,w_))
        if not(there(q) or any(there(q+e) for e in('.ts','.tsx','/index.ts'))) and w_ not in('.','..'):absent.append((q,p))
new=[p for p in N if not os.path.isfile(p)];print(len(N),'texts:',len(new),'new,',len(N)-len(new),'change live;',len(same),'same as live; newest',time.strftime('%d. %H:%M',time.localtime(max([v[0] for v in N.values()] or [0]))),'; packages',sum(p.endswith('Cargo.toml') for p in N))
for q,p in sorted(set(absent)):print('  ABSENT',q[-95:],'| by',p[-60:])
json.dump({p:v[1] for p,v in N.items()},open(out,'w',encoding='utf8'),ensure_ascii=False)
