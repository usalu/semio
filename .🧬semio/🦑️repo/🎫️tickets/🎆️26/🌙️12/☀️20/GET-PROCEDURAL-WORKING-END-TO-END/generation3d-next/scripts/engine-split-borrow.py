import os,re,subprocess
E='/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine'
R='/Users/ueli/Documents/semio'
mut=set(); allm=set()
for b,_,fs in os.walk(E+'/🗃️session'):
    for f in fs:
        if f.endswith('.rs'):
            t=open(os.path.join(b,f),encoding='utf8').read()
            for m in re.finditer(r'\bfn (\w+)\s*(?:<[^>(]*>)?\s*\(\s*(&\s*(?:\'\w+\s+)?(mut\s+)?self)?',t):
                if m[3]: mut.add(m[1])
                allm.add(m[1])
out=subprocess.run(['git','-C',R,'-c','core.quotepath=off','grep','--untracked','-lIE',r'semio_framework_3d|\bBrep\b','--','*.rs',':!.🧬semio'],capture_output=True,text=True,timeout=900).stdout.split('\n')
files=[os.path.join(R,x) for x in out if x]
def args(t,i):
    d=1;j=i
    while j<len(t) and d:
        d+=t[j]=='(';d-=t[j]==')';j+=1
    return t[i:j-1]
hits=[];ufcs=[]
for f in files:
    t=open(f,encoding='utf8',errors='replace').read()
    t=re.sub(r'(?m)^\s*//.*$','',t)
    for m in re.finditer(r'((?:\b\w+\.)*?\b(\w+))(\.native)?\.(\w+)\(',t):
        recv,last,native,name=m[1],m[2],m[3],m[4]
        if last=='native': recv=recv[:-len('.native')] if recv.endswith('.native') else recv; native=True
        if not (name in mut or (native and re.match(r'(register_|mint|invalidate|plan_|publish|compact|advance|insert|reserve|step|close|absorb|merge)',name))): continue
        a=args(t,m.end())
        if re.search(r'(?<![\.\w])%s\b'%re.escape(recv),a):
            hits.append((f[len(R)+1:],t[:m.start()].count('\n')+1,recv,name,a[:100]))
    for m in re.finditer(r'\bBrep::(\w+)',t):
        if m[1] in allm and m[1] not in ('new','default'): ufcs.append((f[len(R)+1:],m[1]))
print(len(files),len(mut))
for h in hits: print(h)
print('UFCS',sorted(set(ufcs)))
