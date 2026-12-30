"""✂️ Splits what `service-home-stage.py` builds: `service-home-stage` lands and leaves the mesh gate program alone, `service-home-mesh-stage` holds the mesh part for the join with gate version 41. usage: python3 -I service-home-split.py"""
import json,os,shutil,subprocess,sys
H=os.path.expanduser('~/.local/share/semio/');A=H+'service-home-stage/';B=H+'service-home-mesh-stage/';M='🔁️replica/🧷️sidecars/🕸️mesh/'
for s in (A,B):shutil.rmtree(s,ignore_errors=True)
subprocess.run([sys.executable,'-I',os.path.dirname(os.path.abspath(__file__))+'/service-home-stage.py'],check=True);shutil.copytree(A,B)
d=json.load(open(A+'stage.json'));mesh={p for p in d['bases'] if p.endswith((M+'🟨️.mjs',M+'🟨️.d.mts')) or '/🗂️directory/' in p};assert len(mesh)==3,mesh
for s,keep,name,title,after in ((A,set(d['bases'])-mesh,'service-home-stage',"Services are registered only for the account's own home: replica definitions and worker status",[]),(B,mesh,'service-home-mesh-stage',"The mesh registers its service only for the account's own home and directory; joins gate version 41, never lands with 39",['service-home-stage'])):
    e={**d,'id':name,'title':title,'after':after,'bases':{p:b for p,b in d['bases'].items() if p in keep}}
    for p in d['bases']:
        if p not in keep:os.unlink(s+'tree/'+p)
    for r,_,_ in sorted(os.walk(s+'tree'),reverse=True):
        if not os.listdir(r):os.rmdir(r)
    json.dump(e,open(s+'stage.json','w'),ensure_ascii=False,indent=2);print(name,len(keep),[p.split('shared-worktree/')[-1] for p in sorted(keep)])
