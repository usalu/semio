"""🪢️ Follows the relative imports of TypeScript files on live, with a stage laid over it if one is named, and says which file is absent and which name a file asks of another that does not export it. Names behind `export *` are followed; packages are not. Reads live only. Usage, from the checkout root: python3 -I loads-whole.py <stage or -> <file>…"""
import os,re,sys
FULL='--whole-paths' in sys.argv and not sys.argv.remove('--whole-paths')
S=os.path.expanduser('~/.local/share/semio/')+sys.argv[1]+'/tree/' if sys.argv[1]!='-' else None;R={};bad=[]
I=re.compile(r'(?:^|[;\n])\s*(import|export)\s*(type\s*)?(?:(\w+)\s*,?\s*)?(?:\{([^}]*)\}|(\*)(?:\s+as\s+(\w+))?)?\s*(?:from\s*)?"(\.{1,2}/[^"]+)"')
def text(p):
    for q in([S+p] if S else [])+[p]:
        if os.path.isfile(q):return open(q,encoding='utf8',errors='replace').read()
    return None
def whole(q):return next((q+e for e in('','.ts','.tsx','/index.ts') if os.path.isfile(q+e) or S and os.path.isfile(S+q+e)),q)
def clean(t):return re.sub(r'/\*.*?\*/','',t,flags=re.S)
def read(p):
    if p not in R:
        t=text(p);R[p]=None if t is None else (clean(t),[(m[1],m[3],m[4],m[5],m[6],whole(os.path.normpath(os.path.join(os.path.dirname(p),m[7])))) for m in I.finditer(clean(t))])
    return R[p]
def gives(p,n,seen=()):
    r=read(p)
    if r is None or p in seen or not p.endswith(('.ts','.tsx')):return True
    t,im=r
    if re.search(r'\bexport\s+(?:declare\s+)?(?:default\s+)?(?:abstract\s+)?(?:async\s+)?(?:const\s+enum|function\s*\*?|const|let|var|class|interface|type|enum|namespace)\s+'+re.escape(n)+r'\b',t):return True
    for m in re.finditer(r'\bexport\s*(?:type\s*)?\{([^}]*)\}',t):
        if n in {x.strip().split(' as ')[-1].replace('type ','').strip() for x in m[1].split(',')}:return True
    if re.search(r'\bexport\s+(?:const|let)\s*[\{\[][^=]*\b'+re.escape(n)+r'\b',t):return True
    return any(k=='export' and star and (not al or al==n) and (al==n or gives(q,n,(*seen,p))) for k,_,_,star,al,q in im)
todo=[os.path.normpath(x) for x in sys.argv[2:]];seen=set()
while todo:
    p=todo.pop()
    if p in seen:continue
    seen.add(p);r=read(p)
    if r is None or not p.endswith(('.ts','.tsx','.mjs')):continue
    for k,d,names,_,_,q in r[1]:
        if text(q) is None:bad.append(('ABSENT',q,p));continue
        for x in(names or '').split(','):
            n=x.strip().split(' as ')[0].replace('type ','').strip()
            if n and n!='default' and not gives(q,n):bad.append(('NOT EXPORTED '+n,q,p))
        todo.append(q)
print(len(seen),'files followed;',len(bad),'faults')
for a,q,p in bad:print('  ',a,'|',q if FULL else q[-90:],'| asked by',p if FULL else p[-80:])
