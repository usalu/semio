"""🧊️ Build real Block BRep carrier fixtures from live source and a pinned native graph."""
from pathlib import Path
from tempfile import TemporaryDirectory
import json,os,re,subprocess,hashlib
root=Path.cwd();ticket=Path(__file__).parent
build=Path('/private/tmp/claude-501/s/068211072079/scratchpad/block-build-lane/b/debug/build')
hub=root/'✏️s/🔌️plugins/🧱️block/🌉️hubs/🧊️brep';tests=(hub/'🧪️tests/🦀️.rs').read_text()
fp=build/'semio-s-plugin-block-hubs/d5c0b2820036dea4/fingerprint/lib-semio_s_plugin_block_hubs.json';ids={r[1]:r[3] for r in json.loads(fp.read_text())['deps']}
testfp=build/'semio-s-artifact-block-3d-editor/02a8f9b84b76be8b/fingerprint/test-lib-semio_s_artifact_block_3d_editor.json';ids['serde_json']=next(r[3] for r in json.loads(testfp.read_text())['deps'] if r[1]=='serde_json')
index={}
for f in build.glob('*/*/fingerprint/lib-*'):
 if not f.suffix:
  x=f.read_text()
  if len(x)==16:index[int.from_bytes(bytes.fromhex(x),'little')]=f
flags=[]
for alias,identity in ids.items():
 stamp=index[identity];base=stamp.parent.parent/'out';prefix=f"lib{stamp.name[4:].replace('-', '_')}-{stamp.parent.parent.name}";artifact=next((x for x in base.glob(prefix+'.*') if x.suffix in ('.rlib','.dylib','.so','.dll')),None);assert artifact;flags+=['--extern',f'{alias}={artifact}'];meta=artifact.with_suffix('.rmeta')
 if meta.exists():flags+=['--extern',f'{alias}={meta}']
funcs=[]
for name in ['planar_solid_from_topology','axial_sheet_snapshot','periodic_cylinder_snapshot','spherical_sheet_snapshot','complete_sphere_snapshot']:
 i=tests.index('fn '+name+'(');j=tests.index('\n}',i)+2;funcs.append(tests[i:j])
generated=ticket/'🗑️generated';generated.mkdir(exist_ok=True)
with TemporaryDirectory(prefix='pinned-carriers-',dir=generated) as raw:
 d=Path(raw);deps=d/'deps';deps.mkdir()
 for a in build.glob('*/*/out/*'):
  if a.suffix in {'.rlib','.rmeta','.so','.dylib','.dll','.a'}:
   link=deps/a.name
   if not link.exists():link.symlink_to(a)
 test=r'''
use super::*;
use std::collections::HashMap;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint3;
use semio_s_artifact_stdio_semio_brep_schema::schema::snapshot::{BrepEdge,BrepFace,BrepLoop,BrepLoopEdge,BrepVertex};
use crate::pack::snapshot::ArtifactPack;
'''+'\n'.join(funcs)+r'''
pub fn generate() {
 let fixture:serde_json::Value=serde_json::from_slice(&std::fs::read(std::env::var("BREP_ADMISSION_FIXTURE").unwrap()).unwrap()).unwrap();
 let sf:serde_json::Value=serde_json::from_slice(&std::fs::read(std::env::var("BREP_SPHERE_FIXTURE").unwrap()).unwrap()).unwrap();
 let window=planar_solid_from_topology(&fixture["throughHole"],"vertices");
 let mut volume=0.0;super::validate_planar_snapshot(&window,|_,points,triangles|{for triangle in triangles{let [a,b,c]=triangle.map(|i|points[i as usize]);volume+=(0..3).map(|i|a[i]*(b[(i+1)%3]*c[(i+2)%3]-b[(i+2)%3]*c[(i+1)%3])).sum::<f64>()/6.0;}Ok(())}).unwrap();
 assert!((volume-fixture["throughHole"]["expectedVolume"].as_f64().unwrap()).abs()<1e-9);
 let cl=&fixture["periodicCylinder"];let cylinder=periodic_cylinder_snapshot(cl);let verts=cl["solidVertices"].as_u64().unwrap() as usize;let tris=cl["solidTriangles"].as_u64().unwrap() as usize;let sides=cl["sideVertices"].as_u64().unwrap() as usize;
 let mesh=super::mixed_shell::indexed_shell(&cylinder,verts,tris).unwrap();assert_eq!((mesh.positions.len(),mesh.triangles.len()),(verts,tris));assert!(mesh.triangles.iter().take(sides).any(|t|t.contains(&0)&&t.iter().any(|&v|v as usize==sides-2)));
 let sl=&sf["completeSphere"];let sphere=complete_sphere_snapshot(sl);let sm=super::axial_sheet::bounded_axial_sheet(&sphere,sl["maximumVertices"].as_u64().unwrap() as usize,sl["maximumTriangles"].as_u64().unwrap() as usize).unwrap();assert_eq!((sm.positions.len(),sm.triangles.len()),(sl["expectedVertices"].as_u64().unwrap() as usize,sl["expectedTriangles"].as_u64().unwrap() as usize));
 let mut edges=HashMap::new();let mut vol=0.0;for triangle in &sm.triangles{let [a,b,c]=triangle.map(|i|sm.positions[i as usize]);vol+=(0..3).map(|i|a[i]*(b[(i+1)%3]*c[(i+2)%3]-b[(i+2)%3]*c[(i+1)%3])).sum::<f64>()/6.0;for (a,b) in [(triangle[0],triangle[1]),(triangle[1],triangle[2]),(triangle[2],triangle[0])]{assert_ne!(a,b);*edges.entry((a.min(b),a.max(b))).or_insert(0)+=1;}}assert!(edges.values().all(|n|*n==2));let exact=sl["analyticVolume"].as_f64().unwrap();assert!((vol-exact).abs()<exact*sl["maximumRelativeVolumeError"].as_f64().unwrap());
 let mut outputs=Vec::new();for (name,shape) in [("Window",window),("Cylinder",cylinder),("Sphere",sphere)]{let admitted=admit(name,"m","right-handed-z-up",shape.clone()).unwrap();assert_eq!(admitted.snapshot(),&shape);let pack=shape.encode_pack();assert_eq!(SemioBrepSnapshot::decode_pack(&pack).unwrap(),shape);let carrier=encode_source_carrier(name,Unit::Metre,Frame::ZUp,&pack).unwrap();assert!(carrier.len()<=INLINE_SOURCE_MAX_DECODED_BYTES);outputs.push((name,carrier));}
 let dir=std::env::var("BREP_CARRIER_OUTPUT").unwrap();for (name,carrier) in outputs{let p=std::path::Path::new(&dir).join(format!("pinned-{name}.sbrep"));std::fs::write(&p,&carrier).unwrap();println!("{} {}",p.display(),carrier.len());}
}
'''
 module=d/'fixture.rs';module.write_text(test)
 live=(hub/'🦀️.rs').read_text();live=re.sub(r'#\[path = "([^\"]+)"\]',lambda m:'#[path = "'+str(hub/m[1])+'"]',live);live += '\n#[path="'+str(module)+'"] mod pinned_fixture; pub use pinned_fixture::generate;\n'
 hubfile=d/'hub.rs';hubfile.write_text(live);entry=d/'main.rs';entry.write_text('pub extern crate pack; #[path="'+str(hubfile)+'"] mod brep; fn main(){brep::generate();}')
 subprocess.run(['rustc','--edition=2021','-Awarnings','-L',f'dependency={deps}',*flags,str(entry),'-o',str(d/'carrier')],check=True)
 env=os.environ.copy();env['BREP_ADMISSION_FIXTURE']=str(root/'✏️s/🔌️plugins/🧱️block/🧪️tests/🧫️fixtures/🧊️brep-admission/🔣️.json');env['BREP_SPHERE_FIXTURE']=str(root/'✏️s/🔌️plugins/🧱️block/🧪️tests/🧫️fixtures/🧊️brep-sphere/🔣️.json');env['BREP_CARRIER_OUTPUT']=str(generated);env['RUST_MIN_STACK']='16777216'
 subprocess.run([str(d/'carrier')],env=env,check=True)
for name in ('Window','Cylinder','Sphere'):
 p=generated/f'pinned-{name}.sbrep';print(name,len(p.read_bytes()),hashlib.sha256(p.read_bytes()).hexdigest())
