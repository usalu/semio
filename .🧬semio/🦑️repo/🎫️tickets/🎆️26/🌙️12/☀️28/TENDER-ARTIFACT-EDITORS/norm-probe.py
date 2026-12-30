"""🧪 Exercise native exchange registrations against the existing component dependency set."""
import json,os,subprocess
from pathlib import Path
scratch=Path(__file__).parent/'🗑️generated'
hub=scratch/'native-hub/debug'
deps=hub/'deps'
fp=hub/'.fingerprint'
out=scratch/'norm-test'
out.mkdir(exist_ok=True)
component=Path('🌎️hub/🧩️compositions/📑️tender').absolute()
src=Path('✏️s/🔌️plugins/📑️tender/🗿️artifacts').absolute()
libs={}
by_hash={p.read_text():p for p in fp.glob('*/lib-*') if not p.suffix}
for _,name,_,ref in json.loads(next(fp.glob('semio-hub-tender-component-*/test-lib-*.json')).read_bytes())['deps']:
 p=by_hash.get(ref.to_bytes(8,'little').hex())
 if not p: continue
 stem=p.name[4:]
 lib=next((x for x in deps.glob('lib'+stem+'-'+p.parent.name.rsplit('-',1)[-1]+'.*') if x.suffix in ('.rlib','.dylib','.so','.dll')),None)
 if lib: libs[name]=lib
paths=[deps,out,scratch/'native-sia/debug/deps',scratch/'native-onorm/debug/deps']
base=['rustc','--edition=2021','-C','debuginfo=0']+sum((['-L',f'dependency={d}'] for d in paths),[])
def extern(names):
 return sum((['--extern',f'{name}={libs[name]}'] for name in names),[])
for name in ['roxmltree','zip']:
 libs[name]=next(lib for d in paths[2:] for lib in d.glob(f'lib{name}-*.rlib'))
for norm in ['gaeb','onorm','sia']:
 crate='semio_tender_'+norm
 libs[crate]=out/('lib'+crate+'.rlib')
 subprocess.run(base+['--crate-name',crate,'--crate-type=rlib',str(src/norm/'🦀️.rs'),'-o',str(libs[crate])]+extern(['semio_tendering','serde','serde_json','zip' if norm=='sia' else 'roxmltree']),check=True)
env=dict(os.environ,CARGO_PKG_VERSION='0.1.0',CARGO_MANIFEST_DIR=str(component/'🧩️component/📦️packages/🦀️rust'))
binary=out/('host.exe' if os.name=='nt' else 'host')
args=base+['--crate-name','semio_hub_tender_component','--test',str(component/'🦀️.rs'),'-o',str(binary)]+extern(libs)
subprocess.run(args,env=env,check=True)
subprocess.run([str(binary)],env=env,check=True)
