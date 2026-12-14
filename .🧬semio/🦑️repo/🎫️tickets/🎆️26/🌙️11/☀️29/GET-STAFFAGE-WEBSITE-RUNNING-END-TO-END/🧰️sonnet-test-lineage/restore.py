"""♻️ Back up and restore the staffage files whose local copy is an older ancestor of the journal head (byte-exact)."""
import os,sys,json,shutil,hashlib,subprocess
T=os.path.dirname(os.path.abspath(__file__))+'/../'
R='/Users/ueli/Documents/semio/';S='🎓️teaching/🏛️architecture/🧍️staffage/'
B=T+'🗑️generated/sonnet-test-lineage/backup/'
paths=[S+x for x in json.load(open(os.path.dirname(os.path.abspath(__file__))+'/restore-list.json'))]
o={x['path']:x for x in json.load(open(T+'🗑️generated/sonnet-test-lineage/classify.json'))}
manifest=[]
for p in paths:
    x=o[p];cur=hashlib.sha256(open(R+p,'rb').read()).hexdigest()
    if cur!=x['local']: print('CHANGED UNDER US',p);continue
    b='/Volumes/semio-store/v1/blobs/%s/%s'%(x['head'][:2],x['head']);d=open(b,'rb').read()
    if hashlib.sha256(d).hexdigest()!=x['head']: print('BAD BLOB',p);continue
    bk=B+x['local'][:12]+'-'+os.path.basename(p)
    shutil.copy2(R+p,bk)
    mode=os.stat(R+p).st_mode
    open(R+p,'wb').write(d);os.chmod(R+p,mode)
    manifest.append(dict(path=p,was=x['local'],now=x['head'],backup=os.path.basename(bk)))
json.dump(manifest,open(B+'manifest.json','w'),ensure_ascii=False,indent=1)
print(len(manifest),'restored')
