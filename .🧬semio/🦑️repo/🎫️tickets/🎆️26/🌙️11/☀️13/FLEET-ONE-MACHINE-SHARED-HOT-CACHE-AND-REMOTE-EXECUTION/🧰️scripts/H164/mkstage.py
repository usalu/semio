import hashlib,json,os,shutil,sys
live='/Users/ueli/Documents/semio/'
d,sid,title=sys.argv[1],sys.argv[2],sys.argv[3]
tree=os.path.join(d,'tree')
bases={};deletes=[]
shutil.rmtree(os.path.join(d,'base'),ignore_errors=True);os.makedirs(os.path.join(d,'base'))
for r,_,fs in os.walk(tree):
    for f in fs:
        rel=os.path.relpath(os.path.join(r,f),tree)
        p=live+rel
        if os.path.exists(p):
            data=open(p,'rb').read()
            if data==open(os.path.join(r,f),'rb').read():
                os.unlink(os.path.join(r,f));print('dropped identical',rel[-50:]);continue
            h=hashlib.sha256(data).hexdigest();bases[rel]=h
            open(os.path.join(d,'base',h),'wb').write(data)
dp=os.path.join(d,'deletes.txt')
if os.path.exists(dp):
    for rel in open(dp,encoding='utf8').read().split('\n'):
        if rel:
            data=open(live+rel,'rb').read();h=hashlib.sha256(data).hexdigest();bases[rel]=h;deletes.append(rel)
            open(os.path.join(d,'base',h),'wb').write(data)
json.dump({'version':1,'id':'stage-'+sid,'lane':'H164','title':title,'bases':dict(sorted(bases.items())),'deletes':deletes},open(os.path.join(d,'stage.json'),'w'),indent=1,ensure_ascii=False)
print(sid,len(bases),'bases')
