"""🏷️ Names the hottest functions and stacks of a profile: profile-names.py <profile.json> <keep.txt> <named core.wasm>"""
import collections,json,mmap,re,sys
def leb(b,k):
    v=s=0
    while True:
        c=b[k];k+=1;v|=(c&127)<<s;s+=7
        if not c&128:return v,k
keep=[int(x) for x in open(sys.argv[2])]; imp=75
f=open(sys.argv[3],'rb');b=mmap.mmap(f.fileno(),0,access=mmap.ACCESS_READ);k=8;nm={}
while k<len(b):
    t=b[k];l,p=leb(b,k+1);e=p+l
    if t==0:
        n,q=leb(b,p)
        if b[q:q+n]==b'name':
            q+=n
            while q<e:
                s=b[q];z,q2=leb(b,q+1)
                if s==1:
                    c,r=leb(b,q2)
                    for _ in range(c): i,r=leb(b,r); m,r=leb(b,r); nm[i]=b[r:r+m]; r+=m
                q=q2+z
    k=e
def name(fn):
    m=re.search(r'wasm-function\[(\d+)\]',fn) or re.fullmatch(r'\$?(?:f|func)?(\d+)',fn)
    if not m: return fn or '(js)'
    i=int(m[1]); x=nm.get(i if i<imp else keep[i-imp],b'?').decode('latin1')
    if x not in seen_names:
        import subprocess
        seen_names[x]=subprocess.run(['xcrun','llvm-cxxfilt',x],capture_output=True,text=True).stdout.strip() or x
    return f'{i} '+re.sub(r'\[[0-9a-f]{12,}\]','',seen_names[x])
seen_names={}
import sys as _s
target=_s.argv[4]
for w in json.load(open(sys.argv[1])):
    p=w['profile']
    if not p: print(w['name'],'no profile'); continue
    N={n['id']:n for n in p['nodes']}; parent={c:n['id'] for n in p['nodes'] for c in n.get('children',[])}
    S=collections.Counter(p['samples']); kids={n['id']:n.get('children',[]) for n in p['nodes']}
    tot={}
    def total(i):
        tot[i]=S[i]+sum(total(c) for c in kids[i]); return tot[i]
    sys.setrecursionlimit(9999)
    child={c for v in kids.values() for c in v}
    for r in N:
        if r not in child: total(r)
    merged={}
    def merge(ids,d,limit):
        g=collections.defaultdict(list)
        for i in ids: g[N[i]['callFrame']['functionName']].append(i)
        for fn,l in sorted(g.items(),key=lambda x:-sum(tot[i] for i in x[1])):
            t=sum(tot[i] for i in l)
            if t<limit: continue
            nm_=name(fn); short=re.sub(r'<[^<>]*>','',re.sub(r'<[^<>]*>','',re.sub(r'semio_(framework|plugin|s_artifact)_','',nm_)))
            print('  '*d+f'{t} {nm_[:40] if len(short)<12 else short[:170]}')
            merge([c for i in l for c in kids[i]],d+1,limit)
    hit=[i for i in N if re.search(r'\['+target+r'\]',N[i]['callFrame']['functionName'])]
    if hit: print(w['name'],sum(tot[i] for i in hit)); merge(hit,0,12)
