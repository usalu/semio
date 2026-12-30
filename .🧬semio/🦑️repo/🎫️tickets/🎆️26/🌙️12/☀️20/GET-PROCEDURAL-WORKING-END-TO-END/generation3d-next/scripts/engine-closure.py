import re,os
def closure(f,seen,depth=0):
    if f in seen or not os.path.exists(f): return 0
    seen.add(f)
    L=open(f).read().splitlines(); n=0; path=None; test=False; kids=[]
    for l in L:
        s=l.strip()
        if s.startswith('#[cfg(') and re.search(r'\btest\b',s) and 'not(test' not in s: test=True
        m=re.match(r'#\[path\s*=\s*"([^"]+)"\]',s)
        if m: path=m[1]
        md=re.match(r'(?:pub(?:\([a-z]+\))? )?mod (\w+);',s)
        if md:
            if not test: kids.append(os.path.normpath(os.path.join(os.path.dirname(f),path or md[1]+'.rs')))
            test=False; path=None
        elif s and not s.startswith('#') and not s.startswith('//'): test=False; path=None
        n+=1
    own=n
    lines=[]
    sub=0
    for k in kids: sub+=closure(k,seen,depth+1)
    print('  '*depth,own,own+sub,f)
    return own+sub
closure('🦀️.rs',set())
