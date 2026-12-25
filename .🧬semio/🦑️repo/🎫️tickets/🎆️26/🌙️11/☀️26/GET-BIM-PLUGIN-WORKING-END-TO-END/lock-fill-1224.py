import re,sys,tomllib,glob,os
def split(s): return re.split(r'(?=^\[\[package\]\]\n)',s,flags=re.M)
def name(b): m=re.search(r'^name = "([^"]+)"',b,re.M); return m and m[1]
M=glob.glob('✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.lock')[0]
donors=[M,'✏️s/Cargo.lock','Cargo.lock','🌎️hub/Cargo.lock']
pool={}
for d in donors:
    if os.path.isfile(d):
        for b in split(open(d,encoding='utf-8').read()):
            if name(b): pool.setdefault(name(b),b)
for lock in sys.argv[1:]:
    parts=split(open(lock,encoding='utf-8').read()); have={name(b) for b in parts}
    added=[]
    while True:
        refs={d.split()[0] for b in parts if name(b) for d in re.findall(r'^ "([^"]+)",$',b,re.M)}
        need=sorted(refs-have)
        if not need: break
        for n in need:
            if n not in pool: raise SystemExit('no donor for '+n)
            b=pool[n].rstrip('\n')+'\n\n'; i=next((i for i,p in enumerate(parts) if name(p) and name(p)>n),len(parts))
            parts.insert(i,b); have.add(n); added.append(n)
    s=''.join(parts).rstrip('\n')+'\n'
    open(lock,'w',encoding='utf-8').write(s); tomllib.loads(s)
    print(lock[:12],'added',len(added),added[:12])
