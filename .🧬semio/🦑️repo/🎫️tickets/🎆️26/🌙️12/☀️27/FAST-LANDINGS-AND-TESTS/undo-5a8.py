"""↩️ Builds check-before-5a8-stage, for checks only, never to land: the live tree as it is, with the 5a8 files as they were before. Usage: python3 -I undo-5a8.py"""
import hashlib,json,os
S=os.path.expanduser('~/.local/share/semio/');R='/Users/ueli/Documents/semio/';B=S+'5a8-direct-stage-rollback-2026-12-27/';O=S+'check-before-5a8-stage/';assert not os.path.exists(O)
rd=lambda p:open(p,'rb').read() if os.path.isfile(p) else None;sha=lambda b:hashlib.sha256(b).hexdigest();d=json.load(open(S+'5a8-direct-stage/stage.json'));root=next(x for x in (B+'before/',B+'tree/',B) if os.path.isdir(x+'🧰️framework'))
bases={};dele=[];kept=[]
for p,h in d['bases'].items():
    live=rd(R+p);old=rd(root+p);new=rd(S+'5a8-direct-stage/tree/'+p)
    if live!=new: kept.append(p);continue
    assert (old is None)==(h is None),p
    if old==live: continue
    bases[p]=sha(live);os.makedirs(O+'base',exist_ok=True);open(O+'base/'+sha(live),'wb').write(live)
    if old is None: dele.append(p);continue
    os.makedirs(os.path.dirname(O+'tree/'+p),exist_ok=True);open(O+'tree/'+p,'wb').write(old)
json.dump({"version":1,"id":"check-before-5a8-stage","lane":"agent","title":"Check only, never land: live with the files of 5a8 as before","after":[],"bases":bases,"deletes":sorted(dele)},open(O+'stage.json','w'),ensure_ascii=False,indent=2);print('files',len(bases),'new in 5a8, removed here',len(dele),'moved on live since',kept)
