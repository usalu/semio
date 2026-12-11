import sys,os,re,time,sqlite3,hashlib,collections,pickle,datetime
R='/Users/ueli/Documents/semio/';V='/Volumes/semio-store/v1/blobs/'
FOUR={'g1-m08','g1-m11','g1-m12','g1-m14'};apply='--apply' in sys.argv
db=sqlite3.connect('file:/private/tmp/claude-501/s/608184944292/scratchpad/stale-sentinel/idx.sqlite?mode=ro',uri=True);db.execute('pragma busy_timeout=120000')
lo=int((time.time()-48*3600)*1000);ck=int(datetime.datetime(2026,12,10,4,47).timestamp()*1000)
EPH=re.compile(r'(^|/)(\.cache|🗑️generated|node_modules|target|dist|\.git|\.turbo|\.next|coverage|__pycache__|\.venv|build-output|logs?)(/|$)|\.(log|tmp|lock|pid|swp|restore-tmp|stage|pyc)$|\.restore-tmp|/runs/|/tmp/')
ps=[r[0] for r in db.execute('select distinct path from ev where ms>=?',(lo,))]
cand={}
for p in ps:
    if os.path.lexists(R+p) or EPH.search(p):continue
    rows=db.execute('select ms,org,op,sha from ev where path=? order by ms,seq',(p,)).fetchall()
    if any(r[2]=='delete' for r in rows):continue
    N=rows[-1]
    if N[2]!='put' or N[1] in FOUR or any(r[1]=='g1-m03' for r in rows) or os.path.isdir(os.path.dirname(R+p)):continue
    cand[p]=rows
print('candidates',len(cand),flush=True)
def anc(p):
    parts=p.split('/');d=os.path.dirname(R+p);a=os.path.dirname(p);out=[]
    while a and not os.path.isdir(R+a):out.append(a);a=os.path.dirname(a)
    return out  # missing ancestors, deepest first
folders=collections.defaultdict(list)
for p in cand:folders[anc(p)[-1]].append(p)
shas={r[3] for rows in cand.values() for r in rows if r[2]=='put' and r[3]}
gs=set(cand);elsewhere=collections.defaultdict(set)
for p,sh in db.execute("select path,sha from ev where op='put' and ms>=?",(lo,)):
    if sh in shas and p not in gs:elsewhere[sh].add(p)
res=[];rep=[]
for F,members in sorted(folders.items()):
    why=[]
    lo_,hi_=F+'/',F+'0'
    dl=db.execute("select path,org from ev where op='delete' and path>=? and path<? limit 1",(lo_,hi_)).fetchone()
    if dl:why.append('delete op exists under folder (%s by %s)'%(dl[0][len(F):][-60:],dl[1]))
    early=db.execute("select path,org from ev where op='put' and ms<? and path>=? and path<? limit 1",(ck,lo_,hi_)).fetchone()
    if early:why.append('a put before the 04:47 stall exists under the folder (%s by %s): it arrived earlier'%(early[0][len(F):][-60:],early[1]))
    mv=[(p,x) for p in members for r in cand[p] if r[3] for x in elsewhere.get(r[3],()) if os.path.lexists(R+x)]
    if mv:why.append('same blob lives elsewhere (%s = %s): possible rename'%(mv[0][0][len(F):][-50:],mv[0][1][-60:]))
    data={}
    for p in members:
        N=cand[p][-1]
        try:d=open(V+N[3][:2]+'/'+N[3],'rb').read()
        except Exception:d=None
        if d is None or hashlib.sha256(d).hexdigest()!=N[3]:why.append('blob missing/corrupt: %s'%p[len(F):][-50:])
        else:data[p]=d
    if not why:
        for p,d in data.items():
            if apply:
                f=R+p;os.makedirs(os.path.dirname(f),exist_ok=True);t=f+'.restore-tmp';open(t,'wb').write(d);os.replace(t,f);res.append(p)
                open('replica-publish-stall/reports/stale-revert-sentinel.md','a').write('| gap-never-arrived-folder | `%s` | whole folder absent, newest put %s by %s, no delete under folder | - | %s | %s | |\n'%(p,cand[p][-1][3][:12],cand[p][-1][1],cand[p][-1][3][:12],cand[p][-1][1]))
    rep.append((F,len(members),'; '.join(why) or 'restored',sorted({cand[p][-1][1] for p in members})))
pickle.dump((rep,res),open(sys.argv[1],'wb'))
print(len(folders),len(res),flush=True)
