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
for w in json.load(open(sys.argv[1])):
    p=w['profile']
    if not p: print(w['name'],'no profile'); continue
    N={n['id']:n for n in p['nodes']}; parent={c:n['id'] for n in p['nodes'] for c in n.get('children',[])}
    S=collections.Counter(p['samples']); own=collections.Counter(); tot=collections.Counter()
    for i,c in S.items():
        seen=set(); own[N[i]['callFrame']['functionName']]+=c; j=i
        while j: 
            fn=N[j]['callFrame']['functionName']
            if fn not in seen: seen.add(fn); tot[fn]+=c
            j=parent.get(j)
    n=sum(S.values()); print('==',w['name'],n,'samples')
    if own.most_common(1)[0][0]=='(idle)' and own['(idle)']>.95*n: continue
    print(' own'); [print(f'  {c/n:5.1%}',name(fn)[:330]) for fn,c in own.most_common(18)]
    print(' stack'); [print(f'  {c/n:5.1%}',name(fn)[:330]) for fn,c in tot.most_common(46)]
