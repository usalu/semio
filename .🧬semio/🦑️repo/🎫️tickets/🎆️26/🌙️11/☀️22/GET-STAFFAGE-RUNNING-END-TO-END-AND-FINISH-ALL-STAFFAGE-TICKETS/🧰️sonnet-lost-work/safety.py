import os,hashlib,json,sys,subprocess
R='/Users/ueli/Documents/semio'
SF=os.path.expanduser('~/Library/Caches/semio-staffage-safety/2026-12-13-0150')
S='🎓️teaching/🏛️architecture/🧍️staffage/'; TK='.🧬semio/🦑️repo/🎫️tickets/🎆️26/'
def sha(p):
    h=hashlib.sha256()
    try:
        with open(p,'rb') as f:
            for c in iter(lambda:f.read(1<<20),b''): h.update(c)
    except Exception: return None
    return h.hexdigest()
out=[]
heads={}
r=subprocess.run(['git','ls-tree','-r','HEAD','--',S],cwd=R,capture_output=True,text=True)
def headsha(p):
    r=subprocess.run(['git','cat-file','blob','HEAD:'+p],cwd=R,capture_output=True)
    return hashlib.sha256(r.stdout).hexdigest() if r.returncode==0 else None
for root,dn,fn in os.walk(SF+'/staffage'):
    dn[:]=[d for d in dn if d!='node_modules']
    for n in fn:
        p=os.path.join(root,n); rel=S+os.path.relpath(p,SF+'/staffage')
        out.append((rel,p))
tdirs={'GET-STAFFAGE-WEBSITE-RUNNING-END-TO-END':'🌙️11/☀️29/','STAFFAGE-PLANT-COLLECTION-WAVE':'🌙️11/☀️22/','SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY':'🌙️12/☀️10/','REFIT-STAFFAGE-PEOPLE-OFF-THE-SILHOUETTE-GUARD-LIMIT':'🌙️11/☀️29/','STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES':'🌙️11/☀️30/'}
for t,pre in tdirs.items():
    for root,dn,fn in os.walk(SF+'/tickets/'+t):
        for n in fn:
            p=os.path.join(root,n); rel=TK+pre+t+'/'+os.path.relpath(p,SF+'/tickets/'+t)
            out.append((rel,p))
res=[]
for rel,p in out:
    s=sha(p); l=sha(R+'/'+rel)
    if s==l: continue
    res.append(dict(path=rel,safety=p,ssha=s,live=l,lm=os.path.getmtime(R+'/'+rel) if l else 0,sm=os.path.getmtime(p)))
json.dump(res,open(sys.argv[1],'w'),ensure_ascii=False)
print(len(out),len(res))
