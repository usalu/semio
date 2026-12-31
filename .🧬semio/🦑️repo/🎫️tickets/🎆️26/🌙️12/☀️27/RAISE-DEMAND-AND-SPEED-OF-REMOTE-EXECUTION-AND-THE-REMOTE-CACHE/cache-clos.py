import json,os,re,collections,time
A='.cache/b/p/m/fleet/cache-server/v1/main/ac/';now=time.time();R=[]
for d in os.listdir(A):
    for e in os.scandir(A+d):
        try:
            s=e.stat()
            if now-s.st_mtime>4*3600 or s.st_size>60000: continue
            b=open(e.path,'rb').read()
        except OSError:continue
        if b'"project-inference"' not in b:continue
        try:i=b.index(b"{\"version\"");j=json.JSONDecoder().raw_decode(b[i:].decode("utf8","replace"))[0]
        except ValueError:continue
        R.append((j.get('createdMs',s.st_mtime*1000)/1000,j,e.name))
print('entries',len(R));print(json.dumps(R[-1][1])[:900])
T=collections.defaultdict(lambda:[0,collections.Counter(),set(),set(),set()])
seenN=set();seenH=set()
for at,j,n in sorted(R,key=lambda r:r[0]):
    t=T[int(at//1200)];t[0]+=1;t[1][j['producer'].split(':')[0][-22:]]+=1
    for x in j['documents']:
        N,H=x['name'],x['hash'];t[2].add(N);t[3].add(H)
        if N in seenN:t[4].add(N)
        seenN.add(N)
for k in sorted(T):
    n,p,N,H,O=T[k];print(time.strftime('%H:%M',time.localtime(k*1200)),'entries',n,'names',len(N),'contents',len(H),'names seen earlier',len(O),dict(p.most_common(4)))
cn=collections.Counter(len(j['documents']) for a,j,n in R);print('documents per entry',cn.most_common(5))
by=collections.defaultdict(set)
for a,j,n in R:
    by[tuple(sorted(x['hash'] for x in j['documents']))].add(j['digest'])
print('distinct content sets',len(by),'of',len(R),'entries; sets under more than one key',sum(len(v)>1 for v in by.values()))
tool=collections.defaultdict(lambda:[1e18,0,0,set()])
for a,j,n in R:
    f=(j.get('frame') or {}).get('tooling','-')[:8];t=tool[f];t[0]=min(t[0],a);t[1]=max(t[1],a);t[2]+=1;t[3].add(j['producer'].split(':')[0][:26])
print('toolings',len(tool))
for f,t in sorted(tool.items(),key=lambda x:x[1][0]):print(f,time.strftime('%H:%M',time.localtime(t[0])),time.strftime('%H:%M',time.localtime(t[1])),t[2],len(t[3]),'producers')
print([k for k in R[-1][1]],json.dumps(R[-1][1])[-600:])
