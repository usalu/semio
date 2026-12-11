import sys,os,pickle,sqlite3,hashlib,datetime,difflib,collections,stat
V='/Volumes/semio-store/v1/blobs/';R='/Users/ueli/Documents/semio/'
db=sqlite3.connect('file:/private/tmp/claude-501/s/608184944292/scratchpad/stale-sentinel/idx.sqlite?mode=ro',uri=True)
g1,g2=pickle.load(open(sys.argv[1],'rb'));apply='--apply' in sys.argv
def t(m):return datetime.datetime.fromtimestamp(m/1000).strftime('%H:%M:%S')
def blob(h):
    f=V+'blobs/'[len(V):]+h[:2]+'/'+h if False else V+h[:2]+'/'+h
    try:
        d=open(f,'rb').read()
        return d if hashlib.sha256(d).hexdigest()==h else None
    except Exception:return None
def lines(b):return b.decode('utf8','replace').splitlines()
res=[]
for g in g2:
    p=g['path'];f=R+p;C=g['C'];T=g['T'][5];L=g['cur']
    rows=db.execute("select hlc,ms,seq,org,op,sha,base from ev where path=? order by ms,seq",(p,)).fetchall()
    fp={}
    for r in rows:
        if r[4]=='put':fp.setdefault(r[5],r)
    ch=collections.defaultdict(set)
    for s,r in fp.items():
        if r[6]:ch[r[6]].add(s)
    desc=set();st=[C]
    while st:
        for d in ch.get(st.pop(),()):
            if d not in desc and d!=C:desc.add(d);st.append(d)
    anc=set();x=C
    while x and x in fp and x not in anc:
        anc.add(x);x=fp[x][6]
    mt=os.path.getmtime(f) if os.path.exists(f) else None
    r=dict(path=p,C=C,T=T,L=L,E=g['E'],Tt=g['T'],mt=mt,tblob=blob(T) is not None)
    if L is None:r['cls']='missing-locally'
    elif L==T or L in desc:r['cls']='already-newest' if L==T else 'already-descendant'
    elif L in fp:
        r['cls']='known-version';r['L_in_anc']=L in anc;r['L_first']=(fp[L][3],t(fp[L][1]))
    else:
        Cb=blob(C);Tb=blob(T);Lb=open(f,'rb').read()
        r['cls']='unknown-content';r['bytes']=len(Lb)
        if Cb is None or Tb is None or b'\0' in Lb[:4096]:r['detail']='no-blobs-or-binary' if (Cb is None or Tb is None) else 'binary'
        else:
            cl,tl,ll=lines(Cb),lines(Tb),lines(Lb)
            sm=difflib.SequenceMatcher(None,cl,tl,autojunk=False)
            addT=collections.Counter();remC=collections.Counter()
            for tag,i1,i2,j1,j2 in sm.get_opcodes():
                if tag!='equal':
                    remC.update(cl[i1:i2]);addT.update(tl[j1:j2])
            addT.subtract(collections.Counter(cl));remC.subtract(collections.Counter(tl))
            addT=+addT;remC=+remC
            Lc=collections.Counter(ll)
            pa=sum(min(n,Lc[k]) for k,n in addT.items());pr=sum(min(n,Lc[k]) for k,n in remC.items())
            na=sum(addT.values());nr=sum(remC.values())
            known=collections.Counter(cl)+collections.Counter(tl)
            foreign=sum(max(0,n-known[k]) for k,n in Lc.items())
            r['detail']=dict(addT=na,remC=nr,hasT=pa,hasC=pr,foreign=foreign,Llines=len(ll))
            fa=pa/na if na else None;fr=pr/nr if nr else None
            if na==0 and nr==0:r['cls2']='same-lines'
            elif (fa is None or fa>=0.95) and (fr is None or fr<=0.05):r['cls2']='edit-since-on-newest'
            elif (fa is None or fa<=0.05) and (fr is None or fr>=0.95):r['cls2']='edit-on-stale-base' if foreign else 'stale-variant'
            else:r['cls2']='partial-revert' if foreign==0 else 'partial-revert-plus-edits'
    res.append(r)
    print(p[-70:],r['cls'],r.get('cls2',''),r.get('detail','') if r['cls']=='unknown-content' else '',r['tblob'],flush=True)
pickle.dump(res,open(sys.argv[2],'wb'))
print(collections.Counter((r['cls'],r.get('cls2')) for r in res))
