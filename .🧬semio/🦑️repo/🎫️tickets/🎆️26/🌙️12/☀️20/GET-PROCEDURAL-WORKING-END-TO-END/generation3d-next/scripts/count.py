import re,glob,os
R='/Users/ueli/Documents/semio/🧰️framework/🔨️modules'
def closure(f,seen,cfgtest=False):
    if f in seen or not os.path.exists(f): return 0
    seen.add(f)
    L=open(f).read().splitlines(); n=0; skip=None; pend=[]
    path=None; test=False
    for l in L:
        s=l.strip()
        if s.startswith('#[cfg(') and re.search(r'\btest\b',s) and 'not(test' not in s: test=True
        m=re.match(r'#\[path\s*=\s*"([^"]+)"\]',s)
        if m: path=m[1]
        md=re.match(r'(?:pub(?:\([a-z]+\))? )?mod (\w+);',s)
        if md:
            if not test:
                d=os.path.dirname(f)
                t=os.path.join(d,path) if path else os.path.join(d,md[1]+'.rs')
                n+=closure(os.path.normpath(t),seen)
            test=False; path=None
        elif s and not s.startswith('#') and not s.startswith('//'): test=False; path=None
        n+=1
    return n
out=[]
for c in glob.glob(R+'/{🧊️3d,📐️geometry,🏗️mesh-engine}'.replace('{🧊️3d,📐️geometry,🏗️mesh-engine}','*3d')+'/**/Cargo.toml',recursive=True)+glob.glob(R+'/🏗️mesh-engine/**/Cargo.toml',recursive=True)+glob.glob(R+'/📐️geometry/**/Cargo.toml',recursive=True):
    t=open(c).read()
    m=re.search(r'\[lib\][^\[]*?path\s*=\s*"([^"]+)"',t)
    nm=re.search(r'name\s*=\s*"([^"]+)"',t)
    if m and nm: out.append((closure(os.path.normpath(os.path.join(os.path.dirname(c),m[1])),set()),nm[1]))
for n,m in sorted(out,reverse=True)[:12]: print(n,m)
