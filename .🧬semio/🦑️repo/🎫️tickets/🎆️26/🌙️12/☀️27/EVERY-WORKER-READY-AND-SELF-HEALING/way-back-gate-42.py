"""↩️ Builds the way back from gate 41: the texts live has now under the number 42, because no program replaces a gate by one with a lower number. Bases are the joined 41 texts, so it only lands after them. Run it before 41 lands."""
import json,os,hashlib,shutil,re
R='/Users/ueli/Documents/semio/';S=os.path.expanduser('~/.local/share/semio/');J=S+'mesh-41-joined-stage/';W=S+'gate-42-WAY-BACK-ONLY-AFTER-41-stage/';N=S+'healer-check-before-replace-stage/'
sha=lambda b:hashlib.sha256(b).hexdigest();rd=lambda p:open(p,'rb').read()
if os.path.isdir(W): shutil.rmtree(W)
bases,gone={},[];n=0
for p,b in json.load(open(J+'stage.json'))['bases'].items():
    joined=rd(J+'tree/'+p);bases[p]=sha(joined)
    if b is None: gone.append(p);continue
    old=rd(N+'tree/'+p) if os.path.exists(N+'tree/'+p) else rd(R+p)
    if p.endswith('🕸️mesh/🟨️.mjs'): old,k=re.subn(rb'export const meshGateVersionV1=39;',b'export const meshGateVersionV1=42;',old);n+=k
    if p.endswith('🕸️mesh/🧬️schema/🔣️.json'): old,k=re.subn(rb'"gateVersion": 39,',b'"gateVersion": 42,',old);n+=k
    if p.endswith('🛰️ensure.json'):
        for x,y in((40,43),(39,42),(38,41)): old=old.replace(b'"installedVersion": %d'%x,b'"installedVersion": @%d'%y)
        old=old.replace(b'"installedVersion": @',b'"installedVersion": ')
    if old==joined: del bases[p];continue
    os.makedirs(os.path.dirname(W+'tree/'+p),exist_ok=True);open(W+'tree/'+p,'wb').write(old)
assert n==2,n
json.dump({"version":1,"id":"gate-42-way-back","lane":"agent","title":"ONLY IF GATE 41 FAILS: the gate texts from before 41 under the number 42","bases":bases,"deletes":gone},open(W+'stage.json','w'),ensure_ascii=False,indent=1);print(len(bases),'files,',len(gone),'deleted')
