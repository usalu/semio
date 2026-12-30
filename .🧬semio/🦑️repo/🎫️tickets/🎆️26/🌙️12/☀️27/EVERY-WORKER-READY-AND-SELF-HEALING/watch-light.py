"""🪶️ One light watch for all machines that begin to send old work: the last version of every path stands in one small sqlite file (8 bytes of the path's hash, 8 of the digest, origin, time), afterwards only the grown tail of each journal is read. For every put of a watched machine it counts new paths, edits on the present version, edits that name the present version as their base although they were WRITTEN BEFORE it (15 such files broke live on 29 December, from m18), and puts over another version; each of the last two kinds gets a CASE line with a mark (further work, older, rival, names gone, unclear) and, if it is not further work, goes into a way-back stage (a proposal, in batches). Also EVENT lines for ground, new start, first put and a falling file count. Log: ~/.local/share/semio/watch-2026-12-29.log. Store records only. Usage: watch-light.py <m18=10:11:05> <m08=10:07:00> …"""
import difflib,glob,hashlib,json,os,re,resource,shutil,sqlite3,sys,time
S='/Users/Shared/semio-store/v1/';O=S+'origins/';L=os.path.expanduser('~/.local/share/semio/');U=L+'unsealed-2026-12-29/';x=time.localtime()
W={a.split('=')[0]:time.mktime((x.tm_year,x.tm_mon,x.tm_mday,*map(int,a.split('=')[1].split(':')),0,0,-1))*1000 for a in sys.argv[1:]}
f=lambda t:time.strftime('%H:%M:%S',time.localtime(t/1000));LOG=open(L+'watch-2026-12-29.log','a');say=lambda *a:print(time.strftime('%H:%M:%S'),*a,file=LOG,flush=True)
db=sqlite3.connect(L+'heads-light.sqlite',isolation_level=None);db.execute('pragma journal_mode=off');db.execute('pragma synchronous=off');db.execute('pragma cache_size=-16000')
db.execute('create table if not exists h(k blob primary key,t integer,o integer,d blob) without rowid');db.execute('create table if not exists f(n text primary key,at integer)');db.execute('create table if not exists s(m text,k blob,d blob,w integer,primary key(m,k,d)) without rowid')
key=lambda b:hashlib.blake2b(b,digest_size=8).digest();E1=re.compile(rb'"hlc":"(\d{13})-(\d+)-(g1-[a-z0-9]+)"');P1=re.compile(rb'"path":"((?:[^"\\]|\\.)*)"');D1=re.compile(rb'"sha256":"([0-9a-f]{64})"');OP=re.compile(rb'"operation":"(\w+)"');B1=re.compile(rb'"base":"([0-9a-f]{64})"')
ORG={};onum=lambda b:ORG.setdefault(b,len(ORG)) if b in ORG or len(ORG)<200 else 199
for i,b in enumerate([b'g1-server']+[b'g1-m%02d'%i for i in range(1,60)]): ORG[b]=i
ONAME={v:k.decode() for k,v in ORG.items()}
def lines():
    for g in glob.glob(O+'*/segments/*.jsonl'):
        n='/'.join(g.split('/')[-3:])
        if n.split('/')[-1].startswith('._'): continue
        r=db.execute('select at from f where n=?',(n,)).fetchone();at=r[0] if r else 0
        try:
            if os.path.getsize(g)<=at: continue
            with open(g,'rb') as h:
                h.seek(at)
                for l in h:
                    if not l.endswith(b'\n'): break
                    at+=len(l);yield l
        except OSError: continue
        db.execute('insert or replace into f values(?,?)',(n,at))
def risk(m):
    try:return {c[0]:(c[1],c[3]) for c in (l.rstrip('\n').split('\t') for l in open(U+m+'-risk.tsv')) if len(c)>3}
    except OSError:return {}
RISK={m:risk(m) for m in W}
for m in W:
    try:
        for l in open(U+m+'-older-left.tsv').read().split('\n')[1:]:
            c=l.split('\t')
            if len(c)>2: RISK[m][c[0]]=(c[1],'old-version')
    except OSError: pass
def saved(m):
    db.execute('begin');n=0
    try:
        for l in (l for f in('.saved.tsv','.earlier.tsv') if os.path.exists(U+m+f) for l in open(U+m+f)):
            c=l.split('\t')
            if len(c)>5 and len(c[1])==64: db.execute('insert or ignore into s values(?,?,?,?)',(m,key(json.dumps(c[0],ensure_ascii=False)[1:-1].encode()),bytes.fromhex(c[1])[:8],int(c[2] or 0)));n+=1
    except OSError: pass
    db.execute('commit');return n
def text(d):
    p=d.hex();q=S+'blobs/'+p[:2]+'/'
    if len(p)==64:return q+p
    for e in os.scandir(q):
        if e.name.startswith(p): return q+e.name
NAME=re.compile(r'^\s*(?:export\s+(?:default\s+)?(?:async\s+)?(?:abstract\s+)?(?:const|let|function\*?|class|interface|type|enum)|pub(?:\([^)]*\))?\s+(?:async\s+|unsafe\s+|const\s+)*(?:fn|struct|enum|trait|type|mod|const|static))\s+(\w+)')
def verdict(m,path,k,d,old):
    t,o,b=old;w=db.execute('select w from s where m=? and k=? and d=?',(m,k,d[:8])).fetchone();w=w[0] if w else None;r=RISK[m].get(path);same=r and bytes.fromhex(r[0])[:8]==d[:8] if r and len(r[0])==64 else False
    try:
        A,B=[open(text(v),errors='replace').read().splitlines() for v in(b,d)];z=list(difflib.unified_diff(A,B,n=0,lineterm=''))[2:];lost=sum(v[0]=='-' for v in z);new=sum(v[0]=='+' for v in z);nm=lambda T:{v[1] for v in map(NAME.match,T) if v};away=sorted(nm(A)-nm(B))
    except (OSError,TypeError): return '| UNCLEAR, a text is not in the store'
    other=ONAME.get(o) not in('g1-server','g1-'+m)
    v='OLDER (risk list)' if same and r[1] in('conflict','clean-merge','old-version') else 'RIVAL: the version before came from '+ONAME.get(o,'?') if lost and other else 'FURTHER WORK (risk list)' if same and r[1]=='live-is-base' and not(w and w<=t//10**6) else 'UNCLEAR, read it' if w is None else 'FURTHER WORK (by date and lines)' if w>t//10**6 and new>=lost else 'OLDER: written before the version it replaces' if w<=t//10**6 and lost else 'UNCLEAR, read it: written before, loses no line'
    if away: v='NAMES GONE '+','.join(away[:8])+' ('+v+')'
    return f"| {v}; written there {f(w) if w else 'not known'}, version before {time.strftime('%d. %H:%M',time.localtime(t//10**6//1000))}; lines lost {lost}, new {new}"
def back(m,rows):
    n=m+'-blind-back-'+time.strftime('%H%M%S')+'-stage';d=L+n+'/';B={}
    for path,sha,old in rows:
        q=text(old[2])
        if not q: continue
        o=d+'tree/'+path;os.makedirs(os.path.dirname(o),exist_ok=True);shutil.copyfile(q,o);B[path]=sha.hex()
    if not B: return 'nothing (no text in the store)'
    json.dump({'version':1,'id':n,'lane':'agent','title':'the versions before this machine published another text over them; proposal','bases':B,'deletes':[]},open(d+'stage.json','w'),ensure_ascii=False,indent=1);return n
def rd(p):
    for _ in range(3):
        try:return json.load(open(p))
        except (OSError,ValueError): time.sleep(.3)
    return {}
C={m:{'new':0,'edit':0,'right base, written before':0,'over, other base':0,'over, no base':0,'delete':0,'old work':0} for m in W};todo=[];st={};top={};lined=0;batched=time.time();put=set();t1=time.time()
for m in W: say(m,'saved list read,',saved(m),'rows; watched from',f(W[m]))
mem=lambda:resource.getrusage(resource.RUSAGE_SELF).ru_maxrss//2**20
first=True
while True:
    db.execute('begin');held=[]
    for l in lines():
        e,p=E1.search(l),P1.search(l)
        if not e or not p: continue
        t=int(e[1])*10**6+int(e[2]);d=D1.search(l);d=bytes.fromhex(d[1].decode()) if d else b'';k=key(p[1]);m=e[3].decode()[3:]
        if m in W and int(e[1])>=W[m]: held.append((t,m,p[1],k,d,l));continue
        db.execute('insert into h values(?,?,?,?) on conflict(k) do update set t=excluded.t,o=excluded.o,d=excluded.d where excluded.t>t',(k,t,onum(e[3]),d[:8]))
    for t,m,p,k,d,l in sorted(held,key=lambda r:r[0]):
        old=db.execute('select t,o,d from h where k=?',(k,)).fetchone();path=json.loads(b'"'+p+b'"');b=B1.search(l);b=bytes.fromhex(b[1].decode())[:8] if b else None;c=C[m];op=OP.search(l)[1]
        if m not in put: put.add(m);say('EVENT',m,'FIRST PUT since the mark',f(t//10**6),op.decode(),d.hex()[:10],'base',b.hex()[:10] if b else 'NONE',path)
        if op!=b'put': c['delete']+=1
        elif old is None or old[2]==b'': c['new']+=1
        elif old[2]==d[:8]: c['edit']+=1
        elif old[2]==b:
            w=db.execute('select w from s where m=? and k=? and d=?',(m,k,d[:8])).fetchone()
            if w and w[0]*10**6<old[0] and ONAME.get(old[1])!='g1-'+m: c['right base, written before']+=1;todo.append((m,path,k,d,old,t))
            else: c['edit']+=1
        elif old[0]<t: c['over, other base' if b else 'over, no base']+=1;todo.append((m,path,k,d,old,t))
        if db.execute('select 1 from s where m=? and k=? and d=?',(m,k,d[:8])).fetchone(): c['old work']+=1
        db.execute('insert into h values(?,?,?,?) on conflict(k) do update set t=excluded.t,o=excluded.o,d=excluded.d where excluded.t>t',(k,t,onum(b'g1-'+m.encode()),d[:8]))
    db.execute('commit')
    if first: first=False;say(db.execute('select count(*) from h').fetchone()[0],'paths known after',round(time.time()-t1),'s, memory at most',mem(),'MB')
    for m in W:
        a,t=rd(O+'g1-'+m+'/activity.json'),rd(O+'g1-'+m+'/attest.json');q=t.get('queue') or {};s=(t.get('publishGround'),a.get('startedMs'));n=t.get('files') or top.get(m,0)
        if a and t and s!=st.get(m): say('EVENT',m,'ground',s[0],'started',f(s[1] or 0),'files',n,'of',t.get('expected'),'to write',q.get('checkout'),'| before',st.get(m));st[m]=s
        if top.get(m,0)-n>=200: say('EVENT',m,'files fell from',top[m],'to',n);top[m]=n
        top[m]=max(top.get(m,0),n)
        if time.time()-lined>60: say(m,'count',C[m],'| ground',s[0],'files',n,'to write',q.get('checkout'),'turn',round((a.get('turnMs') or 0)/1000),a.get('stage'))
    if time.time()-lined>60: lined=time.time()
    if todo and time.time()-batched>45:
        batched=time.time();B,todo=todo[:400],todo[400:];bad={}
        for m,path,k,d,old,t in B:
            v=verdict(m,path,k,d,old);say('CASE',m,f(t//10**6),d.hex()[:10],'over',old[2].hex()[:10],ONAME.get(old[1],'?'),path,v)
            if not v.startswith('| FURTHER'): bad.setdefault(m,[]).append((path,d,old))
        for m,r in bad.items(): say('EVENT',m,'way back prepared:',back(m,r),len(r),'of',len(B),'cases; still to compare',len(todo))
    time.sleep(5)
