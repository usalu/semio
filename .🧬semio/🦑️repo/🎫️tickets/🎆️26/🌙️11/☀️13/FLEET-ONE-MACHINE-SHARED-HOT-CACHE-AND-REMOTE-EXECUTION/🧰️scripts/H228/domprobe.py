import json,sys,re,collections,os,posixpath
sys.path.insert(0,os.path.dirname(__file__))
G,POL=sys.argv[1:3];R='/Users/ueli/Documents/semio'
pol=json.load(open(POL));owners=json.load(open(G+'/owners.json'))['owners']
exec(open(os.path.join(os.path.dirname(__file__),'compare.py')).read().split("tables=")[0].split("def ext")[1].join(["def ext",""]) if False else "")
def ext(p):
    b=posixpath.basename(p);c=b.rfind('.');return '' if c<0 else b[c:]
def old(f):
    best=None
    for row in pol['declarations']:
        if row['runner']!='vitest':continue
        for p in row['paths']:
            if f==p or f.startswith(p+'/'):
                if best is None or len(p)>best[0]:best=(len(p),row['environment'])
    return best and best[1]
rows=[l.rstrip('\n').split('\t') for l in open(G+'/tests.tsv',encoding='utf8')]
pats={
 'pragma':r'@vitest-environment\s+(jsdom|happy-dom)',
 'lib':r'from\s*["\'](@testing-library/[a-z-]+|jsdom|happy-dom|react-dom(/[a-z-]+)?|react-test-renderer)["\']|GlobalRegistrator',
 'glob':r'(?<![\w$.])(document|window|localStorage|sessionStorage|getComputedStyle|HTML[A-Za-z]*Element|SVG[A-Za-z]*Element|DOMParser|MutationObserver|ResizeObserver|matchMedia|requestAnimationFrame|MouseEvent|KeyboardEvent|PointerEvent|DocumentFragment)\b',
 'browser':r'@vitest-environment\s+browser|from\s*["\'](@vitest/browser[a-z/-]*|playwright[a-z/-]*)["\']',
}
c=collections.Counter();ex=collections.defaultdict(list)
for f,imp in rows:
    if imp!='vitest' or f in owners: continue
    o=old(f)
    if o is None: c['noold']+=1;continue
    t=open(os.path.join(R,f),encoding='utf8',errors='ignore').read()
    hit={k:bool(re.search(v,t)) for k,v in pats.items()}
    new='browser' if hit['browser'] else 'dom' if (hit['pragma'] or hit['lib']) else 'node'
    c[(o,new)]+=1
    if o!=new: ex[(o,new)].append(f)
for k,v in sorted(c.items(),key=str):print(v,k)
for k,v in ex.items():
    print(k)
    for x in v[:5]:print('   ',x[-100:])
json.dump({str(k):v for k,v in ex.items()},open(G+'/domdev.json','w'),ensure_ascii=False)
