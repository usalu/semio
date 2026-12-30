"""↩️ Builds `static-dispatch-tests-restore-stage`: the two static-dispatch test files as they were before g1-m21 published old texts at 22:30 on 28 December; live's present texts are the bases. Touches no live file."""
import hashlib,json,os,shutil
S=os.path.expanduser('~/.local/share/semio/');R='/Users/ueli/Documents/semio/';o=S+'flow-grant-restore-stage/';n=S+'static-dispatch-tests-restore-stage/';h=lambda f:hashlib.sha256(open(f,'rb').read()).hexdigest()
P=[p for p in json.load(open(o+'stage.json'))['bases'] if '🎯️static-dispatch/🧪️tests/' in p];assert len(P)==2 and not os.path.exists(n);B={}
for p in P:
    a=h(o+'tree/'+p);assert a[:8] in('a84e3cad','7316efc7'),a
    os.makedirs(os.path.dirname(n+'tree/'+p),exist_ok=True);shutil.copyfile(o+'tree/'+p,n+'tree/'+p);B[p]=h(R+p);print(a[:12],'over live',B[p][:12],p[-60:])
json.dump({'version':1,'id':'static-dispatch-tests-restore-stage','lane':'agent','title':'static-dispatch tests as before the old publication of g1-m21','bases':B,'deletes':[]},open(n+'stage.json','w'),ensure_ascii=False,indent=1)
