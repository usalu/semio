"""🔬️ Prove actual persistent octet source custody against the staged framework files."""
from pathlib import Path
import json
import os
import re
import subprocess
import sys
import zipfile

root=Path.cwd()
ticket=Path(__file__).resolve().parent
generated=ticket/'🗑️generated'
out=generated/'png-cursor-native'
out.mkdir(exist_ok=True)
listdir=root/'🧰️framework/🔨️modules/🌱️value/📋️list'
subdir='📖️original-octets/🦀️.rs'
stage=generated/'owned-paged-octets-dec12.zip'
with zipfile.ZipFile(stage) as archive:
    parent='tree/'+listdir.relative_to(root).as_posix()
    (out/'cursor.rs').write_bytes(archive.read(parent+'/'+subdir))
    text=archive.read(parent+'/🦀️.rs').decode()
    text=re.sub(r'#\[path\s*=\s*"([^"]+)"\]',
        lambda match:'#[path="'+str(out/'cursor.rs' if match[1]==subdir else listdir/match[1])+'"]',text)
    (out/'list.rs').write_text(text)

code='''pub use semio_framework_value_control_contract::{ValueError,ValueRefusalKind};
pub use semio_framework_value_control_contract as retained_clone;
#[path="LIST"] pub mod list;
pub use list::*;
#[path="SERDE"] mod serde_owners;
'''.replace('LIST',str(out/'list.rs')).replace('SERDE',str(listdir/'🔣️serde/🦀️.rs'))
(out/'root.rs').write_text(code)
base=root/'.cache/b/r/m/u/l/p43afb/debug/build'
rust=root/'.cache/b/t/m/r/9171f2f44c79a380/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc'
lines=(generated/'draw-worker-real.rsp').read_text().splitlines()
args=[v for i,line in enumerate(lines[:-1]) if line=='-L' for v in ('-L',lines[i+1])]
def link(name,identity):
    rlib=base/name.replace('_','-')/identity/'out'/f'lib{name}-{identity}.rlib'
    return [v for part in (rlib.with_suffix('.rmeta'),rlib) for v in ('--extern',f'{name}={part}')]
for name,identity in [('serde','a902e48b691d4d54'),('semio_framework_value_control_contract','23f35883d9182b46'),
                      ('semio_framework_value_retirement_contract','459006a201b6beb5'),
                      ('semio_framework_value_allocation_return','583f72611a770495')]:
    args+=link(name,identity)
common=[str(rust),'--edition=2024','-A','warnings','-C','debuginfo=0']
env={**os.environ,'TMPDIR':str(out)}
library=out/'libowned_byte_list.rlib'
subprocess.run(common+['--crate-name','owned_byte_list','--crate-type=rlib','-o',str(library),str(out/'root.rs')]+args,
    check=True,env=env)
args+=link('semio_framework_value_testing_effect_bank','d87f3495a4daac6c')
args+=['--extern','owned_byte_list='+str(library),'-L','dependency='+str(out)]
(out/'deps.rsp').write_text('\n'.join(args)+'\n')
spec=json.loads((ticket/'paged-byte-owned-production-dec12.json').read_text())
for name,row in spec.items():
    (out/(name+'.bin')).write_bytes(bytes((i*row['seed'])%256 for i in range(row['length'])))
test=(ticket/'test-paged-byte-owned-production-dec12.rs').read_text()
for name,row in spec.items():
    test=test.replace(name.upper()+'_FILE',str(out/(name+'.bin'))).replace(name.upper()+'_PAGE',str(row['pageBytes']))
subprocess.run(common+['--test','-o',str(out/'proof'),'@'+str(out/'deps.rsp'),'-'],
    input=test,text=True,check=True,env=env)
subprocess.run([str(out/'proof'),'--nocapture'],check=True)
