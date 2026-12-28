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

U=[r for r in rows if 'unit-cache' in r[3]];seen=collections.defaultdict(dict);bykey=set();tot=B=0;pure=Bp=0;c=collections.defaultdict(lambda:[0,set(),0,0]);unit=None
for t,o,y,k,out in U:
    if y in bykey:continue
    bykey.add(y)
    a=[(p,h,s) for p,h,s in out if p.endswith('.rmeta')];r=[(p,h,s) for p,h,s in out if p.endswith('.rlib')]
    if not a or not r:continue
    n=os.path.basename(r[0][0]).split('@@')[0];z=(a[0][2],r[0][2]);b=z[0]+z[1];tot+=1;B+=b;d=c[n];d[0]+=1
    if z in seen[n] and seen[n][z]!=r[0][1]:pure+=1;Bp+=b;d[2]+=1;d[3]+=b
    seen[n].setdefault(z,r[0][1]);d[1].add(z)
print('library results',tot,round(B/1e9,1),'GB; same rmeta and rlib SIZE as an earlier version, other digest:',pure,round(100*pure/tot,1),'%',round(Bp/1e9,1),'GB')
for n in ('libsemio_framework_job_park','libsemio_framework_job_context','libsemio_plugin_actor_input_decoder','libsemio_framework_manifest_arg_schema','libsemio_ui_contract_components','libsemio_framework_replication_causal'):
    d=c[n];print(n,'versions',d[0],'distinct size pairs',len(d[1]),'same size',d[2],round(d[3]/1e9,2),'GB')
have=[]
for t,o,y,k,out in reversed(U):
    for p,h,s in out:
        if 'job_park' in p and p.endswith(('.rmeta','.semio-deps','unit.json')) and os.path.exists(O+h[:2]+'/'+h[2:]):have.append((time.strftime('%H:%M',time.localtime(t/1000)),o,os.path.basename(p),h,s))
    if len(have)>=6:break
print(*have,sep='\n')
