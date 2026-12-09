import os,re,sys,json
ROOT=os.getcwd()
SKIP={'target','node_modules','.git','temp','.🧬semio','.cache'}
cargos=[]
for d,ds,fs in os.walk(ROOT):
    ds[:]=[x for x in ds if x not in SKIP]
    if 'Cargo.toml' in fs: cargos.append(os.path.join(d,'Cargo.toml'))
entries=set()
for c in cargos:
    d=os.path.dirname(c)
    s=open(c,encoding='utf8').read()
    for sec in re.split(r'^\s*(?=\[)',s,flags=re.M):
        h=re.match(r'\[+([^\]]+)\]+',sec)
        if h and h.group(1).strip() in('lib','bin','test','bench','example'):
            m=re.search(r'^\s*path\s*=\s*"([^"]*)"',sec,re.M)
            if m: entries.add(os.path.normpath(os.path.join(d,m.group(1))))
    for dflt in('src/lib.rs','src/main.rs','build.rs'):
        q=os.path.join(d,dflt)
        if os.path.exists(q): entries.add(q)
    for sub in('src/bin','tests','benches','examples'):
        q=os.path.join(d,sub)
        if os.path.isdir(q):
            for f in os.listdir(q):
                if f.endswith('.rs'): entries.add(os.path.join(q,f))
def strip(s):
    out=[];strs=[];i=0;n=len(s)
    while i<n:
        c=s[i]
        if s.startswith('//',i):
            j=s.find('\n',i); j=n if j<0 else j; i=j; continue
        if s.startswith('/*',i):
            depth=1;i+=2
            while i<n and depth:
                if s.startswith('/*',i):depth+=1;i+=2
                elif s.startswith('*/',i):depth-=1;i+=2
                else:i+=1
            continue
        m=re.compile(r'b?r(#*)"').match(s,i)
        if m:
            h=m.group(1);e=s.find('"'+h,m.end());e=n if e<0 else e
            strs.append(s[m.end():e]);out.append('\x01%d\x01'%(len(strs)-1));i=e+1+len(h);continue
        if c=='"' or (c=='b' and s.startswith('b"',i)):
            if c=='b':i+=1
            j=i+1;buf=[]
            while j<n and s[j]!='"':
                if s[j]=='\\':buf.append(s[j:j+2]);j+=2
                else:buf.append(s[j]);j+=1
            strs.append(''.join(buf));out.append('\x01%d\x01'%(len(strs)-1));i=j+1;continue
        if c=="'":
            m=re.compile(r"'(?:\\.[^']*|[^\\'])'").match(s,i)
            if m: i=m.end();out.append("' '");continue
        out.append(c);i+=1
    return ''.join(out),strs
EV=re.compile(r'#!?\[\s*path\s*=\s*\x01(\d+)\x01\s*\]|\bmod\s+(\w+)\s*([;{])|\binclude(?:_str|_bytes)?\s*!\s*\(\s*(?:concat\s*!\s*\(\s*env\s*!\s*\(\s*\x01(\d+)\x01\s*\)\s*,\s*)?\x01(\d+)\x01|([{}])')
reach=set();unres=[];origin={}
def cargo_dir(f):
    d=os.path.dirname(f)
    while len(d)>1:
        if os.path.exists(os.path.join(d,'Cargo.toml')):return d
        d=os.path.dirname(d)
stack=[(e,'entry') for e in entries]
while stack:
    f,why=stack.pop()
    if f in reach: continue
    if not os.path.exists(f):
        unres.append(f+'  <- '+why);continue
    reach.add(f)
    if not f.endswith('.rs'): continue
    s,strs=strip(open(f,encoding='utf8',errors='replace').read())
    d=os.path.dirname(f)
    frames=[];pend=None
    def base():
        b=d
        for fr in frames:
            if fr is not None: b=os.path.normpath(os.path.join(b,fr))
        return b
    for m in EV.finditer(s):
        if m.group(1) is not None: pend=strs[int(m.group(1))];continue
        if m.group(2):
            name=m.group(2)
            if m.group(3)=='{':
                frames.append(pend if pend is not None else name);pend=None
            else:
                b=base()
                if pend is not None: stack.append((os.path.normpath(os.path.join(b,pend)),f))
                else:
                    c=[os.path.join(b,name+'.rs'),os.path.join(b,name,'mod.rs'),os.path.join(b,os.path.splitext(os.path.basename(f))[0],name+'.rs')]
                    ok=[x for x in c if os.path.exists(x)]
                    stack.append((ok[0] if ok else c[0],f))
                pend=None
            continue
        if m.group(5) is not None:
            p=strs[int(m.group(5))]
            if m.group(4) is not None: q=os.path.normpath(os.path.join(cargo_dir(f) or d,p.lstrip('/')))
            else: q=os.path.normpath(os.path.join(base(),p)) if False else os.path.normpath(os.path.join(d,p))
            stack.append((q,f));continue
        b=m.group(6)
        if b=='{':frames.append(None)
        else:
            if frames:frames.pop()
json.dump({'reach':sorted(reach),'unres':unres,'entries':sorted(entries)},open(sys.argv[1],'w'),ensure_ascii=False)
print(len(entries),len(reach),len(unres))
