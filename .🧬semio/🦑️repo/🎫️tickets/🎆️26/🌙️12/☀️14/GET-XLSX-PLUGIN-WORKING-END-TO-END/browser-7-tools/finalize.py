import json,os,hashlib
Z='/private/tmp/claude-501/s/738254330466/scratchpad';R='/Users/ueli/Documents/semio';S=Z+'/browser-7'
chosen=json.load(open('chosen.json'));KEYS=[p for p in ['🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⌨️gesture-keys/🟦️.ts'] if not os.path.exists(f'{R}/{p}')]
m=json.load(open(S+'/stage.json'));m['id']='browser-7';m['title']='PRIVATE BUILD STAGE - NEVER LAND'
out=['THIS STAGE MUST NEVER BE LANDED. It holds older or unpublished files of other machines; landing it would revert their work everywhere.','Its bases are poisoned on purpose so that `repo land` refuses it. Build and type check only.','',
'Not published by its author (from T/🗑️generated/missing-modules/found/gesture-keys.ts):']+['  '+k for k in KEYS]+['','Older versions of live files (version | how | path):']
for p,v in sorted(chosen.items()): out.append(f"  {v['label']} | {v['how']} | {p}")
for p in list(chosen)+KEYS:
    assert os.path.exists(f'{S}/tree/{p}'),p
    m['bases'][p]='0'*64
    if os.path.exists(f'{S}/base/{p}'): os.remove(f'{S}/base/{p}')
json.dump(m,open(S+'/stage.json','w'),ensure_ascii=False,indent=1)
open(S+'/private-only.txt','w').write('\n'.join(out)+'\n')
