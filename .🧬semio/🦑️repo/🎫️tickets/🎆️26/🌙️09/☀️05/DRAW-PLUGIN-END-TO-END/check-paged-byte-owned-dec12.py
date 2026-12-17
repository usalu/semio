"""🔬 Compile the real list parent with the staged owned cursor and cached effects."""
from pathlib import Path
import hashlib,os,re,subprocess
root=Path.cwd(); ticket=Path(__file__).resolve().parent; out=ticket/'🗑️generated'/'owned-byte-check'; out.mkdir(parents=True,exist_ok=True)
base=root/'.cache/b/r/m/u/l/p43afb/debug/build'
rust=root/'.cache/b/t/m/r/9171f2f44c79a380/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc'
listdir=root/'🧰️framework/🔨️modules/🌱️value/📋️list'
text=(listdir/'🦀️.rs').read_text()
text=re.sub(r'#\[path\s*=\s*"([^"]+)"\]',lambda m:'#[path="'+str(listdir/m.group(1))+'"]',text)
text+='\n#[path="'+str(ticket/'paged-byte-owned-cursor-guarded.rs')+'"] pub mod owned_byte;\n'
(out/'list.rs').write_text(text)
rootcode='''pub use semio_framework_value_control_contract::{ValueError,ValueRefusalKind};
pub use semio_framework_value_control_contract as retained_clone;
#[path="LIST"] pub mod list;
pub use list::*;
#[path="SERDE"] mod serde_owners;
'''.replace('LIST',str(out/'list.rs')).replace('SERDE',str(listdir/'🔣️serde/🦀️.rs'))
(out/'root.rs').write_text(rootcode)
rsp=(ticket/'🗑️generated/draw-worker-real.rsp').read_text().splitlines(); search=[]
for i,v in enumerate(rsp[:-1]):
 if v=='-L': search += ['-L',rsp[i+1]]
def dep(name,ident): return str(base/name.replace('_','-')/ident/'out'/('lib'+name+'-'+ident+'.rlib'))
args=[]
for name,ident in [('serde','a902e48b691d4d54'),('semio_framework_value_control_contract','23f35883d9182b46'),('semio_framework_value_retirement_contract','459006a201b6beb5'),('semio_framework_value_allocation_return','583f72611a770495')]: args+=['--extern',name+'='+dep(name,ident).replace('.rlib','.rmeta'),'--extern',name+'='+dep(name,ident)]
cmd=[str(rust),'--edition=2021','--crate-name','owned_byte_list','--crate-type=rlib','-A','warnings','-C','debuginfo=0','-o',str(out/'libowned_byte_list.rlib'),str(out/'root.rs')]+search+args
subprocess.run(cmd,check=True,env={**os.environ,'TMPDIR':str(out)})
print('compiled real list with staged cursor',hashlib.sha256((listdir/'🦀️.rs').read_bytes()).hexdigest(),flush=True)
name='semio_framework_value_testing_effect_bank'; ident='d87f3495a4daac6c'; p=dep(name,ident)
args+=['--extern',name+'='+p.replace('.rlib','.rmeta'),'--extern',name+'='+p,'--extern','owned_byte_list='+str(out/'libowned_byte_list.rlib'),'-L','dependency='+str(out)]
cmd=[str(rust),'--edition=2021','-A','warnings','-C','debuginfo=0','-o',str(out/'proof'),str(ticket/'paged-byte-owned-native-proof.rs')]+search+args
subprocess.run(cmd,check=True,env={**os.environ,'TMPDIR':str(out)})
subprocess.run([str(out/'proof')],check=True)
