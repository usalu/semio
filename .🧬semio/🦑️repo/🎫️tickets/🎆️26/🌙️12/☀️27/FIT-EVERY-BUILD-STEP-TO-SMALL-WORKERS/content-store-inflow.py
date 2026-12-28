import json,os,glob,collections,time,re
D=os.path.expanduser('~/.local/share/semio/lost-cache-index-2026-12-27/');L='/Users/ueli/Documents/semio/.cache/b/p/m/fleet/cache-server'
S=sorted(glob.glob(D+'*/fleet/cache-server'))+[L];O=os.path.expanduser('~/.cache/semio/cas/v1/o/')
def fields(b):
    i=0;n=len(b)
    def v():
        nonlocal i;s=r=0
        while True:
            c=b[i];i+=1;r|=(c&127)<<s;s+=7
            if c<128:return r
    while i<n:
        k=v();w=k&7
        if w==0:yield k>>3,v()
        elif w==2:
            l=v();yield k>>3,b[i:i+l];i+=l
        elif w==1:i+=8
        elif w==5:i+=4
        else:return
def digest(b):
    h=s=None
    for k,x in fields(b):
        if k==1:h=x.decode('ascii','replace')
        if k==2:s=x
    return h,s or 0
def parse(b):
    out=[];kind='';
    for k,x in fields(b):
        if k in(2,3) and isinstance(x,bytes):
            p='';d=None
            for a,y in fields(x):
                if a==1:p=y.decode('utf8','replace')
                if a in(2,3) and isinstance(y,bytes):
                    try:d=digest(y)
                    except Exception:pass
            if d and d[0]:out.append((p,)+d)
        elif k in(6,8) and isinstance(x,bytes):
            d=digest(x)
            if d[0]:out.append(('stdout/stderr',)+d)
        elif k==9 and isinstance(x,bytes):
            m=re.search(rb'type\.semio\.tech/([\w.\-]+)',x);w=[y for a,y in fields(x) if a==1]
            kind=(w[0].decode('utf8','replace')[:30] if w and isinstance(w[0],bytes) else '')+(' '+m[1].decode() if m else '')
    return out,kind
def ext(p):
    q=os.path.basename(p)
    if q=='stdout/stderr':return 'stdout/stderr'
    q=q.replace('@@semio-extra@@','');m=re.search(r'(\.[A-Za-z][\w\-]*(?:\.[A-Za-z][\w\-]*)?)$',q);return m[1] if m else '(no extension)'
rows=[];lost=0
for s in S:
    for l in open(s+'/fleet/provenance.jsonl'):
        try:r=json.loads(l)
        except ValueError:continue
        if r.get('t',0)<1798326000000:continue
        y=r['y'];f=f"{s}/v1/{r['n']}/{r['k']}/{y[:2]}/"
        for name in(y,y[2:]):
            try:b=open(f+name,'rb').read();break
            except OSError:b=None
        if b is None:lost+=1;continue
        try:o,k=parse(b)
        except Exception:lost+=1;continue
        rows.append((r['t'],r['o'],y,k,o))
rows.sort(key=lambda r:r[0]);print('results read',len(rows),'entry gone or unreadable',lost)
P=[('00:00-05:49',0,1798346947010),('05:49-10:39',1798346947010,1798364360294),('10:39-now',1798364360294,9e15)]
first={};fo={}
for name,a,b in P:
    new=again=0;origin=collections.Counter();kind=collections.Counter();e=collections.Counter();size=collections.Counter();other=0;q=[r for r in rows if a<=r[0]<b]
    if not q:continue
    for t,o,y,k,out in q:
        for p,h,s in out:
            if h not in first:first[h]=t;fo[h]=o;new+=s;origin[o]+=s;kind[k]+=s;e[ext(p)]+=s;size['<64K' if s<65536 else '<1M' if s<2**20 else '<16M' if s<2**24 else '>=16M']+=s
            elif t-first[h]>600000:
                again+=s
                if fo[h]!=o:other+=s
                first[h]=t
    H=(q[-1][0]-q[0][0])/3.6e6;G=lambda c,n=10:[(x,round(v/1e9,1)) for x,v in c.most_common(n)]
    print(f"\n== {name}: {len(q)} results, {H:.1f} h; first seen {new/1e9:.1f} GB ({new/1e9/H:.1f}/h), named again after >10 min {again/1e9:.1f} GB, of it by another machine {other/1e9:.1f}");print(' origin',G(origin));print(' kind',G(kind,6));print(' file',G(e));print(' size',G(size))
have=n=0;tot=0
for h in first:
    n+=1
    if os.path.exists(O+h[:2]+'/'+h[2:]):have+=1
print('\nblobs named today',n,'still in the store',have)
crate=collections.defaultdict(lambda:[0,set(),set(),collections.defaultdict(set)]);hh=set()
for t,o,y,k,out in rows:
    if 'unit-cache' not in k:continue
    for p,h,s in out:
        if not p.endswith('.rlib') or h in hh:continue
        hh.add(h);n=os.path.basename(p).split('@@')[0];c=crate[n];c[0]+=s;c[1].add(h);c[2].add(o);c[3][s].add(o)
T=sum(c[0] for c in crate.values());V=sorted(crate.items(),key=lambda x:-x[1][0])
print('\ncrates',len(crate),'versions',sum(len(c[1]) for c in crate.values()),'GB',round(T/1e9,1))
for n,c in V[:14]:print(round(c[0]/1e9,2),'GB',len(c[1]),'versions',len(c[2]),'machines','avg MB',round(c[0]/len(c[1])/1e6,1),n)
b=collections.Counter()
for n,c in V:
    l=len(c[1]);b['1' if l==1 else '2-5' if l<6 else '6-20' if l<21 else '>20']+=c[0]
print('GB by versions per crate',{k:round(v/1e9,1) for k,v in b.items()});print('top 100 crates GB',round(sum(c[0] for _,c in V[:100])/1e9,1))
print('same crate, same size, other digest: GB',round(sum(s*(len([h for h in ()])) for _,c in V for s in c[3])/1e9,1))
