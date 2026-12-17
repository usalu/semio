"""🔬 Compile exact scene root with staged Boolean result storage against cached dependencies."""
from pathlib import Path
import hashlib,os,re,subprocess
root=Path.cwd();ticket=Path(__file__).resolve().parent;g=ticket/'🗑️generated';out=Path(os.environ.get('VECTOR_PROBE_OUTPUT',str(g/'boolean-exact-check')));out.mkdir(parents=True,exist_ok=True)
scene=root/'✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene';candidate=ticket/'draw-boolean-all-pages-dec12.rs';preparation=Path(os.environ.get('VECTOR_PREP_SOURCE',str(ticket/'draw-vector-fieldwise-retirement-dec12.rs')));base=root/'.cache/b/r/m/u/l/p43afb/debug/build';rust=root/'.cache/b/t/m/r/9171f2f44c79a380/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc'
prepare=preparation.read_text();prepare=re.sub(r'#\[path\s*=\s*"([^"]+)"\]',lambda m:'#[path="'+str(scene/'📋️prepare'/m[1])+'"]',prepare);(out/'prepare.rs').write_text(prepare)
source=(scene/'🦀️.rs').read_text();source=re.sub(r'#\[path\s*=\s*"([^"]+)"\]',lambda m:'#[path="'+str(candidate if m[1]=='🔀️booleans/🦀️.rs' else out/'prepare.rs' if m[1]=='📋️prepare/🦀️.rs' else scene/m[1])+'"]',source);(out/'root.rs').write_text(source)
lines=(g/'draw-worker-real.rsp').read_text().splitlines();args=[v for i,line in enumerate(lines[:-1]) if line=='-L' for v in ('-L',lines[i+1])]
meta=list((base/'semio-s-artifact-draw-drawing-scene').glob('*/out/*.rmeta'));assert len(meta)==1
raw=subprocess.run([str(rust),'-Zls=all',str(meta[0])],capture_output=True,text=True,check=True).stdout
known={key:(base/key.replace('_','-')/ident/'out'/f'lib{key}-{ident}.rmeta') for key,ident in re.findall(r'^\d+ (\w+)-([0-9a-f]+) hash ',raw,re.M)}
manifest=(scene/'📦️packages/🦀️rust/Cargo.toml').read_text().split('[dependencies]',1)[1].split('\n[',1)[0];names=re.findall(r'^([a-zA-Z0-9_-]+)\s*=(?![^\n]*optional\s*=\s*true)',manifest,re.M)
for name in names:
 key=name.replace('-','_');path=known.get(key)
 if path is None or not path.exists():
  matches=list((base/name).glob('*/out/lib'+key+'-*.dylib'));assert len(matches)==1,(name,matches);path=matches[0]
 args+=['--extern',key+'='+str(path)]
 if path.suffix=='.rmeta' and path.with_suffix('.rlib').exists():args+=['--extern',key+'='+str(path.with_suffix('.rlib'))]
(out/'deps.rsp').write_text('\n'.join(args)+'\n')
cmd=[str(rust),'--edition=2021','--crate-name','boolean_scene_probe','--crate-type=rlib','-A','warnings','-C','debuginfo=0','-o',str(out/'libboolean_scene_probe.rlib'),str(out/'root.rs'),'@'+str(out/'deps.rsp')]
subprocess.run(cmd,check=True,env={**os.environ,'TMPDIR':str(out)})
print('staged scene compiled; candidate sha256',hashlib.sha256(candidate.read_bytes()).hexdigest())
