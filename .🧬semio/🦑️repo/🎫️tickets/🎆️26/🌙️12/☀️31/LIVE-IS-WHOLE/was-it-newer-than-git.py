import glob,json,subprocess,collections,re,os,hashlib,time
W='/Users/Shared/semio-store/v1/';A='/private/tmp/claude-501/s/660433929186/scratchpad/';O=[x for x in json.load(open(A+'dec16.json',encoding='utf8')) if x[0] and '(gone by now)' not in x[5]];P={x[5]:x for x in O};q=lambda x:re.sub(r'\s+','',x);Y={}
t0=time.mktime((2026,12,16,22,0,0,0,0,-1))
for f in glob.glob(W+'origins/*/segments/*.jsonl'):
    m=f.split('/')[-3]
    for l in open(f,encoding='utf8',errors='replace'):
        try:r=json.loads(l)
        except ValueError:continue
        p=r.get('path')
        if p in P and m==P[p][4]:
            t=int(r['hlc'].split('-')[0])/1000
            if t0<t<t0+9000:Y.setdefault(p,[]).append((t,r['sha256'],r.get('base') or ''))
H=collections.defaultdict(list)
g=subprocess.Popen(['git','-c','core.quotepath=off','log','--before=2026-12-16T23:00','--no-renames','--raw','--no-abbrev','--format=%x01%ct','HEAD'],stdout=subprocess.PIPE,text=True,encoding='utf8',errors='replace');c=0
for l in g.stdout:
    if l[:1]=='\1':c=int(l[1:])
    elif l[:1]==':':
        h,p=l.rstrip('\n').split('\t',1)
        if p in P:
            b=h.split(' ')[3]
            if b!='0'*40:H[p].append((c,b))
cat=subprocess.Popen(['git','cat-file','--batch'],stdin=subprocess.PIPE,stdout=subprocess.PIPE)
def old(x):
    cat.stdin.write((x+'\n').encode());cat.stdin.flush();h=cat.stdout.readline().split();d=cat.stdout.read(int(h[2]));cat.stdout.read(1);return d.decode('utf8','replace')
s=lambda t:{q(x) for x in t.split('\n') if len(q(x))>3};K=collections.Counter();out=[]
for p,x in P.items():
    if p not in Y or not H[p]:K['no text or no git history']+=1;continue
    sha=sorted(Y[p])[-1][1];g=glob.glob(W+'blobs/'+sha[:2]+'/'+sha+'*')
    if not g:K['no copy']+=1;continue
    y=s(open(g[0],encoding='utf8',errors='replace').read());V=sorted(H[p],reverse=True)[:12];D=[(len(y^s(old(b))),i) for i,(_,b) in enumerate(V)];n,i=min(D);last=s(old(V[0][1]));gone=len(last-y);k='on the latest git text' if i==0 else 'ON AN OLDER git text';k+=', only adds' if gone==0 else ', rewrites too';K[k]+=1;out.append((p,sha,k,x[0],time.strftime('%d.%m.%y',time.localtime(V[0][0]))))
print(len(P),dict(K));T=lambda p:bool(re.search('🧪|test|fixture',p));print('on the latest git text, by area, product code:');[print('  ',n,a) for a,n in collections.Counter('/'.join(o[0].split('/')[:5]) for o in out if o[2].startswith('on the latest') and not T(o[0])).most_common(16)]
json.dump(out,open(A+'dec16b.json','w'),ensure_ascii=False);print('lines of them lacking on live:',sum(o[3] for o in out if o[2].startswith('on the latest')))
