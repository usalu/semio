import json,os,re,subprocess,sys,tomllib
from pathlib import Path
R=Path('/Users/ueli/Documents/semio'); os.chdir(R)
files=subprocess.run(['git','ls-files','-z','--','*.rs','*Cargo.toml','*.ts','*.tsx','*.mjs','*.js','*.json','*📋️project.json'],capture_output=True).stdout.decode().split('\0')[:-1]
have={f for f in files if os.path.isfile(f) and not f.startswith('.🧬semio/') and not (os.path.basename(f) in ('Cargo.toml','📋️project.json','project.json','package.json') and re.search('/(🧫️|🧪️)(fixtures|examples)/',f))}
row=lambda f:len(json.dumps('{workspaceRoot}/'+f,ensure_ascii=False).encode())+1
norm=os.path.normpath
B=R/'🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build'
helpers=json.load(open(B/'🕸️graph/🚚️input-inference/driver.json'))['policy']['helpers']; HS=set(helpers)
mod=re.compile(r'((?:#\[[^\n]*\]\s*)*)(?:pub(?:\([^)]*\))?\s+)?mod\s+(?:r#)?(\w+)\s*;'); pat=re.compile(r'#\[path\s*=\s*"([^"]+)"\]'); inc=re.compile(r'include(?:_str|_bytes)?!\(\s*"([^"]+)"')
cache={}
def refs(f):
    if f in cache: return cache[f]
    try: t=open(f,encoding='utf8').read()
    except Exception: t=''
    d=os.path.dirname(f); out=[]; b=os.path.basename(f); stem=d if b in('lib.rs','main.rs','mod.rs','🦀️.rs') else os.path.join(d,b[:-3])
    for m in mod.finditer(t):
        p=pat.search(m[1]); test='cfg(test)' in m[1]
        if p: c=[norm(os.path.join(d,p[1]))]
        else: c=[norm(os.path.join(x,m[2]+y)) for x in(stem,d) for y in('.rs','/mod.rs','/🦀️.rs')]
        for x in c:
            if x in have or os.path.isfile(x): out.append((x,test));break
    cut=t.find('#[cfg(test)]')
    for m in inc.finditer(t): 
        x=norm(os.path.join(d,m[1]))
        if os.path.isfile(x): out.append((x,cut>=0 and m.start()>cut))
    cache[f]=out; return out
def walk(entries,tests):
    seen=set(); st=[e for e in entries if os.path.isfile(e)]
    while st:
        f=st.pop()
        if f in seen: continue
        seen.add(f)
        if f.endswith('.rs'): st+= [x for x,t in refs(f) if tests or not t]
    return seen
crates=0; tot=0; big=[]
for c in [f for f in have if f.endswith('Cargo.toml')]:
    try: m=tomllib.load(open(c,'rb'))
    except Exception: continue
    if 'package' not in m: continue
    d=os.path.dirname(c); crates+=1
    e=[m.get('lib',{}).get('path','src/lib.rs'),'src/main.rs',m['package'].get('build') if isinstance(m['package'].get('build'),str) else 'build.rs']+[b['path'] for b in m.get('bin',[]) if 'path' in b]
    te=[b['path'] for k in('test','example','bench') for b in m.get(k,[]) if 'path' in b]
    p=walk([norm(os.path.join(d,x)) for x in e],False); q=walk([norm(os.path.join(d,x)) for x in e+te],True)
    s=2*sum(map(row,p|HS))+sum(map(row,q|HS)); tot+=s; big.append((s,len(p),len(q),c))
print('crates',crates,'native groups MB',tot/1e6); 
for x in sorted(big,reverse=True)[:6]: print(x)
# imports
imp=re.compile(r'''(?:from|import|require|import\.meta\.resolve)\s*\(?\s*["'](\.[^"'\n]+)["']|new URL\(\s*["'](\.[^"'\n]+)["']''')
ic={}
def ts(f):
    if f not in ic:
        t=open(f,encoding='utf8').read() if f.endswith(('.ts','.tsx','.mjs','.js','.mts')) else ''
        ic[f]=[x for m in imp.finditer(t) for x in [norm(os.path.join(os.path.dirname(f),m[1] or m[2]))] if os.path.isfile(x)]
    return ic[f]
def cl(es):
    seen=set();st=list(es)
    while st:
        f=st.pop()
        if f in seen: continue
        seen.add(f); st+=ts(f)
    return seen
P=json.load(open(B/'📥️inputs/🎯️precision/🔣️.json'))
owners={}; pj=[f for f in have if os.path.basename(f)=='📋️project.json']
nt=0
for f in pj:
    try: v=json.load(open(f))
    except Exception: continue
    owners[v.get('name')]=(f,v); nt+=len(v.get('targets',{}))
print('project files',len(pj),'targets',nt)
total=0; n=0; sizes={}
for name,(f,v) in owners.items():
    for tn,t in (v.get('targets') or {}).items():
        cmd=(t.get('options') or {}).get('command') or t.get('command') or ''
        toks=cmd.split()
        for r in P['rules']:
            s=r['select']
            if s['project']!=name: continue
            if 'targets' in s and tn not in s['targets']: continue
            if 'commands' in s and not any(all(w in toks for w in c) for c in s['commands']): continue
            if r['evidence'] in('whole','assumed'): break
            root=os.path.dirname(f); scripts=[norm(os.path.join(root,x)) for x in toks if x.endswith('.ts')] or ['📜️script.ts']
            c=cl([x for x in scripts if os.path.isfile(x)]); z=sum(map(row,c|HS)); n+=1; total+=z; sizes.setdefault((name,r['id']),[]).append((len(c),z)); break
print('narrowed targets',n,'upper MB',total/1e6)
for k,x in sorted(sizes.items(),key=lambda x:-sum(z for _,z in x[1]))[:8]: print(k,len(x),x[0])
base=sum(os.path.getsize(f) for f in pj)
print('declarations MB',base/1e6,'projects w/o crate helpers MB',len(pj)*2.6e3/1e6)
