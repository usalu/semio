from pathlib import Path
import subprocess,json,struct,sqlite3,hashlib
root=Path.cwd();ticket=root/'.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END';out=ticket/'🗑️generated/28/las-validation';out.mkdir(parents=True,exist_ok=True)
base=root/'✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧰️kit/📦️mesh-files';s=(base/'🦀️.rs').read_text().replace('#[path = "🖼️texture/🦀️.rs"]\nmod texture;\npub use texture::*;','',1).replace('#[cfg(test)]\n#[path = "🧪️tests/🔬️unit/🦀️.rs"]\nmod tests;','',1)
needle='    fn position(&self, position: [f32; 3]) -> [f32; 3] {';assert s.count(needle)==1;s=s.replace(needle,needle+' COUNT.fetch_add(1,std::sync::atomic::Ordering::Relaxed);');f=json.loads((ticket/'las-validation-single-pass.json').read_text())
harness=r'''
static COUNT:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);
fn main(){
 let args=std::env::args().collect::<Vec<_>>();let n=POINT_COUNT;
 let mesh=MeshFileMesh{positions:(0..n).map(|i|[i as f32,0.,0.]).collect(),indices:vec![[0,1,2]],..Default::default()};
 let options=MeshFileOptions{format:MeshFileFormat::Las,unit:MeshFileUnit::Metre,up:MeshFileUp::Z,transform:MeshFileTransform::default()};
 COUNT.store(0,std::sync::atomic::Ordering::Relaxed);let mut writer=MeshFileWriter::new(mesh,options).unwrap();let visits=COUNT.load(std::sync::atomic::Ordering::Relaxed);assert!(visits<=VISIT_LIMIT,"constructor visited {visits} positions");
 while !writer.step(4096){}std::fs::write(&args[1],writer.finish()).unwrap();
 let invalid=MeshFileMesh{positions:vec![[0.,0.,0.],[3_000_000.,0.,0.]],normals:vec![[f32::NAN,0.,0.],[0.,0.,1.]],..Default::default()};
 let ptr=invalid.positions.as_ptr();let result=MeshFileWriter::new_retaining_mesh(invalid,options);let Err((error,returned))=result else{panic!("invalid mesh accepted")};assert_eq!(error,MeshFileError::NonFinite{attribute:MeshAttribute::Normals,index:0});assert_eq!(returned.positions.as_ptr(),ptr);
 println!("LAS constructor position visits={visits}; error ordering and owner pointer unchanged");
}
'''.replace('POINT_COUNT',str(f['points'])).replace('VISIT_LIMIT',str(f['maximumPositionVisits']))
rustc=Path.home()/'.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc';binary=out/'check';subprocess.run([str(rustc),'--edition=2024','-Awarnings','-','-o',str(binary)],input=s+'\n'+harness,text=True,check=True,timeout=12);subprocess.run([str(binary),str(out/'result.las')],check=True,timeout=10)
actual=(out/'result.las').read_bytes();assert hashlib.sha256(actual).hexdigest()==f['baselineSha256']
assert actual[:4]==b'LASF' and struct.unpack_from('<I',actual,107)[0]==f['points'] and len(actual)==227+26*f['points']
db=sqlite3.connect(':memory:');assert db.execute('select ? * 26 + 227', (f['points'],)).fetchone()[0]==len(actual)
scales=struct.unpack_from('<3d',actual,131); offsets=struct.unpack_from('<3d',actual,155)
for i in [0,1,4096,f['points']-1]:
 grid=struct.unpack_from('<3i',actual,227+i*26); xyz=db.execute('select ? * ? + ?, ? * ? + ?, ? * ? + ?', (grid[0],scales[0],offsets[0],grid[1],scales[1],offsets[1],grid[2],scales[2],offsets[2])).fetchone();assert xyz==(float(i),0.0,0.0)
print('LAS exact baseline parity; independent SQLite extent and decoded positions agree')
