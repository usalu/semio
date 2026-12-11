import sqlite3,os,sys,json,glob,hashlib,datetime,collections
ST='/private/tmp/claude-501/s/608184944292/scratchpad/stale-sentinel/'
V='/Volumes/semio-store/v1/';R='/Users/ueli/Documents/semio/'
OUT=sys.argv[1]
db=sqlite3.connect(ST+'idx.sqlite',timeout=300)
def index():
    n=0
    for f in sorted(glob.glob(V+'origins/*/segments/*.jsonl')):
        try:sz=os.path.getsize(f)
        except OSError:continue
        r=db.execute('select off from seg where f=?',(f,)).fetchone();off=r[0] if r else 0
        if sz<=off: continue
        with open(f,'rb') as fh:
            fh.seek(off);buf=fh.read(sz-off)
        end=buf.rfind(b'\n')+1
        for l in buf[:end].splitlines():
            if b'"path":".git/' in l or b'/.git/' in l: continue
            try:e=json.loads(l)
            except Exception: continue
            h=e.get('hlc');p=e.get('path')
            if not h or not p: continue
            a=h.split('-',2);db.execute('insert or ignore into ev values(?,?,?,?,?,?,?,?)',(h,p,int(a[0]),int(a[1]),a[2],e.get('operation'),e.get('sha256'),e.get('base')));n+=1
        db.execute('insert or replace into seg values(?,?)',(f,off+end))
    db.commit();return n
print('indexed',index(),flush=True)
def sha(f):
    try:return hashlib.sha256(open(f,'rb').read()).hexdigest()
    except Exception:return None
T0=datetime.datetime(2026,12,11,2,32,40).timestamp()*1000
SERVER='g1-server'
paths=[r[0] for r in db.execute("select distinct path from ev where org=? and ms>=?",(SERVER,T0))]
print('server paths',len(paths),flush=True)
res=[];cnt=collections.Counter()
for p in paths:
    if p.startswith('.cache/') or '/.cache/' in p: cnt['skip-cache']+=1;continue
    rows=db.execute('select ms,seq,org,op,sha,hlc from ev where path=? order by ms,seq,hlc',(p,)).fetchall()
    srv=[r for r in rows if r[2]==SERVER and r[0]>=T0]
    S=srv[-1]
    first={}
    for r in rows:
        if r[3]=='put' and r[4]: first.setdefault(r[4],r)
    last=rows[-1]
    L=sha(R+p)
    if S[3]!='put': cls='server-nonput-'+S[3]
    elif L==S[4]: cls='A-equal'
    elif L is None: cls='E-local-missing'
    elif L in first and S[4] in first:
        cls='B-apply' if first[L][0]<first[S[4]][0] else ('C-stale-put-keep-local' if first[L][0]>first[S[4]][0] else 'B-sameTime')
    elif L not in first: cls='D-local-unpublished'
    else: cls='X-other'
    cnt[cls]+=1
    if cls!='A-equal': res.append((cls,p,L,S[4],S[0],last[2],last[3],(last[4] or '')))
json.dump({'counts':cnt,'rows':res},open(OUT,'w'),ensure_ascii=False)
print(cnt,flush=True)
