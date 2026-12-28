"""🧷️ Joins pool-proof-stage into both versions of round-record as new stages round-record-2-stage and round-record-2-5a8-stage. Usage: python3 -I round-record-2.py"""
import json,os,shutil,subprocess
S=os.path.expanduser('~/.local/share/semio/');q=json.load(open(S+'pool-proof-stage/stage.json'))
for a,b in (('round-record-stage','round-record-2-stage'),('round-record-5a8-stage','round-record-2-5a8-stage')):
    assert not os.path.exists(S+b);subprocess.run(['cp','-Rc',S+a,S+b],check=True);d=json.load(open(S+b+'/stage.json'));assert not set(d['bases'])&set(q['bases'])
    for p,h in q['bases'].items():
        os.makedirs(os.path.dirname(S+b+'/tree/'+p),exist_ok=True);shutil.copyfile(S+'pool-proof-stage/tree/'+p,S+b+'/tree/'+p)
        if h: shutil.copyfile(S+'pool-proof-stage/base/'+h,S+b+'/base/'+h)
    d['id']=b;d['bases']=dict(sorted({**d['bases'],**q['bases']}.items()));json.dump(d,open(S+b+'/stage.json','w'),ensure_ascii=False,indent=2);print(b,len(d['bases']),d['after'])
