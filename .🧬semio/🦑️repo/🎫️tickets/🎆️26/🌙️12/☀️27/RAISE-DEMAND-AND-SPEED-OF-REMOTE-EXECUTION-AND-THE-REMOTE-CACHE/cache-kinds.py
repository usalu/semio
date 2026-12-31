import json,os,re,collections,time,random
A='.cache/b/p/m/fleet/cache-server/v1/main/ac/';now=time.time();rows=[]
for d in os.listdir(A):
    for e in os.scandir(A+d):
        try:s=e.stat()
        except OSError:continue
        rows.append((s.st_mtime,e.path))
random.seed(2);H=collections.defaultdict(list)
for r in rows:
    h=int((now-r[0])//3600)
    if h<16:H[h].append(r)
ex={}
for h in sorted(H,reverse=True):
    part=H[h];pick=random.sample(part,min(700,len(part)));c=collections.Counter();tc=collections.defaultdict(collections.Counter)
    for m,p in pick:
        try:t=open(p,'rb').read().decode('latin1')
        except OSError:continue
        f=re.search(r'\{"version":\d.*\}',t);k='?';tool='-'
        if f:
            try:
                j=json.loads(f.group(0));q=j.get('retention',j);k=q.get('kind','?') if isinstance(q,dict) else '?';tool=str(q.get('toolchain',j.get('toolchain','-')))[:8]
            except ValueError:k='unparsed'
        if k=='?':k='closure' if 'closure-' in t else 'unit' if 'unit.json' in t else 'none:'+re.sub(r'[^a-z.]','',t.lower())[:14]
        elif 'unit.json' in t:k+='/unit'
        elif 'closure-' in t:k+='/closure'
        c[k]+=1;tc[k][tool]+=1;ex.setdefault(k,f.group(0)[:330] if f else repr(t[:200]))
    print(time.strftime('%H h',time.localtime(now-h*3600-1800)),len(part),{k:round(v*len(part)/len(pick)) for k,v in c.most_common(6)},'| tools',{k:dict(v.most_common(3)) for k,v in tc.items() if k in list(c)[:9] and len(v)>0 and k!='closure'})
for k,v in ex.items():print(k,'=>',v)
