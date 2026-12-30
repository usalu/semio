"""⏸️ Starts healer-collect-pause-stage: copies the healer files from live into the stage with their base checksums. Refuses an existing stage. Never touches live."""
import hashlib,json,os
S=os.path.expanduser('~/.local/share/semio/healer-collect-pause-stage');R='🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🚑️healer/'
assert not os.path.exists(S),'stage exists'
bases={}
for n in ['🟨️.mjs','🟨️.d.mts','🧬️schema/🔣️.json','🦀️.rs','🧪️tests/🧫️fixtures/🔣️.json','🧪️tests/🟦️.ts','🧪️tests/🐍️oracle/🐍️.py','🧪️tests/🦀️.rs']:
    b=open(R+n,'rb').read();bases[R+n]=hashlib.sha256(b).hexdigest()
    for d in ('tree/','base/'):
        f=S+'/'+d+R+n;os.makedirs(os.path.dirname(f),exist_ok=True);open(f,'wb').write(b)
json.dump({'version':1,'id':'healer-collect-pause-stage','lane':'agent','title':'The healer pauses a disk collection that freed nothing: 1, 2, 4, 8 h, until the disk fills or a collection frees space','after':[],'bases':bases,'deletes':[]},open(S+'/stage.json','w'),ensure_ascii=False,indent=1)
