"""🪶️ One light watch for all machines that begin to send old work: the last version of every path stands in one small sqlite file (8 bytes of the path's hash, 8 of the digest, origin, time), afterwards only the grown tail of each journal is read. For every put of a watched machine it counts new paths, edits on the present version, edits that name the present version as their base although they were WRITTEN BEFORE it (15 such files broke live on 29 December, from m18), and puts over another version; each of the last two kinds gets a CASE line with a mark (further work, older, rival, names gone, unclear) and, if it is not further work, goes into a way-back stage (a proposal, in batches). Also EVENT lines for ground, new start, first put and a falling file count. Log: ~/.local/share/semio/watch-2026-12-29.log. Store records only. Usage: watch-light.py <m18=10:11:05> <m08=10:07:00> …"""
import collections,difflib,glob,hashlib,json,os,re,resource,shutil,sqlite3,sys,time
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
HI=None
def history():
    """The table of all earlier texts per path, built once by history-build.py; off until it says it is whole."""
    p=L+'history-light.sqlite'
    if not os.path.isfile(p): return None
    d=sqlite3.connect(p,isolation_level=None,timeout=60);d.execute('pragma synchronous=off');d.execute('pragma cache_size=-8000')
    return d if d.execute("select 1 from sqlite_master where name='whole'").fetchone() else None
HRULE=re.compile(r'(^|/)(\.git|🗑️?generated|🤖️?generated)/');SER={}
def note(p,d,t,o): HI and d and HI.execute('insert into p values(?,?,?,?) on conflict(k,d) do update set o=case when excluded.t<t then excluded.o else o end,t=min(t,excluded.t)',(key(p),d[:8],t,o))
def undone(m,path,k,d,old,t):
    """An old text back although the replaced version is named correctly: it stood for this path before that version, by another machine or more than an hour earlier. Ten within ten minutes from one machine ring once."""
    if not HI or not old or old[2] in(b'',d[:8]) or HRULE.search(path) or meant(m,path): return
    a=HI.execute('select t,o from p where k=? and d=?',(k,d[:8])).fetchone()
    if not a or a[0]>=old[0] or (a[1]==old[1] and old[0]-a[0]<3600*10**9): return
    s=SER.setdefault(m,{'at':[],'rang':False,'n':0,'paths':[],'of':{},'from':[]});now=t//10**9;s['at']=[x for x in s['at'] if now-x<600]+[now];s['n']+=1;s['last']=time.time();s['paths'][3:]=[];s['paths'].append(path);s['of'][ONAME.get(old[1],'?')]=s['of'].get(ONAME.get(old[1],'?'),0)+1;s['from']=[min(s['from']+[a[0]]),max(s['from']+[a[0]])]
    if len(s['at'])<10 and not s['rang']: say('an older text put back,',m,s['n'],path)
    elif not s['rang']:
        s['rang']=True;w=lambda x:time.strftime('%d. %H:%M',time.localtime(x//10**9));day=time.strftime('%d')
        say('EVENT OLD TEXTS COME BACK from',m,'with the right base:',s['n'],'so far, e.g.',s['paths'][:3],'| the texts are from',w(s['from'][0]),'to',w(s['from'][1]),'| versions replaced of',s['of'],f'| list: python3 -I put-back.py {day} {day} (folder unsealed-2026-12-29), way back: way-back.py, landing by the main session')
def ended():
    for m,s in list(SER.items()):
        if time.time()-s['last']>300:
            if s['rang']: say('the series of old texts from',m,'has ended:',s['n'],'in all, versions replaced of',s['of'])
            del SER[m]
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
SENDS={'m07','m10','m14','m16','m21','server'}
def entry(o,path,t=None,before=None):
    """The journal line of machine `o` for `path` at time `t`, or the newest one of any machine before `before`."""
    q=json.dumps(path,ensure_ascii=False).encode();best=None
    for g in glob.glob(O+(o or 'g1-*')+'/segments/*.jsonl'):
        if g.split('/')[-1].startswith('._') or t and os.path.getmtime(g)*1000<t//10**6-60000: continue
        with open(g,'rb') as h:
            for l in h:
                if q in l:
                    e=E1.search(l);n=int(e[1])*10**6+int(e[2])
                    if t and n==t: return json.loads(l)
                    if before and n<before and (best is None or n>best[0]): best=(n,json.loads(l))
    return best[1] if best else None
def gone(path,old):
    """The lines the earlier version had added to what it was built on and live lacks now; None when a text is missing."""
    a=entry(ONAME.get(old[1]),path,t=old[0]);b=a and a.get('base')
    if a and not b: x=entry(None,path,before=old[0]);b=x and x.get('sha256')
    try:
        T=lambda s:collections.Counter(open(S+'blobs/'+s[:2]+'/'+s,errors='replace').read().splitlines()) if s else collections.Counter()
        A=collections.Counter(open(text(old[2]),errors='replace').read().splitlines());now='/Users/ueli/Documents/semio/'+path
        return [l for l in (A-T(b))-(collections.Counter(open(now,errors='replace').read().splitlines()) if os.path.isfile(now) else collections.Counter()) if len(l.strip())>3]
    except (OSError,TypeError): return None
def ages(path,new,old):
    """Which of two texts of a path appeared first in any journal: words for the line of the alarm."""
    q=json.dumps(path,ensure_ascii=False).encode();F={}
    for g in glob.glob(O+'*/segments/*.jsonl'):
        if g.split('/')[-1].startswith('._'): continue
        with open(g,'rb') as h:
            for l in h:
                if q in l:
                    d=D1.search(l);e=E1.search(l)
                    if d and e: s=d[1].decode()[:16];F[s]=min(F.get(s,(9e15,'')),(int(e[1]),e[3].decode()[3:]))
    a,b=F.get(new.hex()[:16]),F.get(old.hex()[:16])
    if not a or not b: return 'age not known'
    w=lambda x:time.strftime('%d. %H:%M',time.localtime(x[0]/1000))+' by '+x[1]
    return ('OLDER TEXT OVER NEWER' if a[0]<b[0] else 'newer text over older')+f' (first seen {w(a)}, the replaced one {w(b)})'
def meant(m,path): return m=='server' and any(os.path.isfile(d+'/'+path) for d in glob.glob(L+'*-rollback-'+time.strftime('%Y-%m-%d')))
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
rowtop={};rival=[];C={m:{'new':0,'edit':0,'right base, written before':0,'over, other base':0,'over, no base':0,'delete':0,'old work':0} for m in W};todo=[];st={};top={};lined=0;batched=time.time();put=set(SENDS)|{'m18'};t1=time.time()
for m in W: say(m,'saved list read,',saved(m),'rows; watched from',f(W[m]))
mem=lambda:resource.getrusage(resource.RUSAGE_SELF).ru_maxrss//2**20
first=True;say('old texts with the right base:','watched' if history() else 'NOT watched yet, the table history-light.sqlite is not built')
while True:
    HI=HI or history();HI and HI.execute('begin')
    db.execute('begin');held=[]
    for l in lines():
        e,p=E1.search(l),P1.search(l)
        if not e or not p: continue
        t=int(e[1])*10**6+int(e[2]);d=D1.search(l);d=bytes.fromhex(d[1].decode()) if d else b'';k=key(p[1]);m=e[3].decode()[3:]
        if m in W and int(e[1])>=W[m]: held.append((t,m,p[1],k,d,l));continue
        note(p[1],d,t,onum(e[3]))
        db.execute('insert into h values(?,?,?,?) on conflict(k) do update set t=excluded.t,o=excluded.o,d=excluded.d where excluded.t>t',(k,t,onum(e[3]),d[:8]))
    for t,m,p,k,d,l in sorted(held,key=lambda r:r[0]):
        old=db.execute('select t,o,d from h where k=?',(k,)).fetchone();path=json.loads(b'"'+p+b'"');b=B1.search(l);b=bytes.fromhex(b[1].decode())[:8] if b else None;c=C[m];op=OP.search(l)[1]
        if m not in put: put.add(m);say('EVENT',m,'FIRST PUT since the mark',f(t//10**6),op.decode(),d.hex()[:10],'base',b.hex()[:10] if b else 'NONE',path)
        if op==b'put': undone(m,path,k,d,old,t);note(p,d,t,onum(b'g1-'+m.encode()))
        if op!=b'put': c['delete']+=1
        elif old is None or old[2]==b'': c['new']+=1
        elif old[2]==d[:8]: c['edit']+=1
        elif old[2]==b:
            w=db.execute('select w from s where m=? and k=? and d=?',(m,k,d[:8])).fetchone()
            if w and w[0]*10**6<old[0] and ONAME.get(old[1])!='g1-'+m: c['right base, written before']+=1;(m in SENDS or todo.append((m,path,k,d,old,t)))
            else: c['edit']+=1
        elif old[0]<t: c['over, other base' if b else 'over, no base']+=1;(m in SENDS or todo.append((m,path,k,d,old,t)))
        if op==b'put' and old and old[2] not in(b'',d[:8],b) and old[0]<t and ONAME.get(old[1])!='g1-'+m: rival.append((time.time()+60,m,path,d,old,t))
        if db.execute('select 1 from s where m=? and k=? and d=?',(m,k,d[:8])).fetchone(): c['old work']+=1
        db.execute('insert into h values(?,?,?,?) on conflict(k) do update set t=excluded.t,o=excluded.o,d=excluded.d where excluded.t>t',(k,t,onum(b'g1-'+m.encode()),d[:8]))
    db.execute('commit');HI and HI.execute('commit');ended()
    if first: first=False;say(db.execute('select count(*) from h').fetchone()[0],'paths known after',round(time.time()-t1),'s, memory at most',mem(),'MB')
    for m in W:
        a,t=rd(O+'g1-'+m+'/activity.json'),rd(O+'g1-'+m+'/attest.json');q=t.get('queue') or {};s=(t.get('publishGround'),a.get('startedMs'));n=t.get('files') or top.get(m,0)
        if a and t and s!=st.get(m): say('EVENT',m,'ground',s[0],'started',f(s[1] or 0),'files',n,'of',t.get('expected'),'to write',q.get('checkout'),'| before',st.get(m));st[m]=s
        R=t.get('manifestRows') or rowtop.get(m,0)
        if rowtop.get(m,0)-R>=200: say('EVENT',m,'files fell from',top[m],'to',n,'shared rows from',rowtop.get(m),'to',R);top[m]=n;rowtop[m]=R
        elif top.get(m,0)-n>=200: say(m,'files fell from',top[m],'to',n,', shared rows did not: loose git objects tidied away');top[m]=n
        rowtop[m]=max(rowtop.get(m,0),R)
        top[m]=max(top.get(m,0),n)
        if time.time()-lined>60: say(m,'count',C[m],'| ground',s[0],'files',n,'to write',q.get('checkout'),'turn',round((a.get('turnMs') or 0)/1000),a.get('stage'))
    if time.time()-lined>60: lined=time.time()
    while rival and rival[0][0]<time.time():
        _,m,path,d,old,t=rival.pop(0)
        if meant(m,path): say('a landing of the hub, meant:',path);continue
        g=gone(path,old);w=f"{m} over {ONAME.get(old[1],'?')[3:]} after {round((t//10**6-old[0]//10**6)/60000)} min, {f(t//10**6)}, {d.hex()[:10]} over {old[2].hex()[:10]} {path}"
        if g: say('EVENT LINES GONE',len(g),w,'|',ages(path,d,old[2]),'|',[x.strip()[:90] for x in g[:3]])
        else: say('over another version,','a text is missing' if g is None else 'nothing lost',w)
    if todo and time.time()-batched>45:
        batched=time.time();B,todo=todo[:400],todo[400:];bad={}
        for m,path,k,d,old,t in B:
            v=verdict(m,path,k,d,old);say('CASE',m,f(t//10**6),d.hex()[:10],'over',old[2].hex()[:10],ONAME.get(old[1],'?'),path,v)
            if not v.startswith('| FURTHER'): bad.setdefault(m,[]).append((path,d,old))
        for m,r in bad.items(): say('EVENT',m,'way back prepared:',back(m,r),len(r),'of',len(B),'cases; still to compare',len(todo))
    time.sleep(5)
