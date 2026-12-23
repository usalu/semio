"""🪜️ Stacks one prepared stage on an earlier one for a shared file: the later stage's copy becomes the three-way merge and its recorded base the earlier stage's output."""
import json,os,hashlib,subprocess
D=os.path.expanduser('~/.local/share/semio/cache-hits'); R='/Users/ueli/Documents/semio/'
L='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/'; F=L+'⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/'
sha=lambda p: hashlib.sha256(open(p,'rb').read()).hexdigest()
for earlier,later,path,union in [('landfix','landsignal',L+'🏗️build/🚉️land/🧪️tests/🟦️.ts',True),('spoolpin','unitkey',F+'📤️uploader/🟦️.ts',False),('spoolpin','unitkey',F+'🧬️schema/🔣️.json',False)]:
    mine,prior=f'{D}/stage-{later}/tree/{path}',f'{D}/stage-{earlier}/tree/{path}'
    meta=f'{D}/stage-{later}/stage.json'; j=json.load(open(meta))
    if j['bases'][path]==sha(prior): print('already stacked',later,path[-40:]); continue
    assert j['bases'][path]==sha(R+path),('live moved',path)
    if path.endswith('.json'):
        add='"pinMaximumBytes": 8589934592, '; at='"pinMaximumJobs": 16384, '; t=open(mine).read(); assert t.count(at)==1 and add not in t; open(mine,'w').write(t.replace(at,at+add))
    else:
        run=subprocess.run(['git','merge-file','-p',*(['--union'] if union else []),mine,R+path,prior],capture_output=True); assert run.returncode==0,(path,run.returncode); open(mine,'wb').write(run.stdout)
    j['bases'][path]=sha(prior); json.dump(j,open(meta,'w'),ensure_ascii=False,indent=1); print('stacked',later,'on',earlier,path[-45:])
