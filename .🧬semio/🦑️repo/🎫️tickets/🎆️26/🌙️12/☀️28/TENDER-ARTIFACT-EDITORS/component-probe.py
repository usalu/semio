"""🧪 Test the native plugin against a cached Cargo debug dependency graph including its WIT export macro. Run from the repository root with an optional Cargo target directory."""
from itertools import product
from pathlib import Path
import os,re,shutil,subprocess,sys
ticket=Path(__file__).parent.absolute()
scratch=ticket/'🗑️generated/snapshot'
scratch.mkdir(parents=True,exist_ok=True)
target=Path(sys.argv[1]).absolute() if len(sys.argv)>1 else ticket/'🗑️generated/native-hub'
deps=target/'debug/deps'
root=Path('🌎️hub/🧩️compositions/📑️tender/🦀️.rs').absolute()
harness=root
aliases={name:'semio_os_kernel' for name in ['pack','store','protocol','dsl']}
names=['semio_framework_async','semio_os_kernel','semio_framework_diagnostic','semio_framework_dsl_record','semio_framework_dsl_record_derive','semio_framework_schema_composition','semio_framework_value','semio_framework_value_derive','semio_framework_pack_json','semio_framework_job','semio_framework_schema_state','semio_os_store_one_item','semio_tendering','semio_os_command','semio_ui_locale','semio_framework_2d_compute','semio_framework_artifact_reference','semio_plugin','semio_framework_dispatch_macros','semio_framework_schema_registry','serde_json','serde']
from collections import defaultdict
import json
fingerprints=deps.parent/'.fingerprint'
by_hash={}
chosen=defaultdict(list)
for p in fingerprints.glob('*/lib-*'):
 if p.suffix != '.json':
  by_hash[p.read_text()]=p
source=max(fingerprints.glob('semio-plugin-*/lib-semio_plugin'),key=lambda p:p.stat().st_mtime)
todo=[source]
visited=set()
while todo:
 fingerprint=todo.pop(0)
 if fingerprint in visited:continue
 visited.add(fingerprint)
 crate=fingerprint.name.removeprefix('lib-')
 matching=list(deps.glob('lib'+crate+'-'+fingerprint.parent.name.rsplit('-',1)[-1]+'.rlib'))+list(deps.glob('lib'+crate+'-'+fingerprint.parent.name.rsplit('-',1)[-1]+'.dylib'))
 chosen[crate].extend(matching)
 details=Path(str(fingerprint)+'.json')
 if details.exists():
  for pid,name,public,n in json.loads(details.read_bytes())['deps']:
   candidate=by_hash.get(n.to_bytes(8,'little').hex())
   if candidate is not None:todo.append(candidate)
def files(name):
 crate=aliases.get(name,name)
 matches=sorted((p for p in deps.glob(f'lib{crate}-*') if p.suffix in ('.rlib','.dylib')),key=lambda p:p.stat().st_mtime,reverse=True)
 return chosen.get(crate,[])[:1] or matches[:1]
base=[os.environ.get('RUSTC') or shutil.which('rustc') or 'rustc','--edition','2021','--crate-name','semio_hub_tender_component','--test',str(harness),'-L',f'dependency={deps}','-o',str(scratch/('component-test.exe' if os.name=='nt' else 'component-test'))]
env=dict(os.environ,CARGO_PKG_VERSION='0.1.0',CARGO_MANIFEST_DIR=str(Path('🌎️hub/🧩️compositions/📑️tender/🧩️component/📦️packages/🦀️rust').absolute()))
best=None
for selection in product(*(files(n) for n in names)):
 args=sum((['--extern',f'{name}={path}'] for name,path in zip(names,selection)),[])
 run=subprocess.run(base+args,capture_output=True,text=True,env=env)
 if run.returncode==0:break
 if best is None or len(run.stderr)<len(best):
  best=run.stderr
  (scratch/'mutation-errors.log').write_text(best)
  (scratch/'best-args.txt').write_text('\n'.join(args))
else:
 print((best or 'Missing cached host library')[:5500])
 sys.exit(1)
sys.exit(subprocess.run([str(scratch/('component-test.exe' if os.name=='nt' else 'component-test'))]).returncode)
