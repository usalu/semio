import json,sys,hashlib,os
R='/Users/ueli/Documents/semio/'
S,newid=sys.argv[1],sys.argv[2]
merged=json.load(open('merged.json'))
def aw(p,data):
    t=p+'.rs13tmp'; open(t,'wb').write(data); os.replace(t,p)
j=json.load(open(S+'/stage.json'))
for p,wp in merged.items():
    data=open(wp,'rb').read()
    live=open(R+p,'rb').read(); lh=hashlib.sha256(live).hexdigest()
    os.makedirs(S+'/base',exist_ok=True)
    aw(S+'/base/'+lh,live)
    aw(S+'/tree/'+p,data)
    j['bases'][p]=lh
j['id']=newid
aw(S+'/stage.json',(json.dumps(j,ensure_ascii=False,indent=1)).encode())
print('applied',len(merged))
