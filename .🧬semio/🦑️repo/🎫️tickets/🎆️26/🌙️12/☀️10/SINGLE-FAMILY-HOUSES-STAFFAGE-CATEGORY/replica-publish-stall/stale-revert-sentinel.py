import sqlite3,os,sys,glob,json,hashlib,stat,datetime,collections,time
ST='/private/tmp/claude-501/s/608184944292/scratchpad/stale-sentinel/'
V='/Volumes/semio-store/v1/'
R='/Users/ueli/Documents/semio/'
LOG=os.path.join(os.path.dirname(os.path.abspath(__file__)),'reports','stale-revert-sentinel.md')
FOUR={'g1-m08','g1-m11','g1-m12','g1-m14','g1-m16','g1-m18','g1-m10'}
os.makedirs(ST,exist_ok=True)
def _w(h1,m1,h2,m2):return (datetime.datetime(2026,12,10,h1,m1).timestamp()*1000,datetime.datetime(2026,12,10,h2,m2).timestamp()*1000)
BAD_WINDOWS=[_w(22,30,22,41),_w(17,55,17,58)]
STAFFAGE='🎓️teaching/🏛️architecture/🧍️staffage/'
STALE_PUTTERS=FOUR|{'g1-server'}
def recent(f):
    try:return time.time()-os.path.getmtime(f)<600
    except Exception:return False
def bad_target(ms):return any(a<=ms<=b for a,b in BAD_WINDOWS)
def held_paths():
    try:return {l.strip() for l in open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'held-paths.txt')) if l.strip()}
    except Exception:return set()
def report_only(p):return p.startswith(STAFFAGE) or os.path.exists(os.path.join(os.path.dirname(os.path.abspath(__file__)),'report-only.flag'))
db=sqlite3.connect(ST+'idx.sqlite',timeout=300)
db.executescript('create table if not exists ev(hlc text,path text,ms int,seq int,org text,op text,sha text,base text,unique(hlc,path));create index if not exists ev_path on ev(path);create index if not exists ev_ms on ev(ms);create table if not exists seg(f text primary key,off int);')
def index():
    n=0
    for f in sorted(glob.glob(V+'origins/*/segments/*.jsonl')):
        sz=os.path.getsize(f);r=db.execute('select off from seg where f=?',(f,)).fetchone();off=r[0] if r else 0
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
def fmt(ms):return datetime.datetime.fromtimestamp(ms/1000).strftime('%H:%M:%S')
def newest_authored(rows,exclude=()):
    first={}
    for r in rows:
        if r[4]=='put':first.setdefault(r[5],r)
    cand=[r for sh,r in first.items() if r[3] not in FOUR and sh not in exclude and not bad_target(r[1])]
    return (max(cand,key=lambda r:(r[1],r[2])) if cand else None),first
def evaluate(p):
    rows=db.execute('select hlc,ms,seq,org,op,sha,base from ev where path=? order by ms,seq,hlc',(p,)).fetchall()
    if not rows: return None,'no-history'
    E=rows[-1]
    if E[4]!='put': return None,'last-not-put'
    if E[3] not in STALE_PUTTERS: return None,'last-origin-'+E[3]
    C=E[5];T,first=newest_authored(rows)
    if first[C][0]==E[0]: return None,'genuine-first-put'
    if T is None or T[5]==C: return None,'no-newer-authored'
    if T[1]<=first[C][1]: return None,'stale-bytes-not-older'
    return (E,C,T,first[C]),'candidate'
def own_skip(p,cur,tg):
    """🛡️ True when cur is g1-m03's own authored first put and tg does not descend from it through stated bases; logs each such pair once."""
    ps=db.execute("select sha,org,base from ev where path=? and op='put' order by ms,seq",(p,)).fetchall()
    first={}
    for h,o,b in ps:first.setdefault(h,(o,b))
    if cur not in first or first[cur][0]!='g1-m03':return False
    up={h:b for h,(o,b) in first.items()};x=tg;seen=set()
    while x and x not in seen:
        if x==cur:return False
        seen.add(x);x=up.get(x)
    sk=os.path.join(os.path.dirname(os.path.abspath(__file__)),'own-skips.txt');k='%s %s %s'%(p,cur[:8],tg[:8])
    try:known=set(open(sk).read().split('\n'))
    except Exception:known=set()
    if k not in known:
        open(sk,'a').write(k+'\n')
        open(LOG,'a').write('| skip-own-bytes | `%s` | disk %s is g1-m03 authored; %s does not descend by stated bases | - | - | %s | - | - | |\n'%(p,cur[:8],tg[:8],tg[:8]))
    return True
def sha(f):
    try:return hashlib.sha256(open(f,'rb').read()).hexdigest()
    except Exception:return None
def run(since,apply,mt=0):
    ps=[r[0] for r in db.execute('select distinct path from ev where ms>=? and org in (%s)'%','.join('?'*len(STALE_PUTTERS)),(since,)+tuple(sorted(STALE_PUTTERS)))]
    cnt=collections.Counter();out=[];held=held_paths()
    for p in ps:
        if p in held:cnt['held']+=1;continue
        res,why=evaluate(p)
        if not res: cnt[why]+=1;continue
        E,C,T,F=res;f=R+p;cur=sha(f)
        if cur==C and os.path.getmtime(f)<mt: cnt['deferred-older-mtime']+=1;continue
        if cur!=C: cnt['file-differs(edited-or-already-fixed)']+=1;continue
        tg=T[5]
        if own_skip(p,C,tg):cnt['skip-own-bytes']+=1;continue
        try:data=open(V+'blobs/'+tg[:2]+'/'+tg,'rb').read()
        except Exception:cnt['blob-missing']+=1;continue
        if hashlib.sha256(data).hexdigest()!=tg:cnt['blob-corrupt']+=1;continue
        st='would-restore'
        if apply and report_only(p):st='report-only-staffage'
        elif apply and recent(f):st='skipped-recent-edit'
        elif apply:
            tmp=f+'.restore-tmp';mode=stat.S_IMODE(os.stat(f).st_mode)
            open(tmp,'wb').write(data);os.chmod(tmp,mode)
            if sha(f)!=C:os.remove(tmp);cnt['edited-during-restore']+=1;continue
            os.replace(tmp,f);st='restored'
        cnt[st]+=1;out.append((p,E[3],fmt(E[1]),C[:12],tg[:12],T[3],fmt(T[1]),st))
    if apply and any(o[7]=='restored' for o in out):
        new=not os.path.exists(LOG)
        with open(LOG,'a') as fh:
            if new:fh.write('# Stale Revert Sentinel\n\nRestores by lineage. Columns: path, stale origin, stale put time, stale sha, restored sha, real author, real put time.\n\n| logged | path | stale origin | stale put | stale sha | restored sha | author | author put |\n|---|---|---|---|---|---|---|---|\n')
            now=datetime.datetime.now().strftime('%H:%M:%S')
            for o in [o for o in out if o[7]=='restored']:fh.write('| %s | `%s` | %s | %s | %s | %s | %s | %s |\n'%((now,)+o[:7]))
    return out,cnt
if __name__=='__main__':
    a=sys.argv[1:]
    if a[0]=='index':print('indexed',index())
    elif a[0]=='hist':
        for r in db.execute('select hlc,org,op,substr(sha,1,12),substr(base,1,12) from ev where path=? order by ms,seq',(a[1],)):print(r[0],fmt(int(r[0].split('-')[0])),r[1:])
    else:
        hh,mm=map(int,a[1].split(':'));d=datetime.datetime.now().replace(hour=hh,minute=mm,second=0,microsecond=0)
        mt=0
        for x in a:
            if x.startswith('--mtime='):h2,m2=map(int,x[8:].split(':'));mt=d.replace(hour=h2,minute=m2).timestamp()
        index();out,cnt=run(int(d.timestamp()*1000),'--apply' in a,mt)
        print(dict(cnt))
        for o in out:print(*o)
