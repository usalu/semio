"""🔬 Check transaction publication without changing the resident Cargo graph."""
import json,sys,subprocess,os
from pathlib import Path
g=Path(__file__).parent/'🗑️generated'
d=g/'wasm-build/wasm32-wasip2/debug/build'
out=g/'relay-meta'
out.mkdir(exist_ok=True)
root=max((d/'semio-plugin-runtime-exchange').glob('*/fingerprint/lib-*.json'),key=lambda f:f.stat().st_mtime)
lookup={p.read_text():p.with_suffix('.json') for p in d.glob('*/*/fingerprint/lib-*') if not p.suffix}
lookup.update({p.read_text():p.with_suffix('.json') for p in (g/'wasm-build/debug/build').glob('*/*/fingerprint/lib-*') if not p.suffix})
sources={'semio_plugin_runtime_exchange':'🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🔄️exchange/'}
owner=max((d/'semio-plugin-retained-command-operation').glob('*/fingerprint/lib-*.json'),key=lambda f:f.stat().st_mtime)
paths={out}
seen=set()
def graph(f):
 if f in seen:return
 seen.add(f)
 paths.add(f.parent.parent/'out')
 for _,name,_,fingerprint in json.loads(f.read_text())['deps']:
  key=fingerprint.to_bytes(8,'little').hex()
  if key in lookup:graph(lookup[key])
graph(root)
graph(owner)
replaced={}
for name,folder in sources.items():
 f=next(p for p in seen if p.stem=='lib-'+name)
 source=Path(folder)/'🦀️.rs'
 target=out/('lib'+name+'-relaycheck.rmeta')
 os.environ['CARGO_MANIFEST_DIR']=str(source.parent.resolve()/'📦️packages/🦀️rust')
 args=['rustc','--crate-name',name,'--edition=2021','--crate-type=lib','--emit=metadata','-Cmetadata=relaycheck','-Cextra-filename=-relaycheck','-Zthreads=1','-Awarnings',str(source),'-o',str(target)]
 for _,dep,_,fingerprint in json.loads(f.read_text())['deps']:
  key=fingerprint.to_bytes(8,'little').hex()
  if dep.startswith('build_script_'):continue
  assert key in lookup,(dep,key)
  base=lookup[key].parent.parent/'out'
  lib=replaced.get(dep) or next(p for p in base.glob('lib*') if p.suffix in ('.rmeta','.dylib','.so'))
  args+=['--extern',dep+'='+str(lib)]
 args+=['--target','wasm32-wasip2','--extern','semio_plugin_retained_command_operation='+str(next((owner.parent.parent/'out').glob('lib*.rmeta')))]
 for folder in paths:args+=['-L','dependency='+str(folder)]
 if subprocess.call(args):sys.exit(1)
 replaced[name]=target
 print('checked',name)
