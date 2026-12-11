import sqlite3,os,sys,json,hashlib,stat,collections,datetime
ST='/private/tmp/claude-501/s/608184944292/scratchpad/stale-sentinel/'
R='/Users/ueli/Documents/semio/';B='/Volumes/semio-store/v1/blobs/'
K=sys.argv[3]
apply='--apply' in sys.argv
db=sqlite3.connect(ST+'idx.sqlite',timeout=300)
STALE={'g1-m08','g1-m10','g1-m11','g1-m12','g1-m14','g1-m16','g1-m18'}
BAD=[(datetime.datetime(2026,12,10,17,55).timestamp()*1000,datetime.datetime(2026,12,10,17,58).timestamp()*1000),(datetime.datetime(2026,12,10,22,30).timestamp()*1000,datetime.datetime(2026,12,10,22,41).timestamp()*1000)]
def sha(f):
    try:return hashlib.sha256(open(f,'rb').read()).hexdigest()
    except Exception:return None
def blob(s):
    try:d=open(B+s[:2]+'/'+s,'rb').read()
    except Exception:return None
    return d if hashlib.sha256(d).hexdigest()==s else None
def first(p,s):return db.execute("select min(ms),org from ev where path=? and sha=? and op='put'",(p,s)).fetchone()
def write(p,d,L):
    f=R+p;tmp=f+'.restore-tmp'
    os.makedirs(os.path.dirname(f),exist_ok=True)
    mode=stat.S_IMODE(os.stat(f).st_mode) if os.path.exists(f) else 0o644
    open(tmp,'wb').write(d);os.chmod(tmp,mode)
    if sha(f)!=L:os.remove(tmp);return False
    os.replace(tmp,f);return True
d=json.load(open(sys.argv[1]));out=collections.Counter();log=[]
for cls,p,L,S,*_ in d['rows']:
    if cls=='B-apply':
        fs=first(p,S);fl=first(p,L)
        if fs[1] in STALE and fs[1]!=fl[1]:st='hold-stale-author'
        elif any(a<=fs[0]<=b for a,b in BAD):st='hold-bad-window'
        else:
            data=blob(S)
            if data is None:st='hold-blob'
            elif sha(R+p)!=L:st='skip-changed-since-scan'
            elif apply:st='applied' if write(p,data,L) else 'skip-changed-during'
            else:st='would-apply'
    elif cls=='E-local-missing':
        h=db.execute("select ms,org,op from ev where path=? order by ms,seq",(p,)).fetchall()
        dm=[e for e in h if e[1]=='g1-m03' and e[2]=='delete']
        if dm and any(e[1]=='g1-server' and e[2]=='put' and e[0]<=dm[-1][0] for e in h)+0>=0 and dm and not any(e[1]!='g1-server' and e[2]=='put' and e[0]>dm[-1][0] for e in h) and all(e[1]=='g1-server' for e in h if e[0]>dm[-1][0]) and True:
            st='keep-deleted(m03-delete-newer-than-base)'
            data=blob(S)
            if data is not None and apply:
                q=K+'/replica-publish-stall/coordinator-conflicts/deleted/'+p.replace('/','__')[-200:]
                os.makedirs(os.path.dirname(q),exist_ok=True);open(q,'wb').write(data)
        else:
            data=blob(S)
            if data is None:st='hold-blob'
            elif sha(R+p) is not None:st='skip-exists'
            elif apply:
                f=R+p;os.makedirs(os.path.dirname(f),exist_ok=True)
                if os.path.exists(f):st='skip-exists'
                else:open(f,'wb').write(data);st='created'
            else:st='would-create'
    else:continue
    out[(cls,st)]+=1;log.append((cls,st,p,L,S))
json.dump(log,open(sys.argv[2],'w'),ensure_ascii=False);print(out)
