"""🔗️ Joins stages in landing order into one CHECK-ONLY stage against live, so that a stage whose base is not live yet can be tested. Usage: joint-chain.py <new name, ends with -CHECK-ONLY-stage> <stage>... [--take <file suffix>=<stage>]"""
import hashlib,json,os,shutil,sys
S=os.path.expanduser('~/.local/share/semio/');L=os.path.expanduser('~/Documents/semio/');A=sys.argv[1:];take={}
while '--take' in A:i=A.index('--take');k,v=A[i+1].split('=');take[k]=v;del A[i:i+2]
out,*names=A;assert out.endswith('-CHECK-ONLY-stage') and not os.path.exists(S+out)
h=lambda p:hashlib.sha256(open(p,'rb').read()).hexdigest() if os.path.exists(p) else None
own={}
for n in names:
    for p in json.load(open(S+n+'/stage.json'))['bases']:own[p]=n
for k,v in take.items():
    hit=[p for p in own if p.endswith(k)];assert len(hit)==1,(k,hit);own[hit[0]]=v
for p,n in own.items():os.makedirs(os.path.dirname(S+out+'/tree/'+p),exist_ok=True);shutil.copyfile(S+n+'/tree/'+p,S+out+'/tree/'+p)
json.dump({'version':1,'id':out,'lane':'agent','title':'CHECK ONLY, never landed: '+' + '.join(names),'bases':{p:h(L+p) for p in own},'deletes':[],'after':[]},open(S+out+'/stage.json','w'),ensure_ascii=False,indent=1);print(out,len(own),'files')
