import sqlite3,os,sys,json,hashlib,stat,time,glob,collections
ST='/private/tmp/claude-501/s/608184944292/scratchpad/'
R='/Users/ueli/Documents/semio/';V='/Volumes/semio-store/v1/'
STALE={'g1-m08','g1-m10','g1-m11','g1-m12','g1-m14','g1-m16','g1-m18'}
phase=sys.argv[1];man=ST+'republish-manifest.json';BK=ST+'republish-backup/'
db=sqlite3.connect(ST+'stale-sentinel/idx.sqlite',timeout=300)
def rd(f):
    try:return open(f,'rb').read()
    except Exception:return None
def sh(b):return hashlib.sha256(b).hexdigest()
def put(p,d,expect):
    f=R+p;tmp=f+'.restore-tmp';mode=stat.S_IMODE(os.stat(f).st_mode)
    open(tmp,'wb').write(d);os.chmod(tmp,mode)
    cur=rd(f)
    if cur is None or sh(cur)!=expect:os.remove(tmp);return False
    os.replace(tmp,f);return True
if phase=='1':
    mods=set(l.strip() for l in open(sys.argv[2],encoding='utf-8')) if len(sys.argv)>2 else set()
    cands=[l[2:] if l.startswith('./') else l for l in open(sys.argv[3],encoding='utf-8').read().splitlines()]
    os.makedirs(BK,exist_ok=True);out=[];skip=collections.Counter()
    for p in cands:
        f=R+p
        if '/🗑️generated/' in p or p.endswith('.restore-tmp') or '/.cache/' in p:continue
        try:mt=os.path.getmtime(f)
        except Exception:continue
        b=rd(f)
        if b is None:continue
        L=sh(b)
        rows=db.execute("select ms,seq,org,op,sha from ev where path=? order by ms,seq,hlc",(p,)).fetchall()
        puts=[r for r in rows if r[3]=='put']
        if not puts or puts[-1][4]==L:continue
        first={}
        for r in puts:first.setdefault(r[4],r)
        if L not in first:skip['unpublished-or-inflight']+=1;continue
        N=puts[-1]
        if first[L][0]>=first[N[4]][0] and N[4] in first and first[L][0]==first[N[4]][0]:skip['same']+=1;continue
        if first[N[4]][0]>first[L][0]:skip['journal-newer(inbound)']+=1;continue
        if first[L][2] in STALE and first[L][2]!=first[N[4]][2]:skip['local-from-stale-origin']+=1;continue
        if N[2] not in STALE and N[2]!='g1-server':skip['newest-put-by-other-active']+=1;continue
        if time.time()-mt<180:skip['recently-edited']+=1;continue
        if b'\0' in b[:8192] or len(b)==0:skip['binary']+=1;continue
        v=b[:-1] if b.endswith(b'\n') else b+b'\n'
        open(BK+L,'wb').write(b)
        if put(p,v,L):out.append((p,L,sh(v)));skip['variant-written']+=1
        else:skip['changed-during']+=1
    json.dump({'t':time.time(),'items':out},open(man,'w'),ensure_ascii=False);print(skip)
else:
    m=json.load(open(man));want={v for _,_,v in m['items']};seen=set()
    for f in sorted(glob.glob(V+'origins/g1-m03/segments/*.jsonl'))[-3:]:
        for l in open(f,'rb'):
            for v in want:
                if v.encode() in l:seen.add(v)
    cnt=collections.Counter()
    for p,L,v in m['items']:
        if v not in seen and phase!='force':cnt['not-yet-published']+=1;continue
        orig=rd(BK+L);cur=rd(R+p)
        if cur is not None and sh(cur)==v and orig is not None and sh(orig)==L:
            cnt['restored' if put(p,orig,v) else 'changed-during']+=1
        else:cnt['edited-since(kept)']+=1
    print(cnt)
