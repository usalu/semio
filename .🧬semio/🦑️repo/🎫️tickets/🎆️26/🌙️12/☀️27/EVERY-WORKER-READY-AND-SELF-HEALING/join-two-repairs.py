"""🧺️ `two-test-repairs-CHECK-stage`: static-dispatch-tests-restore-stage and reclaim-test-types-stage in one check-only stage, so that both need one overlay. They share no file; each lands by itself."""
import hashlib,json,os,shutil
S=os.path.expanduser('~/.local/share/semio/');n=S+'two-test-repairs-CHECK-stage/';assert not os.path.exists(n);B={}
for s in('static-dispatch-tests-restore-stage','reclaim-test-types-stage'):
    for p,b in json.load(open(S+s+'/stage.json'))['bases'].items():
        assert p not in B and hashlib.sha256(open('/Users/ueli/Documents/semio/'+p,'rb').read()).hexdigest()==b,p
        B[p]=b;os.makedirs(os.path.dirname(n+'tree/'+p),exist_ok=True);shutil.copyfile(S+s+'/tree/'+p,n+'tree/'+p)
json.dump({'version':1,'id':'two-test-repairs-CHECK-stage','lane':'agent','title':'check only: two test repairs together','bases':B,'deletes':[]},open(n+'stage.json','w'),ensure_ascii=False,indent=1);print(len(B),'files')
