"""🧩️ Names sampled wasm functions by matching their bodies against the rlibs' relocatable objects (was lean.py; never run to completion).

usage: MATCH_LIMIT_MB=2000 python3 -I bim-wasm-body-match.py <sysroot wasm32-wasip2 lib> <ticket 🗑️generated/acc>
writes names.pickle and names.json into the current directory. See wall-edit-profile-1224.md.
"""
import sys,re,mmap,tarfile,hashlib,pickle,glob,os,io
def leb(d,p):
    v=s=0
    while True:
        b=d[p];p+=1;v|=(b&127)<<s;s+=7
        if b<128:return v,p
def sleb_skip(d,p):
    while d[p]>127:p+=1
    return p+1
def st(d,p):
    n,p=leb(d,p);return bytes(d[p:p+n]).decode('utf8','replace'),p+n
def secs(d,a,b):
    while a<b:
        k=d[a];n,c=leb(d,a+1);yield k,c,c+n;a=c+n
def imports(d,p):
    n,p=leb(d,p);fs=[]
    for _ in range(n):
        _,p=st(d,p);field,p=st(d,p);k=d[p];p+=1
        if k==0: fs.append(field);_,p=leb(d,p)
        elif k in(1,2):
            p+=k==1;fl,p=leb(d,p);_,p=leb(d,p)
            if fl&1:_,p=leb(d,p)
        elif k==3:p+=2
        elif k==4:p+=1;_,p=leb(d,p)
        else:raise ValueError(k)
    return fs,p
pad=re.compile(rb"[\x80-\xff]{4}[\x00-\x0f\x70-\x7f]")
def key(body):
    return (len(body),hashlib.blake2b(pad.sub(b"\x80\x80\x80\x80\x00",body),digest_size=12).digest())
def funcs(d,code,base):
    n,p=leb(d,code)
    for i in range(base,base+n):
        s,p=leb(d,p);yield i,p,s;p+=s


import json,array,resource,glob
def guard():
    r=resource.getrusage(resource.RUSAGE_SELF).ru_maxrss/1e6
    if r>float(os.environ.get('MATCH_LIMIT_MB','2000')):sys.exit('memory guard %d MB'%r)
    return r
T=sys.argv[2]
S=set()
for run in('shares2','shares'):
    ev=json.load(open(f'{T}/{run}/edit.json'));ev=ev['traceEvents'] if isinstance(ev,dict) else ev
    for e in ev:
        if e['name']=='ProfileChunk':
            for n in e['args']['data'].get('cpuProfile',{}).get('nodes',[]):
                c=n['callFrame']
                if c.get('url')=='wasm://wasm/33f858f6' and c['functionName'].startswith('wasm-function['):S.add(int(c['functionName'][14:-1]))
    del ev
comp=os.path.expanduser('~/.frz/bim-component-1223e/semio_hub_bim_component.wasm')
F=open(comp,'rb')
def rleb():
    v=s=0
    while True:
        b=F.read(1)[0];v|=(b&127)<<s;s+=7
        if b<128:return v
h=hashlib.sha256();F.seek(13618);left=217978429
while left:
    x=F.read(min(left,1<<20));h.update(x);left-=len(x)
assert h.hexdigest().startswith('b595dfce70b8')
F.seek(13618+8);end=13618+217978429
while F.tell()<end:
    k=F.read(1)[0];n=rleb();c=F.tell()
    if k==2:impn,_=imports(F.read(n),0)
    if k==10:code=c
    F.seek(c+n)
base=len(impn);F.seek(code);count=rleb();loc={}
for i in range(base,base+count):
    s=rleb();p=F.tell()
    if i in S:loc[i]=(p,s)
    F.seek(p+s)
def body(i):
    F.seek(loc[i][0]);return F.read(loc[i][1])
keys={i:key(body(i)) for i in loc}
bykey={}
for i,k in keys.items():bykey.setdefault(k,[]).append(i)
sizes={k[0] for k in bykey}
print('sampled',len(S),'defined',len(loc),'keys',len(bykey),'rss',guard(),flush=True)
cands={};over=set()
def obj(d,crate):
    impf=[];code=None;link=None;rel=None;nsec=0;codesec=None
    for k,c,e in secs(d,8,len(d)):
        if k==2: impf=imports(d,c)[0]
        elif k==10: code=c;codesec=nsec
        elif k==0:
            nm,p=st(d,c)
            if nm=='linking':link=(p,e)
            elif nm=='reloc.CODE':rel=(p,e)
        nsec+=1
    if code is None or link is None:return
    syms={};defs={}
    v,p=leb(d,link[0])
    for kind,c,e in secs(d,p,link[1]):
        if kind!=8:continue
        n,q=leb(d,c)
        for si in range(n):
            t=d[q];fl,q=leb(d,q+1);undef=fl&0x10
            if t in(0,2,4,5):
                idx,q=leb(d,q);name=None
                if not undef or fl&0x40:name,q=st(d,q)
                if t==0:
                    if name is None:name=impf[idx]
                    syms[si]=name
                    if not undef:defs.setdefault(idx,name)
            elif t==1:
                _,q=st(d,q)
                if not undef:
                    for _ in range(3):_,q=leb(d,q)
            elif t==3:_,q=leb(d,q)
            else:raise ValueError(t)
    hits=[]
    for i,p,s in funcs(d,code,len(impf)):
        if s not in sizes or i not in defs:continue
        ky=key(d[p:p+s])
        if ky in bykey:hits.append((p-code,s,ky,defs[i]))
    if not hits:return
    calls=[]
    if rel:
        _,p=leb(d,rel[0]);n,p=leb(d,p)
        for _ in range(n):
            t=d[p];off,p=leb(d,p+1);idx,p=leb(d,p)
            if t in(3,4,5,8,9,11,14,15,16,17,21,22,23,25):p=sleb_skip(d,p)
            if t==0:calls.append((off,syms.get(idx)))
    calls.sort()
    import bisect
    offs=[c[0] for c in calls]
    for o,s,ky,name in hits:
        a=bisect.bisect_left(offs,o);b=bisect.bisect_left(offs,o+s)
        d_=cands.setdefault(ky,{})
        if len(d_)<24:d_[(sys.intern(name),tuple((off-o,sys.intern(n) if n else n) for off,n in calls[a:b]))]=sys.intern(crate)
        else:over.add(ky)

def rlib(f,crate):
    if f.read(8)!=b'!<arch>\n':return
    while True:
        h=f.read(60)
        if len(h)<60:return
        size=int(h[48:58]);data=f.read(size+size%2)[:size]
        if h.startswith(b'#1/'):data=data[int(h[3:16]):]
        if data[:8]==b'\0asm\1\0\0\0':obj(data,crate)
n=0
with tarfile.open(os.path.expanduser('~/.frz/bim-symbols-1223e.tar.gz'),'r|gz') as t:
    for m in t:
        if m.name.endswith('.rlib') and '/._' not in m.name:
            rlib(t.extractfile(m),os.path.basename(m.name)[3:].rsplit('-',1)[0]);n+=1
            if n%50==0:print('rlibs',n,'keys',len(cands),'rss',guard(),flush=True)
        t.members=[]
for p in glob.glob(sys.argv[1]+'/*.rlib'):
    with open(p,'rb') as f:rlib(f,os.path.basename(p)[3:].rsplit('-',1)[0]);n+=1
print('rlibs',n,'keys matched',len(cands),'of',len(bykey),'rss',guard(),flush=True)
calls={}
for i in loc:
    b=body(i)
    calls[i]={o:leb(b,o)[0] for c in cands.get(keys[i],{}) for o,_ in c[1]}
names={j:(f,'import') for j,f in enumerate(impn)}
amb={i:list(cands[keys[i]]) for i in loc if keys[i] in cands}
conflicts=set()
while True:
    new={}
    for i,cs in amb.items():
        if i in names:
            cs=[c for c in cs if c[0]==names[i][0]] or cs
        ok=[c for c in cs if all(sym is None or calls[i][o] not in names or names[calls[i][o]][0]==sym for o,sym in c[1])]
        if not ok:continue
        if keys[i] not in over:
            if len(ok)<len(amb[i]):amb[i]=ok
            if i not in names and len({c[0] for c in ok})==1:new.setdefault(i,set()).add((ok[0][0],'body'))
            ds=[dict(c[1]) for c in ok]
            for o,sym in ds[0].items():
                if sym is not None and all(d.get(o)==sym for d in ds):
                    t=calls[i][o]
                    if t not in names:new.setdefault(t,set()).add((sym,'callsite'))
    added=0
    for i,s in new.items():
        ns={n for n,_ in s}
        if len(ns)==1:
            names[i]=(ns.pop(),'body' if any(h=='body' for _,h in s) else 'callsite');added+=1
        else:conflicts.add(i)
    print('round added',added,flush=True)
    if not added:break
good=bad=0;crate={}
for i,cs in amb.items():
    m=[c for c in cs if i in names and c[0]==names[i][0]]
    if m:
        crate[i]=cands[keys[i]][m[0]]
        for o,sym in m[0][1]:
            t=calls[i][o]
            if sym and t in names:
                g=names[t][0]==sym;good+=g;bad+=not g
left={i:sorted({(c[0],cands[keys[i]][c]) for c in amb[i]})[:6] for i in amb if i not in names}
print('callsite check good',good,'bad',bad,'conflicts',len(conflicts),'named sampled',sum(i in names for i in S),'ambiguous',len(left),'rss',guard())
pickle.dump(({i:v for i,v in names.items() if i in S},crate,left,{i:s for i,(p,s) in loc.items()},{keys[i] and i for i in loc if keys[i] in over}),open('names.pickle','wb'))
json.dump({str(i):names[i][0] for i in S if i in names},open('names.json','w'))
