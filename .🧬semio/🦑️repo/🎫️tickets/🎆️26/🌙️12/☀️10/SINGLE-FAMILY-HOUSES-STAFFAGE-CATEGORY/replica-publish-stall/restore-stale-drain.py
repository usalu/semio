import pickle,hashlib,os,sys,datetime,json,stat
S='/private/tmp/claude-501/s/608184944292/scratchpad/'
R='/Users/ueli/Documents/semio/'
B='/Volumes/semio-store/v1/blobs/'
H=pickle.load(open(S+'hist.pkl','rb'))
truly,_=pickle.load(open(S+'split.pkl','rb'))
apply='--apply' in sys.argv
rows=[]
for o in truly:
    p,win,prev=o[0],o[1],o[2]
    ev=H[p];base={}
    for e in ev:
        if e[2]=='put': base.setdefault(e[3],set()).add(e[5])
    chain=set();st=[win[3]]
    while st:
        s=st.pop()
        for b in base.get(s,()):
            if b and b not in chain: chain.add(b);st.append(b)
    status='skip-cycle' if prev[3] in chain else None
    f=R+p
    try: cur=hashlib.sha256(open(f,'rb').read()).hexdigest()
    except Exception: cur=None
    if status is None and cur!=win[3]: status='skip-edited-since' if cur!=prev[3] else 'already-restored'
    if status is None:
        data=open(B+prev[3][:2]+'/'+prev[3],'rb').read()
        if hashlib.sha256(data).hexdigest()!=prev[3]: status='skip-blob-corrupt'
    if status is None:
        status='restore'
        if apply:
            tmp=f+'.restore-tmp'
            mode=os.stat(f).st_mode
            open(tmp,'wb').write(data);os.chmod(tmp,stat.S_IMODE(mode));os.replace(tmp,f)
            status='restored'
    rows.append((p,status,win[0],win[1],win[3][:12],win[4],prev[0],prev[1],prev[3][:12],prev[4]))
json.dump(rows,open(S+'restore-result.json','w'),ensure_ascii=False,indent=0)
import collections;print(collections.Counter(r[1] for r in rows))
