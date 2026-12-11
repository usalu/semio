import sys,os,pickle,sqlite3,hashlib,datetime,collections,stat
V='/Volumes/semio-store/v1/blobs/';R='/Users/ueli/Documents/semio/'
FOUR={'g1-m08','g1-m11','g1-m12','g1-m14'}
db=sqlite3.connect('file:/private/tmp/claude-501/s/608184944292/scratchpad/stale-sentinel/idx.sqlite?mode=ro',uri=True)
g1,g2=pickle.load(open(sys.argv[1],'rb'));apply='--apply' in sys.argv
t=lambda m:datetime.datetime.fromtimestamp(m/1000).strftime('%H:%M:%S')
def sha(f):
    try:return hashlib.sha256(open(f,'rb').read()).hexdigest()
    except Exception:return None
def blob(h):
    try:
        d=open(V+h[:2]+'/'+h,'rb').read()
        return d if hashlib.sha256(d).hexdigest()==h else None
    except Exception:return None
res=[]
for g in g2:
    p=g['path'];f=R+p
    rows=db.execute("select hlc,ms,seq,org,op,sha,base from ev where path=? order by ms,seq",(p,)).fetchall()
    cur=None;legit=None;first={};cnt_stale=0
    for h,ms,sq,org,op,s,b in rows:
        if op!='put':cur=None;continue
        first.setdefault(s,(ms,org,b))
        ok=org not in FOUR or (b is not None and b==cur) or cur is None and False
        if ok:legit=(h,ms,org,s,b)
        cur=s
    L=sha(f)
    anc=set();x=legit[3] if legit else None
    while x and x in first and x not in anc:
        anc.add(x);x=first[x][2]
    ch=collections.defaultdict(set)
    for s,(ms,org,b) in first.items():
        if b:ch[b].add(s)
    desc=set();st=[legit[3]]
    while st:
        for d in ch.get(st.pop(),()):
            if d not in desc and d!=legit[3]:desc.add(d);st.append(d)
    r=dict(path=p,L=L,legit=legit,sentinelT=g['T'][5],C=g['C'],mt=os.path.getmtime(f) if os.path.exists(f) else None)
    if L is None:r['cls']='missing-locally'
    elif L==legit[3]:r['cls']='equals-newest'
    elif L in desc:r['cls']='real-edit-since'
    elif L in anc:r['cls']='older-ancestor'
    elif L in first:r['cls']='other-known-version'
    else:r['cls']='unknown-content'
    r['Lfirst']=(t(first[L][0]),first[L][1]) if L in first else None
    r['status']=''
    if r['cls'] in('older-ancestor','other-known-version') and legit:
        data=blob(legit[3])
        if data is None:r['status']='no-blob'
        else:
            r['status']='dry'
            if apply and sha(f)==L:
                tmp=f+'.restore-tmp';mode=stat.S_IMODE(os.stat(f).st_mode)
                open(tmp,'wb').write(data);os.chmod(tmp,mode)
                if sha(f)!=L:os.remove(tmp);r['status']='skipped-edited-during'
                else:os.replace(tmp,f);r['status']='restored'
    res.append(r)
pickle.dump(res,open(sys.argv[2],'wb'))
print(collections.Counter((r['cls'],r['status']) for r in res))
print(collections.Counter(r['cls'] for r in res if r['cls']=='equals-newest' and r['legit'][3]!=r['sentinelT']))
for r in res:
    if r['cls']!='equals-newest':print(r['cls'],r['status'],r['path'][-70:],'L',r['L'] and r['L'][:8],'legit',r['legit'][2][-3:],t(r['legit'][1]),r['legit'][3][:8],'Lfirst',r['Lfirst'])
