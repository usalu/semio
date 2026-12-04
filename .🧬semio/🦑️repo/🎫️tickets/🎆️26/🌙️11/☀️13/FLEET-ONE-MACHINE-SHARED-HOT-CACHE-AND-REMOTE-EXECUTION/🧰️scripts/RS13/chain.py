import json,sys,hashlib,os,subprocess
R='/Users/ueli/Documents/semio/'
S=sys.argv[1]; apply=len(sys.argv)>2 and sys.argv[2]=='apply'
H='/Users/ueli/semio-wave-sp/1201/R6/H440'
Hj=json.load(open(H+'/stage.json'))
bak=json.load(open('H440f.stage.json.bak'))
j=json.load(open(S+'/stage.json'))
def aw(q,d):
    os.makedirs(os.path.dirname(q),exist_ok=True);x=q+'.rs13tmp';open(x,'wb').write(d);os.replace(x,q)
for p,b in list(j['bases'].items()):
    if p not in bak['bases']: continue
    newsrc=(H+'/tree/'+p) if p in Hj['bases'] else R+p
    if not os.path.exists(newsrc): print('GONE',p);continue
    new=open(newsrc,'rb').read();nh=hashlib.sha256(new).hexdigest()
    if b==nh: print('same',p[-60:]);continue
    tp=S+'/tree/'+p
    if not os.path.exists(tp): print('NOTREE',p[-60:]);continue
    bp=S+'/base/'+b
    r=subprocess.run(['git','merge-file','-p',tp,bp,newsrc],capture_output=True)
    print('merge',r.returncode,p[-70:],'->',nh[:8])
    if r.returncode==0 and apply:
        aw(S+'/base/'+nh,new);aw(tp,r.stdout);j['bases'][p]=nh
if apply: aw(S+'/stage.json',json.dumps(j,ensure_ascii=False,indent=1).encode())
