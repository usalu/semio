"""🗄️ For the texts all Macs set aside since a time (copies and notes by worker-readiness), counts the lines that stand neither on live nor in any version of that path in the store: work nobody else has ever seen. Source files only. Reads local copies only, checks each sum, writes a table. Usage, from the checkout root: nice python3 -I set-aside-all.py <hours back> <out.tsv>"""
import collections,glob,os,re,sys,time
R=os.path.expanduser('~/.local/share/semio/set-aside-secured/');S='/Users/Shared/semio-store/v1/';since=(time.time()-float(sys.argv[1])*3600)*1000
E=('.rs','.ts','.tsx','.json','.toml','.wgsl','.css','.txt');T=collections.defaultdict(list)
for m in sorted(os.listdir(R)):
    if not os.path.isdir(R+m):continue
    for n in os.listdir(R+m):
        if not n.endswith('.path'):continue
        x=open(R+m+'/'+n,encoding='utf8',errors='replace').read().split('\n');p=x[0].strip();a=re.match(r'(\d{13})',x[1]) if len(x)>1 else None
        if a and int(a[1])>=since and p.endswith(E) and os.path.isfile(R+m+'/'+n[:-5]) and os.path.getsize(R+m+'/'+n[:-5])<1<<20:T[p].append((m,int(a[1]),n[:-5]))
print(sum(map(len,T.values())),'texts on',len(T),'paths',file=sys.stderr)
import json
sums=collections.defaultdict(set);pat=re.compile(r'"path":\s*("(?:[^"\\]|\\.)*")');hx=re.compile(r'[0-9a-f]{64}')
def walk(o):
    if isinstance(o,dict):
        p=o.get('path')
        if isinstance(p,str) and p in T:sums[p].update(v for v in o.values() if isinstance(v,str) and hx.fullmatch(v))
        for v in o.values():
            if isinstance(v,(dict,list)):walk(v)
    elif isinstance(o,list):
        for v in o:
            if isinstance(v,(dict,list)):walk(v)
for f in glob.glob(S+'origins/*/segments/*.jsonl'):
    for l in open(f,encoding='utf8',errors='replace'):
        if any(json.loads(q) in T for q in pat.findall(l)):
            try:walk(json.loads(l))
            except ValueError:pass
L=lambda b:{x.strip() for x in b.decode('utf8','replace').split('\n') if len(x.strip())>3}
O=[]
for p,ts in T.items():
    seen=L(open(p,'rb').read()) if os.path.isfile(p) else set()
    for s in sums[p]-{t[2] for t in ts}:
        q=S+'blobs/'+s[:2]+'/'+s
        if os.path.isfile(q):seen|=L(open(q,'rb').read())
    for m,a,s in ts:
        sent=s in sums[p];n=len(L(open(R+m+'/'+s,'rb').read())-seen)
        if n>1:O.append((m,a,s,n,'sent' if sent else 'never sent','there' if os.path.isfile(p) else 'absent',p))
with open(sys.argv[2],'w',encoding='utf8') as f:
    f.write('mac\tset aside\tsum\tlines nobody else has\tsent\ton live\tpath\n')
    for o in sorted(O,key=lambda o:(o[0],-o[3])):f.write('\t'.join([o[0],time.strftime('%d. %T',time.localtime(o[1]/1000)),o[2],str(o[3]),*o[4:]])+'\n')
c=collections.defaultdict(lambda:[0,0,set()])
for o in O:
    if o[4]=='never sent':c[o[0]][0]+=1;c[o[0]][1]+=o[3];c[o[0]][2].add(o[6])
for m in sorted(c):print(m,c[m][0],'never sent texts,',len(c[m][2]),'files,',c[m][1],'lines')
