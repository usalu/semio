"""🧩️ Reads several held stages as one: names files two of them change, files that a stage's Rust or TypeScript text names and neither live nor any of the stages has, and bases that live has left. Reads only the stages and the files they name, never the tree. Usage, from the checkout root: python3 -I sets-together.py <stage>…"""
import hashlib,json,os,re,sys
S=os.path.expanduser('~/.local/share/semio/');W={};gone=set();bad=0;h=lambda f:hashlib.sha256(open(f,'rb').read()).hexdigest()
for s in sys.argv[1:]:
    d=json.load(open(S+s+'/stage.json',encoding='utf8'))
    for p,b in d['bases'].items():
        f=S+s+'/tree/'+p;b=b.get('sha256') if isinstance(b,dict) else b;now=h(p) if os.path.isfile(p) else None
        if now!=b:bad+=1;print('LIVE MOVED',s,(b or 'new')[:8],'->',(now or 'absent')[:8],p[-110:])
        if p in W or p in gone:bad+=1;print('IN TWO',s,W.get(p,'deleted')[:60].replace(S,''),p[-110:])
        if os.path.isfile(f):W[p]=f
        else:gone.add(p)
there=lambda p:p in W or p not in gone and os.path.isfile(p);n=0
for p,f in W.items():
    d=os.path.dirname(p);t=open(f,encoding='utf8',errors='replace').read();want=set()
    if p.endswith('.rs'):want={m for m in re.findall(r'#\[path\s*=\s*"([^"]+)"\]',t)}|set(re.findall(r'include_(?:str|bytes)!\(\s*"([^"]+)"',t))
    elif p.endswith(('.ts','.tsx')):want=set(re.findall(r'(?:from|import)\s*\(?\s*"(\.{1,2}/[^"?]+)"',t))
    elif p.endswith('Cargo.toml'):want={x+'/Cargo.toml' for x in re.findall(r'\bpath\s*=\s*"([^"]+)"',re.sub(r'^\[(?:lib|\[?bin|\[?test).*?(?=^\[|\Z)','',t,flags=re.M|re.S))}
    for w in want:
        q=os.path.normpath(os.path.join(d,w));n+=1
        if not(there(q) or any(there(q+e) for e in('.ts','.tsx','/index.ts'))):bad+=1;print('ABSENT',w[:90],'| named by',p[-100:])
    for m in(re.finditer(r'^\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;',t,re.M) if p.endswith('.rs') else ()):
        if re.search(r'#\[path[^\]]*\]\s*(?:#\[[^\]]*\]\s*)*$',t[:m.start()]):continue
        b=d if os.path.basename(p) in('🦀️.rs','mod.rs','lib.rs') else p[:-3];n+=1
        if not any(there(x+'/'+m[1]+e) for x in(b,d) for e in('.rs','/mod.rs')):bad+=1;print('ABSENT mod',m[1],'| named by',p[-100:])
print(len(W),'files,',len(gone),'deletions,',n,'names read,',bad,'to look at')
