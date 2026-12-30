"""🗜️ Copies a machine's unsent texts into ONE database file on the hub (no tree of small files): reads `<m>-look.json` (path: bytes, time), asks the machine through the gate for the texts up to 1 MB, checks each checksum, keeps what live has not. Plugin and product sources first, then tickets; tool output, lock files, private files last or never. Can be ended and started again: what is stored is not asked for again. Table `files(path,sha256,bytes,mtime_ms,live_sha256)`, `texts(sha256,z)`. Usage: pack-copy.py <m05> [code|all]"""
import base64,collections,hashlib,json,os,re,sqlite3,subprocess,sys,time,zlib
m=sys.argv[1];code=len(sys.argv)<3 or sys.argv[2]=='code';S=os.path.expanduser('~/.local/share/semio/');U=S+'unsealed-2026-12-29/';R='/Users/ueli/Documents/semio/';env={**os.environ,'SEMIO_REPO_SELF_REINSTALL':'off'};say=lambda *a:print(time.strftime('%T'),m,*a,flush=True)
private=re.compile(r'(^|/)(\.env[^/]*|settings\.local\.json|id_(rsa|ed25519)[^/]*|credentials[^/]*|[^/]*\.(pem|key|p12|log|lock))$',re.I);L=json.load(open(U+m+'-look.json'));db=sqlite3.connect(S+m+'-unsent.sqlite',timeout=600);db.executescript('create table if not exists files(path text primary key,sha256 text,bytes int,mtime_ms int,live_sha256 text);create table if not exists texts(sha256 text primary key,z blob);create table if not exists left_out(path text primary key,why text)')
have={p:w for p,w in db.execute('select path,mtime_ms from files')};big=[p for p,(z,w) in L.items() if z>1048576];rank=lambda p:(2 if '🎫️tickets' in p else 0 if '🔌️plugins' in p or '🏗️fem' in p or '🛍️products/💻️os' in p else 1,-L[p][1])
T=sorted((p for p,(z,w) in L.items() if z<=1048576 and not private.search(p) and not (code and '🎫️tickets' in p) and abs(have.get(p,0)-w)>2),key=rank);N=collections.Counter();again=collections.Counter();t0=last=time.time();say(len(L),'looked at,',len(T),'to ask for,',len(big),'above 1 MB,',len(have),'stored before')
while T:
    c=[];w=0
    while T and len(c)<200 and (not c or w+L[T[0]][0]<2_950_000): p=T.pop(0);c.append(p);w+=L[p][0]
    rows=[]
    for i in range(6):
        while os.path.exists(S+'hub-slots/quiet-g1-'+m): time.sleep(10)
        try:
            t=subprocess.run(['repo','fleet','mesh','call','g1-'+m,'read','--input=-','--json','--language=en'],input=json.dumps({'paths':c},ensure_ascii=False).encode(),capture_output=True,timeout=200,env=env,cwd=R).stdout.decode();rows=json.JSONDecoder().raw_decode(t[t.index('{"'):])[0]['result']['rows'];break
        except Exception as e: err=type(e).__name__;time.sleep(5)
    got=set()
    for r in rows:
        p=r['path']
        if 'base64' not in r: got.add(p);N['refused or gone']+=1;db.execute('insert or replace into left_out values(?,?)',(p,str(r.get('error'))[:120]));continue
        b=base64.b64decode(r['base64']);h=hashlib.sha256(b).hexdigest()
        if h!=r['sha256']: continue
        got.add(p);l=R+p;v=hashlib.sha256(open(l,'rb').read()).hexdigest() if os.path.isfile(l) else None;s='same as live' if h==v else 'same but line ends' if v and hashlib.sha256(b.replace(b'\r\n',b'\n')).hexdigest()==v else 'live has another' if v else 'only there';N[s]+=1
        if s in('live has another','only there'): db.execute('insert or ignore into texts values(?,?)',(h,zlib.compress(b,6)))
        db.execute('insert or replace into files values(?,?,?,?,?)',(p,h,len(b),int(r['mtimeMs']),v))
    db.commit()
    for p in c:
        if p not in got:
            again[p]+=1
            if again[p]<4: T.append(p)
            else: N['never answered']+=1
    if time.time()-last>60: last=time.time();say(len(T),'to go',dict(N))
for p in big: db.execute('insert or replace into left_out values(?,?)',(p,'above 1 MB'))
db.commit();say('DONE',dict(N),'above 1 MB',[(p[-80:],round(L[p][0]/1e6,1)) for p in big[:10]],len(big),'file',round(os.path.getsize(S+m+'-unsent.sqlite')/2**20,1),'MB',round(time.time()-t0),'s')
g=collections.Counter()
for p,h,v in db.execute('select path,sha256,live_sha256 from files'):
    if h!=v: g[('/'.join(p.split('/')[:3]) if '🎫️tickets' not in p else 'ticket','new' if v is None else 'other')]+=1
print(g.most_common(24))
