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
rows.sort(key=lambda r:r[0]);


import random,subprocess
U=[r for r in rows if 'unit-cache' in r[3]];g=collections.defaultdict(dict)
for t,o,y,k,out in U:
    a=[(h,s) for p,h,s in out if p.endswith('.rmeta')];r=[(p,h,s) for p,h,s in out if p.endswith('.rlib')]
    if a and r:
        n=os.path.basename(r[0][0]).split('@@')[0]
        for kind,h,s in(('rmeta',)+a[0],('rlib',)+r[0][1:]):
            f=O+h[:2]+'/'+h[2:]
            if os.path.exists(f):g[(n,kind,s)][h]=(f,o,t)
P=[(k,list(v.values())) for k,v in g.items() if len(v)>1];random.seed(1);random.shuffle(P)
print('groups of same size, different content, both still in the store',len(P))
res=collections.Counter();shown=0;runs=[]
for (n,kind,s),v in [x for x in P if x[0][1]=='rmeta'][:150]+[x for x in P if x[0][1]=='rlib' and x[0][2]<3e7][:60]:
    a,b=open(v[0][0],'rb').read(),open(v[1][0],'rb').read()
    if len(a)!=len(b) or len(a)!=s:res[kind+' stored in another form']+=1;continue
    d=[i for i in range(len(a)) if a[i]!=b[i]] if len(a)<4e6 else [i for j in range(0,len(a),4096) if a[j:j+4096]!=b[j:j+4096] for i in range(j,min(j+4096,len(a))) if a[i]!=b[i]]
    q=1
    for x,y in zip(d,d[1:]):q+=y-x>16
    f=len(d)/len(a);res[kind+(' <0.1 %' if f<.001 else ' <1 %' if f<.01 else ' <10 %' if f<.1 else ' more')]+=1
    if shown<10 or kind=='rlib' and shown<14:shown+=1;print(kind,n,s,'bytes differ',len(d),'in',q,'places',v[0][1],v[1][1])
print(res)
