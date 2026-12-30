from pathlib import Path
import subprocess,json,struct,zipfile,xml.etree.ElementTree as ET
root=Path.cwd();ticket=root/'.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END';out=ticket/'🗑️generated/28/mesh-writer-audit';out.mkdir(parents=True,exist_ok=True)
base=root/'✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧰️kit/📦️mesh-files';s=(base/'🦀️.rs').read_text().replace('#[path = "🖼️texture/🦀️.rs"]\nmod texture;\npub use texture::*;','',1).replace('#[cfg(test)]\n#[path = "🧪️tests/🔬️unit/🦀️.rs"]\nmod tests;','',1)
needle='    fn position(&self, position: [f32; 3]) -> [f32; 3] {';assert s.count(needle)==1;s=s.replace(needle,needle+' COUNT.fetch_add(1,std::sync::atomic::Ordering::Relaxed);')
f=json.loads((ticket/'mesh-writer-turn-audit.json').read_text())
harness=r'''
static COUNT:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);
fn main(){
 let args=std::env::args().collect::<Vec<_>>();let n=POINT_COUNT;
 for (name,format,visits) in [("plyCloud",MeshFileFormat::PlyCloud,POINT_COUNT),("las",MeshFileFormat::Las,POINT_COUNT),("threeMf",MeshFileFormat::ThreeMf,POINT_COUNT)]{
  let mesh=MeshFileMesh{positions:(0..n).map(|i|[i as f32,0.,0.]).collect(),indices:vec![[0,1,2]],..Default::default()};
  let options=MeshFileOptions{format,unit:MeshFileUnit::Metre,up:MeshFileUp::Z,transform:MeshFileTransform::default()};
  COUNT.store(0,std::sync::atomic::Ordering::Relaxed);let mut writer=MeshFileWriter::new(mesh,options).unwrap();
  assert_eq!(COUNT.load(std::sync::atomic::Ordering::Relaxed),visits);println!("{name} constructor position visits={visits} output capacity={}",writer.out.capacity());
  let before=writer.progress().0;assert!(!writer.step(4096));assert!(writer.progress().0-before<=4096);
  while !writer.step(4096){} std::fs::write(format!("{}/{}",args[1],name),writer.finish()).unwrap();
 }
}
'''.replace('POINT_COUNT',str(f['points']))
rustc=Path.home()/'.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc';binary=out/'check';subprocess.run([str(rustc),'--edition=2024','-Awarnings','-','-o',str(binary)],input=s+'\n'+harness,text=True,check=True,timeout=12);subprocess.run([str(binary),str(out)],check=True,timeout=10)
ply=(out/'plyCloud').read_bytes();header,body=ply.split(b'end_header\n',1);assert b'element vertex 8193\n' in header and len(body)==8193*12
las=(out/'las').read_bytes();assert las[:4]==b'LASF' and struct.unpack_from('<I',las,107)[0]==8193 and len(las)==227+8193*26
with zipfile.ZipFile(out/'threeMf') as z:
 assert z.testzip() is None;model=ET.fromstring(z.read('3D/3dmodel.model'));ns={'m':'http://schemas.microsoft.com/3dmanufacturing/core/2015/02'};assert len(model.findall('.//m:vertex',ns))==8193;assert len(model.findall('.//m:triangle',ns))==1
print('independent PLY/LAS framing and ZIP/XML 3MF counts match')
