"""🐾️ What the files one Mac sent in the last hours name and live lacks: takes the journals of that Mac, reads live's text of each file it sent (Rust, TypeScript), lists every named file that is not there and in none of my held stages, fetches it from the same Mac with all it names in turn, and says how long it has been quiet. Writes path → copy as JSON for lay-set.py, the quiet ones only. Usage, from the checkout root: python3 -I absent-of-sender.py <g1-mNN> <hours> <working folder>"""
import glob,json,os,re,sys,time
D=os.path.dirname(os.path.abspath(__file__));sys.path.insert(0,D);import ask_mac
m,H,T=sys.argv[1],float(sys.argv[2]),sys.argv[3];os.makedirs(T,exist_ok=True);R=os.path.expanduser('~/.local/share/semio/');sent=set()
for f in glob.glob('/Users/Shared/semio-store/v1/origins/'+m+'/segments/*.jsonl'):
    for l in open(f,encoding='utf8',errors='replace'):
        try:r=json.loads(l)
        except ValueError:continue
        if time.time()-int(r['hlc'].split('-')[0])/1000<H*3600 and r['path'].endswith(('.rs','.ts','.tsx','Cargo.toml')) and '🎫️tickets' not in r['path'] and os.path.isfile(r['path']):sent.add(r['path'])
held={p for s in glob.glob(R+'*-stage/stage.json') for d in[json.load(open(s,encoding='utf8'))] if 'live-is-whole' in str(d.get('laidBy')) for p in d['bases']}
def names(p,t):
    d=os.path.dirname(p)
    if p.endswith('.rs'):w=re.findall(r'^\s*#\[(?:cfg_attr\([^\]]*?,\s*)?path\s*=\s*"([^"]+\.rs)"',t,re.M)+re.findall(r'include_(?:str|bytes)!\(\s*"([^"]+)"',t)
    elif p.endswith('Cargo.toml'):w=[x+'/Cargo.toml' for x in re.findall(r'^[\w-]+\s*=\s*\{[^}\n]*?path\s*=\s*"([^"]+)"',t,re.M)]
    else:w=re.findall(r'(?:from|import)\s*\(?\s*"(\.{1,2}/[^"?\n]+)"',t)
    return {os.path.normpath(os.path.join(d,x)) for x in w if not x.endswith('/') and not set(x)&set('$\\{}*') and x.strip('./')}
there=lambda p:any(os.path.isfile(p+e) for e in('','.ts','.tsx','/index.ts')) or os.path.isdir(p);want={};[want.setdefault(x,p) for p in sent for x in names(p,open(p,encoding='utf8',errors='replace').read()) if not there(x) and x not in held];S={};none=[];q=sorted(want)
while q:
    G=ask_mac.read(m,q,large=True);nxt=set()
    for p in q:
        r=G.get(p)
        if not r or 'data' not in r:none.append(p);continue
        S[p]=r
        for x in names(p,r['data'].decode('utf8','replace')):
            if not there(x) and x not in S and x not in held and x not in none:nxt.add(x);want.setdefault(x,p)
    q=sorted(nxt-set(S))
out={}
for p,r in sorted(S.items()):
    a=(time.time()-r['mtimeMs']/1000)/60;g=os.path.join(T,r['sha256']);open(g,'wb').write(r['data']);print('QUIET' if a>=10 else 'WARM ',f'{a:5.0f} min',r['sha256'][:8],p[-100:],'| by',want[p][-50:]);out.update({p:g} if a>=10 else {})
for p in none:print('NOT THERE EITHER',p[-100:],'| by',want[p][-60:])
json.dump(out,open(os.path.join(T,'quiet.json'),'w',encoding='utf8'),ensure_ascii=False);print(len(sent),'files sent,',len(S),'named and absent,',len(out),'quiet,',len(none),'not on the Mac')
