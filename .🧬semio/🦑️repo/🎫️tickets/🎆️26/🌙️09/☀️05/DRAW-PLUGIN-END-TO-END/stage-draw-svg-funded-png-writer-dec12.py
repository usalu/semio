"""📐️ Stage the SVG worker accounting fixes on the exact coordinator writer."""
from pathlib import Path
import hashlib
import json
import re
import sys
import zipfile

ticket=Path(__file__).resolve().parent
generated=ticket/'🗑️generated'
writer=Path(sys.argv[1])
base='e9ab6e4c926342d72b4922669307a8f0cce543f85590dba6e0fd994fbc097753'
digest=lambda body:hashlib.sha256(body).hexdigest()
original=writer.read_bytes()
assert digest(original)==base
with zipfile.ZipFile(generated/'png-uri-caller-coordinator-dec12.zip') as archive:
    evidence=json.loads(archive.read('manifest.json'))
    entry=evidence['entries'][str(writer)]
    for row in sorted(evidence['matches'],key=lambda item:item['hlc']):
        if row['path']==str(writer):
            entry=row
    assert entry['sha256']==base
source=original.decode()
patch=(ticket/'svg-phase21-accounting-fix.DRAFT.patch').read_text()
for hunk in re.split(r'^@@.*\n',patch,flags=re.M)[1:]:
    before=''.join(line[1:] for line in hunk.splitlines(keepends=True) if line.startswith((' ','-')))
    after=''.join(line[1:] for line in hunk.splitlines(keepends=True) if line.startswith((' ','+')))
    assert before and source.count(before)==1
    source=source.replace(before,after,1)
before='''           if !effect.performed(1).map_err(|_|"SVG PNG work refused")? { return Ok(false); }
           let turn=worker.take_output(grant);'''
after='''           if effect.remaining_work_units().map_err(|_|"SVG PNG work refused")? < 1 { return Ok(false); }
           if !effect.performed(1).map_err(|_|"SVG PNG work refused")? { return Err("SVG PNG work refused"); }
           let turn=worker.take_output(grant);'''
assert source.count(before)==1
source=source.replace(before,after,1)
check='if progress==RetainedCloneProgress::default()&&effect.performed_work()==before{return Ok(false)}'
assert source.count(check)==1
source=source.replace(check,'''if progress == RetainedCloneProgress::default()
               && effect.performed_work() == before && effect.actual().is_none() {
               return Ok(false);
           }''',1)
input_archive=generated/'draw-png-resumable-handoff-dec12.zip'
target=generated/'draw-svg-funded-png-writer-dec12.zip'
with zipfile.ZipFile(input_archive) as upstream:
    manifest=json.loads(upstream.read('stage.json'))
    contents={name:upstream.read('tree/'+name) for name in manifest['bases']}
contents[str(writer)]=source.encode()
manifest['bases'][str(writer)]=base
manifest.update(id='draw-svg-funded-png-writer-dec12',title='Account SVG PNG Turns and Fund Output Transfer')
with zipfile.ZipFile(target,'x',zipfile.ZIP_DEFLATED) as stage:
    for name,payload in contents.items():
        stage.writestr('tree/'+name,payload)
    stage.writestr('stage.json',json.dumps(manifest,ensure_ascii=False))
with zipfile.ZipFile(target) as stage:
    assert stage.testzip() is None
view=generated/'draw-svg-facade'/'funded-writer.rs'
with view.open('x') as out:
    out.write(source)
print('SVG stage SHA-256',digest(target.read_bytes()),'writer SHA-256',digest(source.encode()))
