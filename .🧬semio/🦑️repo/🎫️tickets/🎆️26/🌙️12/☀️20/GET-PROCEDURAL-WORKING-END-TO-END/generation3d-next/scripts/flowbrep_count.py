import re,os,sys
def closure(f,seen,out):
    if f in seen or not os.path.exists(f): return
    seen.add(f)
    t=open(f,encoding='utf-8').read(); L=t.splitlines(); path=None; test=False
    out.append((f,len(L),len(t.encode())))
    for l in L:
        s=l.strip()
        if s.startswith('#[cfg(') and re.search(r'\btest\b',s) and 'not(test' not in s: test=True
        m=re.match(r'#\[path\s*=\s*"([^"]+)"\]',s)
        if m: path=m[1]
        md=re.match(r'(?:pub(?:\([a-z]+\))? )?mod (\w+);',s)
        if md:
            if not test:
                d=os.path.dirname(f)
                closure(os.path.normpath(os.path.join(d,path or md[1]+'.rs')),seen,out)
            test=False;path=None
        elif s and not s.startswith('#') and not s.startswith('//'): test=False;path=None
for root in sys.argv[1:]:
    out=[];closure(os.path.normpath(root),set(),out)
    for f,n,b in out: print(f"{n:6} {b:8}  {f}")
    print(root,'TOTAL files',len(out),'lines',sum(x[1] for x in out),'bytes',sum(x[2] for x in out))
