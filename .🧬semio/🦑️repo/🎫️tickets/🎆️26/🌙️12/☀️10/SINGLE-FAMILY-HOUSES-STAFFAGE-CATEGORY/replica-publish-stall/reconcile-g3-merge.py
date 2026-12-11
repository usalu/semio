import sys,os,pickle,subprocess,tempfile,importlib.util,hashlib,datetime
here=os.path.dirname(os.path.abspath(__file__))
sp=importlib.util.spec_from_file_location('src',here+'/reconcile-sources.py');src=importlib.util.module_from_spec(sp);sp.loader.exec_module(src)
out=pickle.load(open(sys.argv[1],'rb'));apply='--apply' in sys.argv
cache={}
def blob(p,h):
    if not h:return None
    f=src.V+'blobs/'+h[:2]+'/'+h
    if os.path.exists(f):return open(f,'rb').read()
    if (p,h) not in cache:
        cache[(p,h)]=None
        for k,v in src.candidates(p).items():
            if k==h:cache[(p,h)]=open(v[0][1],'rb').read() if v[0][1].startswith('/') else None
    return cache[(p,h)]
def t(m):return datetime.datetime.fromtimestamp(m/1000).strftime('%H:%M:%S')
def merge(L,B,P):
    d=tempfile.mkdtemp(dir='/private/tmp/claude-501/s/608184944292/scratchpad')
    for n,x in (('l',L),('b',B),('p',P)):open(d+'/'+n,'wb').write(x)
    r=subprocess.run(['git','merge-file','-p',d+'/l',d+'/b',d+'/p'],capture_output=True)
    for n in 'lbp':os.remove(d+'/'+n)
    os.rmdir(d)
    return r.returncode,r.stdout
rows=[]
for o in out:
    p=o['path'];f=src.R+p
    L=open(f,'rb').read() if os.path.exists(f) else None
    Ls=hashlib.sha256(L).hexdigest() if L is not None else None
    M=o['m03'];B=o['base'];P=o['peer'][5]
    final=o['allr'][-1]
    r=dict(path=p,M=M,B=B,P=P,L=Ls,peer_t=t(o['peer'][1]),peer_org=o['peer'][3],final=(final[3],t(final[1]),final[5],final[4]),m03_seen=o['m03_seen_before'],m03_in_anc=o['m03_in_peer_anc'],base_in_anc=o['base_in_peer_anc'],after=[(a[3],t(a[1]),a[5],a[6]) for a in o['after']])
    Pb=blob(p,P);Bb=blob(p,B);Mb=blob(p,M)
    r['have']=dict(P=Pb is not None,B=Bb is not None,M=Mb is not None)
    if L is not None and Pb is not None and Bb is not None:
        rc,res=merge(L,Bb,Pb)
        r['merge']=('same' if rc==0 and res==L else 'clean-differs' if rc==0 else 'conflict%d'%rc)
        r['merged']=res if rc==0 else None
    elif L is not None and Pb is not None:
        r['merge']='nobase'
    rows.append(r)
    print(p[-60:],r['peer_org'],r['peer_t'],'L=P' if Ls==P else 'L=M' if Ls==M else 'L=other','M_seen',r['m03_seen'],'have',''.join(k for k,v in r['have'].items() if v),r.get('merge'),'final',r['final'][0][-3:],r['final'][1],r['final'][2][:8] if r['final'][2] else None,flush=True)
pickle.dump(rows,open(sys.argv[2],'wb'))
