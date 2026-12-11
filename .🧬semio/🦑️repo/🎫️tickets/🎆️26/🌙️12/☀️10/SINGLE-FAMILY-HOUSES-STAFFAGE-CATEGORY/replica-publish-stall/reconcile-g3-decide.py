import sys,os,pickle,json,hashlib,datetime,stat,importlib.util
here=os.path.dirname(os.path.abspath(__file__))
sp=importlib.util.spec_from_file_location('src',here+'/reconcile-sources.py');src=importlib.util.module_from_spec(sp);sp.loader.exec_module(src)
d=pickle.load(open(sys.argv[1],'rb'));m=pickle.load(open(sys.argv[2],'rb'));apply='--apply' in sys.argv
def t(x):return datetime.datetime.fromtimestamp(x/1000).strftime('%H:%M:%S')
def blob(h):
    f=src.V+'blobs/'+h[:2]+'/'+h
    return open(f,'rb').read() if os.path.exists(f) else None
out=[]
for o,r in zip(d,m):
    p=r['path'];allr=o['allr'];M,P,B,L=r['M'],r['P'],r['B'],r['L']
    first={}
    for x in allr:
        if x[4]=='put':first.setdefault(x[5],x)
    fM=first.get(M);fP=first.get(P)
    mput=[x for x in allr if x[3]=='g1-m03' and x[5]==M and x[0]==o['hlc']][0]
    Mold = fM is not None and fM[0]!=mput[0] and (fM[1],fM[2])<(fP[1],fP[2])
    if L==P:v,a='ok: local == newest peer version','none'
    elif r.get('merge')=='same' and L!=M:v,a='ok: later local edit already contains the peer changes','none'
    elif L==M and (r['m03_in_anc'] or Mold):
        v,a='stale put: local is an older known version of the peer version','restore-P'
    elif L==M and r.get('merge')=='same':v,a='ok: local (m03 put) already contains the peer changes','none'
    elif L==M and r.get('merge')=='clean-differs':v,a='fork: m03 edit on older base, peer change missing, clean 3-way merge','merge'
    elif L==M:v,a='fork: m03 edit on older base, peer change missing, merge conflicts','manual'
    elif r.get('merge')=='clean-differs':v,a='later local edit lacks peer change, clean merge possible (edit made on stale base)','manual-clean'
    else:v,a='later local edit lacks peer change, merge conflicts','manual'
    res=dict(path=p,verdict=v,action=a,M=M,P=P,B=B,L=L,Mold=Mold,fM=(fM[3],t(fM[1])) if fM else None,fP=(fP[3],t(fP[1])) if fP else None,mput=t(mput[1]),later=r['after'])
    if a in('restore-P','merge'):
        f=src.R+p
        cur=hashlib.sha256(open(f,'rb').read()).hexdigest() if os.path.exists(f) else None
        data=blob(P) if a=='restore-P' else r['merged']
        if cur!=L:res['status']='skipped: changed since analysis'
        elif data is None:res['status']='skipped: no blob'
        elif a=='merge' and p.endswith('.json'):
            try:json.loads(data);ok=True
            except Exception:ok=False
            res['status']='dry' if ok else 'skipped: merged json invalid'
        else:res['status']='dry'
        if apply and res['status']=='dry' and a=='restore-P':
            tmp=f+'.restore-tmp';mode=stat.S_IMODE(os.stat(f).st_mode)
            open(tmp,'wb').write(data);os.chmod(tmp,mode)
            if hashlib.sha256(open(f,'rb').read()).hexdigest()!=L:os.remove(tmp);res['status']='skipped: edited during restore'
            else:os.replace(tmp,f);res['status']='applied';res['new']=hashlib.sha256(data).hexdigest()
    out.append(res)
    print(p[-62:],a,res.get('status',''),'|',v)
pickle.dump(out,open(sys.argv[3],'wb'))
