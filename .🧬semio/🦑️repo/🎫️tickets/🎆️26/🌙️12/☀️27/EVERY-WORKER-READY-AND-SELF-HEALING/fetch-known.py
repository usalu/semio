"""🧺️ Fetches the files of `known-left-out/<m>.json` from the machine (one mesh call at a time) and puts the code files into the package they belong to; every text is checked by checksum. Tickets go only into `known-left-out/<m>.texts.json` (base64), nothing else is written as a tree. Usage: fetch-known.py <m08>"""
import base64,collections,glob,hashlib,json,os,subprocess,sys,time
L=os.path.expanduser('~/.local/share/semio/');U=L+'unsealed-2026-12-29/';R='/Users/ueli/Documents/semio/';m=sys.argv[1];F=json.load(open(U+f'known-left-out/{m}.json'));q=[p for p in F if F[p][1]<=1048576];X={};bad=collections.Counter()
while q:
    c=[];w=0
    while q and len(c)<200 and (not c or w+F[q[0]][1]<2_900_000): p=q.pop(0);c.append(p);w+=F[p][1]
    try:
        t=subprocess.run(['repo','fleet','mesh','call','g1-'+m,'read','--input=-','--json','--language=en'],input=json.dumps({'paths':c},ensure_ascii=False).encode(),capture_output=True,timeout=150,env={**os.environ,'SEMIO_REPO_SELF_REINSTALL':'off'},cwd=R).stdout.decode();r=json.JSONDecoder().raw_decode(t[t.index('{"'):])[0]['result']['rows']
    except Exception: r=[];time.sleep(5)
    for y in r:
        if 'base64' in y and hashlib.sha256(base64.b64decode(y['base64'])).hexdigest()==y['sha256']: X[y['path']]=(y['sha256'],y['base64'],y['mtimeMs'])
        elif 'error' in y: X[y['path']]=None
    for p in c:
        if p not in X:
            bad[p]+=1
            if bad[p]<5: q.append(p)
json.dump({p:v for p,v in X.items() if v},open(U+f'known-left-out/{m}.texts.json','w'),ensure_ascii=False);S={}
for d in glob.glob(L+m+'-bring-*-stage'):
    if os.path.isfile(d+'/stage.json') and 'tender' not in d and 'layered' not in d: S[d]=json.load(open(d+'/stage.json'))
D=collections.Counter(p.rsplit('/',k)[0] for d in S for p in S[d]['bases'] for k in(1,2,3,4) if p.count('/')>=k);n=collections.Counter()
for p,v in X.items():
    if not v: n['gone there or refused']+=1;continue
    if '🎫️' in p: n['ticket: text only']+=1;continue
    if os.path.isfile(R+p): n['live has it now']+=1;continue
    if not S: n['text only, this machine has no packages']+=1;continue
    best=None
    for d in S:
        s=0
        for k in range(1,p.count('/')-1):
            a=p.rsplit('/',k)[0]+'/'
            if any(b.startswith(a) for b in S[d]['bases']): s=len(a);break
        if best is None or s>best[0]: best=(s,d)
    d=best[1];f=d+'/tree/'+p;os.makedirs(os.path.dirname(f),exist_ok=True);open(f,'wb').write(base64.b64decode(v[1]));S[d]['bases'][p]=None;n['into '+os.path.basename(d)[len(m)+7:-6]]+=1
for d in S: json.dump(S[d],open(d+'/stage.json','w'),ensure_ascii=False,indent=1)
print(time.strftime('%T'),m,len(F),'asked,',dict(n),'; no answer',sum(v>=5 for v in bad.values()))
