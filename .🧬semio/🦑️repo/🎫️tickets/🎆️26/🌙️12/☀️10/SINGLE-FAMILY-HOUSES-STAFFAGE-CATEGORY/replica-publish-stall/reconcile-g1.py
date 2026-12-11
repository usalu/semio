import sys,os,pickle,sqlite3,importlib.util,hashlib,datetime,json
here=os.path.dirname(os.path.abspath(__file__))
sp=importlib.util.spec_from_file_location('src',here+'/reconcile-sources.py');src=importlib.util.module_from_spec(sp);sp.loader.exec_module(src)
db=sqlite3.connect('file:/private/tmp/claude-501/s/608184944292/scratchpad/stale-sentinel/idx.sqlite?mode=ro',uri=True)
g1,g2=pickle.load(open(sys.argv[1],'rb'))
apply='--apply' in sys.argv
def t(m):return datetime.datetime.fromtimestamp(m/1000).strftime('%H:%M:%S')
res=[]
for g in g1:
    p=g['path'];f=src.R+p
    cur=src.sha(open(f,'rb').read()) if os.path.exists(f) else None
    rows=db.execute("select hlc,ms,seq,org,op,sha,base from ev where path=? order by ms,seq",(p,)).fetchall()
    fp={}
    for r in rows:
        if r[4]=='put':fp.setdefault(r[5],r)
    C=g['C'];T=g['T'][5]
    ch={}
    for s,r in fp.items():
        if r[6]:ch.setdefault(r[6],set()).add(s)
    desc=set();st=[C]
    while st:
        for d in ch.get(st.pop(),()):
            if d not in desc and d!=C:desc.add(d);st.append(d)
    cands=src.candidates(p)
    blob_exists=lambda h:os.path.exists(src.V+'blobs/'+h[:2]+'/'+h)
    info=dict(path=p,cur=cur,C=C,T=T,E=g['E'],Tt=g['T'],desc=desc,fp=fp,cands={h:[x[0] for x in v] for h,v in cands.items()},still=(cur==C))
    hit=[h for h in cands if h==T]
    other=[h for h in cands if h in desc and h!=T]
    info['hitT']=bool(hit);info['hitDesc']=other
    info['descBlobs']=[h for h in desc if blob_exists(h)]
    res.append(info)
    print(p[-90:],'| stale',C[:8],'T',T[:8],t(g['T'][1]),g['T'][3],'| desc',len(desc),'| hitT',bool(hit),'hitDesc',[h[:8] for h in other],'| descBlobs',[h[:8] for h in info['descBlobs']],'| still',cur==C,flush=True)
pickle.dump(res,open(sys.argv[2],'wb'))
