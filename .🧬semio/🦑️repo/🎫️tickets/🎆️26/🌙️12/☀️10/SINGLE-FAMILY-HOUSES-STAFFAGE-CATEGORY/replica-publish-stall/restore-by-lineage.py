import pickle,hashlib,os,sys,stat,json,datetime,collections
S='/private/tmp/claude-501/s/608184944292/scratchpad/'
R='/Users/ueli/Documents/semio/';B='/Volumes/semio-store/v1/blobs/'
apply='--apply' in sys.argv
lo=datetime.datetime(2026,12,10,20,40).timestamp()
rows=[]
for kind,p,cur,tgt,stale_ev,tgt_ev,mt in pickle.load(open(S+'leaf.pkl','rb')):
    if kind!='restore' or mt<lo or p.startswith('.git/') or '/.cache/' in p or p.startswith('.cache/'): continue
    f=R+p
    try: now=hashlib.sha256(open(f,'rb').read()).hexdigest()
    except Exception: continue
    if now!=cur: st='skip-changed-since'
    else:
        try: data=open(B+tgt[:2]+'/'+tgt,'rb').read()
        except Exception: data=None
        if data is None or hashlib.sha256(data).hexdigest()!=tgt: st='skip-blob'
        elif os.path.getsize(f)==len(data) and now==tgt: st='same'
        else:
            st='restore'
            if apply:
                tmp=f+'.restore-tmp';mode=stat.S_IMODE(os.stat(f).st_mode)
                open(tmp,'wb').write(data);os.chmod(tmp,mode);os.replace(tmp,f);st='restored'
    rows.append((p,st,stale_ev[1] if stale_ev else '?',stale_ev[0] if stale_ev else '',tgt_ev[1],tgt_ev[0],cur[:12],tgt[:12],tgt_ev[4]))
json.dump(rows,open(S+'restore2-result.json','w'),ensure_ascii=False)
print(collections.Counter(r[1] for r in rows)); print(collections.Counter(r[2] for r in rows if r[1].startswith('restore')))
