"""🔬️ Compile the exact staged list and drive the shared reader with original one-unit effects."""
from pathlib import Path
import json
import os
import re
import subprocess
import zipfile

ticket=Path(__file__).resolve().parent
g=ticket/'🗑️generated'
out=g/'shared-reader-native'
out.mkdir(exist_ok=True)
root=Path.cwd()
listdir=root/'🧰️framework/🔨️modules/🌱️value/📋️list'
prefix='tree/'+listdir.relative_to(root).as_posix()+'/'
with zipfile.ZipFile(g/'draw-png-raster-reader-dec12.zip') as archive:
    parent=archive.read(prefix+'🦀️.rs').decode()
    staged={}
    for entry in archive.namelist():
        if entry.startswith(prefix) and entry.endswith('/🦀️.rs') and '🧪️tests' not in entry:
            key=entry[len(prefix):]
            target=out/key
            target.parent.mkdir(exist_ok=True)
            target.write_bytes(archive.read(entry))
            staged[key]=target
    parent=re.sub(r'#\[path\s*=\s*"([^"]+)"\]',
        lambda match:'#[path="'+str(staged.get(match[1],listdir/match[1]))+'"]',parent)
(out/'list.rs').write_text(parent)
driver=(ticket/'check-paged-byte-owned-combined-dec12.py').read_text()
start=driver.index("code='''")
remaining=driver[start:driver.index("print('combined list",start)]
exec(compile(remaining,str(ticket/'check-paged-byte-owned-combined-dec12.py'),'exec'))
recipe=json.loads((ticket/'paged-shared-reader-dec12.json').read_text())
recipe['samples']=[((at*recipe['seed']) ^ (at*at)) & 0xffffffff for at in range(recipe['count'])]
fixture=out/'fixture.json'
fixture.write_text(json.dumps(recipe))
source=(ticket/'test-paged-shared-reader-dec12.rs').read_text().replace('READER_FIXTURE',str(fixture))
dep,=base.glob('serde_json/f02f1cc8e28e2438/out/*.rlib')
args += [v for file in (dep.with_suffix('.rmeta'),dep) for v in ('--extern','serde_json='+str(file))]
binary=out/'reader-test'
subprocess.run(common+['--test','-o',str(binary),'-']+args,input=source,text=True,check=True,env=env)
subprocess.run([str(binary),'--nocapture'],check=True)
