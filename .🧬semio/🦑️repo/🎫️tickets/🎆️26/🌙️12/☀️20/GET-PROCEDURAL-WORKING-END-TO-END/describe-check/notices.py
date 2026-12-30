import re
from common import *
consts={}
allf=list(files())
for p in allf:
    for m in re.finditer(r'const\s+([A-Z0-9_]+)\s*:\s*&(?:\'static\s+)?str\s*=\s*"((?:[^"\\]|\\.)*)"',open(p).read()):
        consts.setdefault(m.group(1),set()).add(m.group(2))
def ok(c):
    seg=lambda s:all(re.fullmatch('[a-z0-9]+',x) and (i>0 or x[0].isalpha()) for i,x in enumerate(s.split('-')))
    return len(c.split('.'))>=3 and all(seg(s) for s in c.split('.'))
tables={}
for p in allf:
    s=open(p).read()
    spans=[]
    for f in re.finditer(r'fn [a-z0-9_]*fault_notices\b',s):
        e=re.compile(r'\n( {0,4})\}\n').search(s,f.end())
        spans.append((f.start(),e.end() if e else len(s)))
    for m in re.finditer(r'\(\s*("[^"]*"|[A-Z0-9_]{4,}|[a-z_:]+::[A-Z0-9_]+)\s*,\s*(?:semio_ui_locale::)?LocalizedLabel::native\(\s*"((?:[^"\\]|\\.)*)",\s*"((?:[^"\\]|\\.)*)",?\s*\)',s):
        if not any(a<=m.start()<b for a,b in spans): continue
        t,en,de=m.groups()
        codes=[t[1:-1]] if t.startswith('"') else sorted(consts.get(t.split('::')[-1],[]))
        if not codes: print('UNRESOLVED',rel(p),line(s,m.start()),t)
        for c in codes:
            tables.setdefault(rel(p),[]).append(c)
            if not ok(c): print('BADCODE',rel(p),line(s,m.start()),c)
            a,b=set(re.findall(r'\{([^{}]*)\}',en)),set(re.findall(r'\{([^{}]*)\}',de))
            if a!=b or not en.strip() or not de.strip(): print('PLACEHOLDER/EMPTY',rel(p),line(s,m.start()),c,a,b)
for k,v in tables.items():
    print(len(v),k)
    for c in set(v):
        if v.count(c)>1: print(' DUP',c)
allc=[(c,k) for k,v in tables.items() for c in v]
def chain(name,keys):
    v=[c for c,k in allc if any(x in k for x in keys)]
    print(name,len(v),'dups',{c for c in v if v.count(c)>1})
chain('g3 editor',['generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema','generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️preview-eval','transforms','add-widget','artifact-editor-impl'])
chain('g2 editor',['generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema','generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️preview-eval','play-app-editor'])
