"""🧪 Exercise actual staged Boolean job and funded retirement on a small native stack."""
from pathlib import Path
import hashlib,os,subprocess
root=Path.cwd();ticket=Path(__file__).resolve().parent;out=Path(os.environ['BOOLEAN_PROBE_OUTPUT']);base=root/'.cache/b/r/m/u/l/p43afb/debug/build';rust=root/'.cache/b/t/m/r/9171f2f44c79a380/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc'
funding=root/'🧰️framework/🔨️modules/◻️2d/🛤️path/🎟️work/🧪️tests/🦀️.rs';fixture=root/'✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🎬️scene/🔀️booleans/🔣️.json'
code=(ticket/'test-draw-boolean-vector-dec12.rs').read_text().replace('FUNDING',str(funding)).replace('FIXTURE',str(fixture));code=code.replace('assert_eq!(sizes.len(),2);assert_eq!(sizes,[1024*std::mem::size_of::<Option<Vec<u8>>>();2]);assert_eq!(turns,2051);','assert_eq!(sizes.len(),33);assert_eq!(sizes[0],32*std::mem::size_of::<Vec<u8>>());assert!(sizes[1..].iter().all(|n|*n==2304));assert_eq!(turns,1090);').replace('two {}-byte allocations','33 allocations starting with {} bytes');code+=(ticket/'test-draw-boolean-pages-extra-dec12.rs').read_text();args=[]
for name,identity in [('serde_json','f02f1cc8e28e2438'),('semio_framework_trace','0837645e44d337b3'),('semio_framework_value_testing_allocator','1b785073283427e0')]:
 p=base/(name if name=='serde_json' else name.replace('_','-'))/identity/'out'/f'lib{name}-{identity}.rlib';args+=['--extern',name+'='+str(p.with_suffix('.rmeta')),'--extern',name+'='+str(p)]
cmd=[str(rust),'--edition=2021','--test','-A','warnings','-C','debuginfo=0','-o',str(out/'proof'),'--extern','scene='+str(out/'libboolean_scene_probe.rlib'),'@'+str(out/'deps.rsp'),'-L','dependency='+str(out),*args,'-'];subprocess.run(cmd,input=code,text=True,check=True,env={**os.environ,'TMPDIR':str(out)})
print('test source sha256',hashlib.sha256(code.encode()).hexdigest(),flush=True);subprocess.run([str(out/'proof'),'--nocapture'],check=True)
