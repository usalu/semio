"""🟥️ Lays <stage>-red-CHECK-ONLY-stage: only the test files of a stage, on live's text, for the run that must be red. Refuses to replace a folder it did not write. Usage: python3 -I tests-only.py <stage>"""
import json,os,shutil,sys
H=os.path.expanduser('~/.local/share/semio/');s=sys.argv[1];o=H+(s[:-6] if s.endswith('-stage') else s)+'-red-CHECK-ONLY-stage'
d=json.load(open(H+s+'/stage.json'));keep=[p for p in d['bases'] if '🧪️tests' in p and p not in (d.get('deletes') or [])];assert keep,'no test file in the stage'
if os.path.exists(o):assert json.load(open(o+'/stage.json'))['title'].startswith('CHECK ONLY, never landed: the tests of '),o;shutil.rmtree(o)
os.makedirs(o+'/base')
for n in (os.listdir(H+s+'/base') if os.path.isdir(H+s+'/base') else []):
    if os.path.isfile(H+s+'/base/'+n) and n in [d['bases'][p] for p in keep]:shutil.copy(H+s+'/base/'+n,o+'/base/'+n)
for p in keep:os.makedirs(os.path.dirname(o+'/tree/'+p),exist_ok=True);shutil.copy(H+s+'/tree/'+p,o+'/tree/'+p)
json.dump({'version':1,'id':os.path.basename(o),'lane':'agent','title':'CHECK ONLY, never landed: the tests of '+s+' on live','after':[],'bases':{p:d['bases'][p] for p in keep},'deletes':[]},open(o+'/stage.json','w'),ensure_ascii=False,indent=2);print(o,len(keep))
