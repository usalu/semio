"""🧪 Exercise Puzzle3D retained catalog staging with actual ZIP and byte-tree codecs."""
import json, os, struct, subprocess, sys, tempfile, zipfile
from pathlib import Path
root=Path.cwd();ticket=Path(__file__).parent
base=ticket/"🐍️verify-portable-catalog.py"
os.environ["SEMIO_PORTABLE_RUST_BUILD"]=str((root/".cache/b/r/m/u/l/pf7885/debug/build").resolve())
namespace={"__file__":str(base)}
exec(compile(base.read_text().split('points = law["mesh"]["vertices"]',1)[0],str(base),"exec"),namespace)
source=namespace["source"].replace('pub use crate::byte_primitives::crc32;', 'pub use crate::byte_primitives::{crc32, Crc32};')
source=source.replace('    let path = args.next().unwrap();','    let path = args.next().unwrap();\n    if path == "--stage" { check_stage(args.next().unwrap(),args.next().unwrap(),args.next().unwrap(),args.next().unwrap(),args.next().unwrap(),args.next().unwrap(),args.next().unwrap(),args.next().unwrap(),args.next().unwrap(),args.next().unwrap(),args.next().unwrap()); return; }')
source+=r'''use std::{cell::RefCell, collections::BTreeMap, rc::Rc};
#[derive(Default)] struct State { pages:BTreeMap<[u8;32],Vec<u8>>, rollbacks:usize, puts:usize, fail:bool }
struct Sink(Rc<RefCell<State>>);
impl puzzle_reader::staged::StagedPages for Sink {
 fn put(&mut self,hash:[u8;32],bytes:Vec<u8>)->Result<(),&'static str>{let mut s=self.0.borrow_mut();s.puts+=1;if s.fail && s.puts==2{return Err("sink-failed")}assert!(bytes.len()<=65536);s.pages.insert(hash,bytes);Ok(())}
 fn rollback(&mut self){let mut s=self.0.borrow_mut();s.rollbacks+=1;s.pages.clear();}
}
fn check_stage(good:std::ffi::OsString, mesh:std::ffi::OsString, corrupt:std::ffi::OsString, malformed:std::ffi::OsString, unbound:std::ffi::OsString, multi:std::ffi::OsString, multi_corrupt:std::ffi::OsString, signed:std::ffi::OsString, unsigned:std::ffi::OsString, browser:std::ffi::OsString, native:std::ffi::OsString) {
 use puzzle_reader::staged::StagedCatalog;

 let mesh=std::fs::read(&mesh).unwrap();
 use puzzle_reader::staged::ranged::{RangeSource,RangedCatalog};
 struct Range {bytes:Vec<u8>, id:u64, largest:usize, reads:usize}
 impl RangeSource for Range {fn identity(&self)->u64{self.id}fn extent(&self)->usize{self.bytes.len()}fn read_at(&mut self,offset:usize,out:&mut[u8])->Result<(),&'static str>{self.largest=self.largest.max(out.len());self.reads+=1;out.copy_from_slice(self.bytes.get(offset..offset+out.len()).ok_or("range")?);Ok(())}}
 for path in [&signed,&unsigned,&browser,&native] {
  let bytes=std::fs::read(path).unwrap();let directory=inspect::open_zip_directory(&bytes).unwrap();let mut position=directory.offset;let mut expected_mesh=Vec::new();for _ in 0..directory.count {let (entry,next)=inspect::plan_zip_entry(&bytes,position).unwrap();assert_eq!(byte_primitives::crc32(&bytes[entry.payload.clone()]),entry.crc);if entry.name=="meshes/1.glb"{expected_mesh=bytes[entry.payload].to_vec();}position=next;}inspect::close_zip_directory(&directory,position).unwrap();
  let state=Rc::new(RefCell::new(State::default()));let mut source=Range{bytes,id:7,largest:0,reads:0};let mut job=RangedCatalog::new(&source,Sink(state.clone())).unwrap();let mut turns=0;while !job.advance(&mut source).unwrap(){turns+=1;assert!(turns<1000)}assert!(source.largest<=65536 && source.reads>4);let expected=source.bytes.len();assert!(expected>0);
  job.take(&source).unwrap().publish(|fragment,_|{let row=&fragment["objectKinds"][0]["representations"][1];let parsed=semio_framework_replication_mutation::StoredReference::parse(row["url"].as_str().unwrap().strip_prefix("semio-blob:").unwrap()).unwrap();let [semio_framework_replication_mutation::StoredReference::Bytes(reference)]=parsed.as_slice() else {panic!("reference")};let mut reader=semio_framework_replication_mutation::ByteTreeReader::new(reference).unwrap();let pages=state.borrow();while let Some(link)=reader.next(){reader.accept(&pages.pages[&link.hash]).unwrap();}let recovered=reader.into_bytes().unwrap();assert_eq!(recovered,expected_mesh);assert_eq!(recovered.len() as u64,reference.byte_size);Ok(())}).unwrap();assert_eq!(state.borrow().rollbacks,0);
 }


 struct Paused { bytes:Vec<u8>, ready:bool }
 impl RangeSource for Paused {fn identity(&self)->u64{5}fn extent(&self)->usize{self.bytes.len()}fn maximum_read(&self)->usize{512}fn read_at(&mut self,offset:usize,out:&mut[u8])->Result<(),&'static str>{if !self.ready{return Err("source-not-funded")}out.copy_from_slice(&self.bytes[offset..offset+out.len()]);Ok(())}}
 {let bytes=std::fs::read(&browser).unwrap();let state=Rc::new(RefCell::new(State::default()));let mut source=Paused{bytes,ready:false};let mut job=RangedCatalog::new(&source,Sink(state.clone())).unwrap();for _ in 0..3{assert!(!job.advance(&mut source).unwrap());}assert_eq!(state.borrow().rollbacks,0);source.ready=true;let mut turns=0;while !job.advance(&mut source).unwrap(){turns+=1;assert!(turns<1000)}assert!(turns>1);drop(job);assert_eq!(state.borrow().rollbacks,1);}
 struct FileRange {file:std::fs::File,len:usize,id:u64,largest:usize,reads:usize}
 impl RangeSource for FileRange {fn identity(&self)->u64{self.id}fn extent(&self)->usize{self.len}fn read_at(&mut self,offset:usize,out:&mut[u8])->Result<(),&'static str>{use std::io::{Read,Seek};self.largest=self.largest.max(out.len());self.reads+=1;self.file.seek(std::io::SeekFrom::Start(offset as u64)).map_err(|_|"seek")?;self.file.read_exact(out).map_err(|_|"read")}}
 for path in [&signed,&native] {
  let file=std::fs::File::open(path).unwrap();let len=file.metadata().unwrap().len() as usize;let mut source=FileRange{file,len,id:9,largest:0,reads:0};let state=Rc::new(RefCell::new(State::default()));let mut job=RangedCatalog::new(&source,Sink(state.clone())).unwrap();while !job.advance(&mut source).unwrap(){}assert!(source.largest<=65536 && source.reads>12);
  job.take(&source).unwrap().publish(|fragment,_|{let url=fragment["objectKinds"][0]["representations"][1]["url"].as_str().unwrap();let parsed=semio_framework_replication_mutation::StoredReference::parse(url.strip_prefix("semio-blob:").unwrap()).unwrap();let [semio_framework_replication_mutation::StoredReference::Bytes(reference)]=parsed.as_slice() else {panic!("reference")};let mut reader=semio_framework_replication_mutation::ByteTreeReader::new(reference).unwrap();let pages=state.borrow();while let Some(link)=reader.next(){reader.accept(&pages.pages[&link.hash]).unwrap();}assert_eq!(reader.into_bytes().unwrap(),mesh);Ok(())}).unwrap();assert_eq!(state.borrow().rollbacks,0);
 }
 for path in [&signed,&unsigned] {
  let mut bytes=std::fs::read(path).unwrap();let directory=inspect::open_zip_directory(&bytes).unwrap();let (first,next)=inspect::plan_zip_entry(&bytes,directory.offset).unwrap();let _=first;let (second,_)=inspect::plan_zip_entry(&bytes,next).unwrap();let descriptor=second.payload.end;let corrupt=if bytes[descriptor..descriptor+4]==0x08074b50u32.to_le_bytes(){descriptor+4}else{descriptor};bytes[corrupt]^=1;
  assert!(inspect::plan_zip_entry(&bytes,next).is_err());let state=Rc::new(RefCell::new(State::default()));let mut source=Range{bytes,id:7,largest:0,reads:0};{let mut job=RangedCatalog::new(&source,Sink(state.clone())).unwrap();loop{match job.advance(&mut source){Ok(false)=>(),Ok(true)=>panic!("descriptor accepted"),Err(_)=>break}}}assert_eq!(state.borrow().rollbacks,1);assert!(state.borrow().pages.is_empty());
 }
 {let bytes=std::fs::read(&signed).unwrap();let state=Rc::new(RefCell::new(State::default()));let mut source=Range{bytes,id:7,largest:0,reads:0};{let mut job=RangedCatalog::new(&source,Sink(state.clone())).unwrap();for _ in 0..5{job.advance(&mut source).unwrap();}source.id=8;assert_eq!(job.advance(&mut source).unwrap_err(),"catalog-source-changed");}assert_eq!(state.borrow().rollbacks,1);assert!(state.borrow().pages.is_empty());}
 let input=std::fs::read(good).unwrap();let state=Rc::new(RefCell::new(State::default()));
 let mut work=StagedCatalog::new(&input,Sink(state.clone())).unwrap();let mut turns=0;let mut previous=0;while !work.advance(&input).unwrap(){turns+=1;assert!(turns<1000);let (done,total)=work.progress();assert!(done>=previous && done-previous<=65536 && total==mesh.len());previous=done;}assert_eq!(work.progress(),(mesh.len(),mesh.len()));assert!(turns>12);
 work.take(&input).unwrap().publish(|fragment,_| {let url=fragment["objectKinds"][0]["representations"][1]["url"].as_str().unwrap();let parsed=semio_framework_replication_mutation::StoredReference::parse(url.strip_prefix("semio-blob:").unwrap()).unwrap();let [semio_framework_replication_mutation::StoredReference::Bytes(reference)]=parsed.as_slice() else {panic!("invalid reference")};assert_eq!(reference.byte_size,mesh.len() as u64);let mut reader=semio_framework_replication_mutation::ByteTreeReader::new(reference).unwrap();let pages=state.borrow();while let Some(link)=reader.next(){reader.accept(&pages.pages[&link.hash]).unwrap();}assert_eq!(reader.into_bytes().unwrap(),mesh);Ok(())}).unwrap();assert_eq!(state.borrow().rollbacks,0);
 let replacement=input.clone();let state=Rc::new(RefCell::new(State::default()));{let mut job=StagedCatalog::new(&input,Sink(state.clone())).unwrap();for _ in 0..5{job.advance(&input).unwrap();}assert_eq!(job.advance(&replacement).unwrap_err(),"catalog-source-changed");}assert_eq!(state.borrow().rollbacks,1);assert!(state.borrow().pages.is_empty());
 let state=Rc::new(RefCell::new(State::default()));{let mut job=StagedCatalog::new(&input,Sink(state.clone())).unwrap();while !job.advance(&input).unwrap(){}assert!(job.take(&replacement).is_err());}assert_eq!(state.borrow().rollbacks,1);assert!(state.borrow().pages.is_empty());
 let state=Rc::new(RefCell::new(State::default()));{let mut job=StagedCatalog::new(&input,Sink(state.clone())).unwrap();for _ in 0..5{job.advance(&input).unwrap();}job.cancel();}assert_eq!(state.borrow().rollbacks,1);assert!(state.borrow().pages.is_empty());
 let state=Rc::new(RefCell::new(State{fail:true,..Default::default()}));{let mut job=StagedCatalog::new(&input,Sink(state.clone())).unwrap();while job.advance(&input).is_ok() {}}assert_eq!(state.borrow().rollbacks,1);assert!(state.borrow().pages.is_empty());
 for (path,expected) in [(corrupt,"invalid-catalog-archive-checksum"),(malformed,"invalid-catalog-glb")] {let bytes=std::fs::read(path).unwrap();let state=Rc::new(RefCell::new(State::default()));{let mut job=StagedCatalog::new(&bytes,Sink(state.clone())).unwrap();loop {match job.advance(&bytes){Ok(false)=>(),Ok(true)=>panic!("accepted bad"),Err(e)=>{assert_eq!(e,expected);break}}}}assert_eq!(state.borrow().rollbacks,1);assert!(state.borrow().pages.is_empty());}
 let bytes=std::fs::read(multi).unwrap();let state=Rc::new(RefCell::new(State::default()));{let mut job=StagedCatalog::new(&bytes,Sink(state.clone())).unwrap();while !job.advance(&bytes).unwrap(){}job.take(&bytes).unwrap().publish(|fragment,_|{let rows=fragment["objectKinds"][0]["representations"].as_array().unwrap();let mut second=mesh.clone();let last=second.len()-36;second[last..].copy_from_slice(&[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,128,63,0,0,0,0,0,0,128,63,0,0,0,0,0,0,0,0]);for (slot,expected) in [(1,&mesh),(3,&second)] {let url=rows[slot]["url"].as_str().unwrap();let parsed=semio_framework_replication_mutation::StoredReference::parse(url.strip_prefix("semio-blob:").unwrap()).unwrap();let [semio_framework_replication_mutation::StoredReference::Bytes(reference)]=parsed.as_slice() else {panic!("invalid reference")};let mut reader=semio_framework_replication_mutation::ByteTreeReader::new(reference).unwrap();let pages=state.borrow();while let Some(link)=reader.next(){reader.accept(&pages.pages[&link.hash]).unwrap();}assert_eq!(&reader.into_bytes().unwrap(),expected);}Ok(())}).unwrap();}assert_eq!(state.borrow().rollbacks,0);
 let state=Rc::new(RefCell::new(State::default()));{let mut job=StagedCatalog::new(&bytes,Sink(state.clone())).unwrap();while job.progress().0 <= mesh.len(){assert!(!job.advance(&bytes).unwrap());}drop(job);}assert_eq!(state.borrow().rollbacks,1);assert!(state.borrow().pages.is_empty());
 let bytes=std::fs::read(multi_corrupt).unwrap();let state=Rc::new(RefCell::new(State::default()));{let mut job=StagedCatalog::new(&bytes,Sink(state.clone())).unwrap();loop{match job.advance(&bytes){Ok(false)=>(),Ok(true)=>panic!("accepted corrupt second"),Err(e)=>{assert_eq!(e,"invalid-catalog-archive-checksum");break}}}}assert_eq!(state.borrow().rollbacks,1);assert!(state.borrow().pages.is_empty());
 let bytes=std::fs::read(unbound).unwrap();let state=Rc::new(RefCell::new(State::default()));assert!(StagedCatalog::new(&bytes,Sink(state.clone())).is_err());assert_eq!(state.borrow().rollbacks,1);
 let state=Rc::new(RefCell::new(State::default()));{let mut job=StagedCatalog::new(&input,Sink(state.clone())).unwrap();while !job.advance(&input).unwrap(){}assert!(job.take(&input).unwrap().publish::<()>(|_,_|Err("refused")).is_err());}assert_eq!(state.borrow().rollbacks,1);assert!(state.borrow().pages.is_empty());
}
'''
fixture_path=next((root/"✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d").glob("**/🚪️io/🧩️catalog-bundles/🧳️staged/🔣️.json"));law=json.loads(fixture_path.read_bytes())
positions=struct.pack("<9f",*law["vertexPositions"])
header=json.dumps({"asset":{"version":"2.0"},"scene":0,"scenes":[{"nodes":[0]}],"nodes":[{"mesh":0}],"meshes":[{"primitives":[{"attributes":{"POSITION":0}}]}],"accessors":[{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3","min":[0,0,0],"max":[1,1,0]}],"bufferViews":[{"buffer":0,"byteLength":len(positions),"target":34962}],"buffers":[{"byteLength":len(positions)}],"extras":{"padding":"x"*law["paddingBytes"]}},separators=(",",":")).encode();header+=b" "*(-len(header)%4)
mesh=struct.pack("<4sIII4s",b"glTF",2,28+len(header)+len(positions),len(header),b"JSON")+header+struct.pack("<I4s",len(positions),b"BIN\0")+positions
assert len(mesh)>750000
build=Path(os.environ["SEMIO_PORTABLE_RUST_BUILD"]);generated=ticket/"🗑️generated";generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="puzzle3d-large-",dir=generated) as folder:
 w=Path(folder);extension=".dll" if sys.platform=="win32" else ".dylib" if sys.platform=="darwin" else ".so";shim=w/(("" if sys.platform=="win32" else "lib")+"zip_derives"+extension); (w/"macros.rs").write_text(namespace["macros"]);subprocess.run(["rustc","--edition=2024","--crate-name","zip_derives","--crate-type=proc-macro",str(w/"macros.rs"),"-o",str(shim)],check=True)
 libs=w/"libs";libs.mkdir()
 for a in build.glob("*/*/out/*"):
  if a.suffix in {".rlib",".rmeta",".dylib",".so",".dll",".a"}:
   link=libs/a.name
   if not link.exists():link.symlink_to(a)
 args=["rustc","--edition=2024","-Awarnings","-L",f"dependency={libs}"]
 for alias in ("value_derive","framework_schema","semio_framework_dsl_record_derive"):args += ["--extern",f"{alias}={shim}"]
 for d,n in [("semio-framework-pack-json","semio_framework_pack_json"),("semio-framework-replication-mutation","semio_framework_replication_mutation")]:
  choices=sorted((build/d).glob(f"*/*/lib{n}-*.rlib"),reverse=True);a=next(c for c in choices if c.with_suffix(".rmeta").is_file());args += ["--extern",f"{n}={a}","--extern",f"{n}={a.with_suffix('.rmeta')}"]
 (w/"source.rs").write_text(source);subprocess.run(args+[str(w/"source.rs"),"-o",str(w/"test")],check=True)
 (w/"mesh.glb").write_bytes(mesh)
 subprocess.run(["bun",str(ticket/"🧪️puzzle3d-large-glb-oracle.mjs"),w/"mesh.glb"],check=True)
 def archive(path,payload,slot=1):
  manifest={"schema":"manifest","objectKinds":[{"representations":[{"url":""},{"url":f"semio-catalog:meshes/{slot}.glb"}]}]}
  with zipfile.ZipFile(path,"w",compression=zipfile.ZIP_STORED) as z:z.writestr("catalog.json",json.dumps(manifest,separators=(",",":")));z.writestr("meshes/1.glb",payload)
 archive(w/"good.zip",mesh);archive(w/"invalid.zip",b"bad!"+mesh[4:]);archive(w/"unbound.zip",mesh,0)
 second=mesh[:-36]+struct.pack("<9f",0,0,0,0,1,0,1,0,0)
 multi_manifest={"schema":"manifest","objectKinds":[{"representations":[{"url":""},{"url":"semio-catalog:meshes/1.glb"},{"url":""},{"url":"semio-catalog:meshes/3.glb"}]}]}
 with zipfile.ZipFile(w/"multi.zip","w",compression=zipfile.ZIP_STORED) as z:
  z.writestr("catalog.json",json.dumps(multi_manifest,separators=(",",":")));z.writestr("meshes/1.glb",mesh);z.writestr("meshes/3.glb",second)
 multi_corrupt=bytearray((w/"multi.zip").read_bytes())
 with zipfile.ZipFile(w/"multi.zip") as z:
  assert z.testzip() is None and z.read("meshes/1.glb")==mesh and z.read("meshes/3.glb")==second
  entry=z.getinfo("meshes/3.glb");offset=entry.header_offset+30+len(entry.filename.encode())
 multi_corrupt[offset+100]^=1;(w/"multi-corrupt.zip").write_bytes(multi_corrupt)

 import zlib
 def descriptor_zip(path,signed):
  members=[("catalog.json",json.dumps({"schema":"manifest","objectKinds":[{"representations":[{"url":""},{"url":"semio-catalog:meshes/1.glb"}]}]},separators=(",",":")).encode()),("meshes/1.glb",mesh)]
  out=bytearray();central=[]
  for name,payload in members:
   name=name.encode();offset=len(out);crc=zlib.crc32(payload);size=len(payload)
   out.extend(struct.pack("<IHHHHHIIIHH",0x04034b50,20,8,0,0,0,0,0,0,len(name),0)+name+payload)
   if signed:out.extend(struct.pack("<I",0x08074b50))
   out.extend(struct.pack("<III",crc,size,size))
   central.append(struct.pack("<IHHHHHHIIIHHHHHII",0x02014b50,20,20,8,0,0,0,crc,size,size,len(name),0,0,0,0,0,offset)+name)
  offset=len(out)
  for entry in central:out.extend(entry)
  size=len(out)-offset;out.extend(struct.pack("<IHHHHIIH",0x06054b50,0,0,len(central),len(central),size,offset,0));path.write_bytes(out)
  with zipfile.ZipFile(path) as z:assert z.testzip() is None and z.read("meshes/1.glb")==mesh
 descriptor_zip(w/"signed.zip",True);descriptor_zip(w/"unsigned.zip",False)
 small_header=json.dumps({"asset":{"version":"2.0"},"scene":0,"scenes":[{"nodes":[0]}],"nodes":[{"mesh":0}],"meshes":[{"primitives":[{"attributes":{"POSITION":0}}]}],"accessors":[{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3","min":[0,0,0],"max":[1,1,0]}],"bufferViews":[{"buffer":0,"byteLength":len(positions),"target":34962}],"buffers":[{"byteLength":len(positions)}]},separators=(",",":")).encode();small_header+=b" "*(-len(small_header)%4)
 small=struct.pack("<4sIII4s",b"glTF",2,28+len(small_header)+len(positions),len(small_header),b"JSON")+small_header+struct.pack("<I4s",len(positions),b"BIN\0")+positions
 (w/"small.glb").write_bytes(small);browser_script=ticket/"🧪️browser-retained-catalog.ts"
 storage=subprocess.check_output(["bun",str(browser_script),"--reference",w/"small.glb"],text=True).strip()
 manifest=json.dumps({"schema":"manifest","objectKinds":[{"representations":[{"url":""},{"url":"semio-catalog:meshes/1.glb"}]}]},separators=(",",":"))
 plan={"version":1,"revision":"b"*64,"entries":[{"path":"catalog.json","text":manifest},{"path":"meshes/1.glb","reference":storage}]};(w/"browser-plan.json").write_text(json.dumps(plan))
 subprocess.run(["bun",str(browser_script),w/"browser-plan.json",w/"small.glb",w/"browser.zip"],check=True)
 with zipfile.ZipFile(w/"browser.zip") as z:assert z.testzip() is None and z.read("meshes/1.glb")==small
 (w/"native-manifest.json").write_text(manifest)
 env={**os.environ,"NATIVE_CATALOG":str((w/"native-manifest.json").resolve()),"NATIVE_GLB":str((w/"mesh.glb").resolve()),"NATIVE_ARCHIVE":str((w/"native.zip").resolve()),"NATIVE_NAMES":"meshes/1.glb"}
 subprocess.run([sys.executable,str(ticket/"🧪️native-puzzle-builder.py")],env=env,check=True)
 with zipfile.ZipFile(w/"native.zip") as z:
  assert z.testzip() is None and z.read("meshes/1.glb")==mesh and all(entry.flag_bits & 8 for entry in z.infolist())
 corrupt=bytearray((w/"good.zip").read_bytes());
 with zipfile.ZipFile(w/"good.zip") as z: entry=z.getinfo("meshes/1.glb");offset=entry.header_offset+30+len(entry.filename.encode())
 corrupt[offset+100]^=1;(w/"corrupt.zip").write_bytes(corrupt)
 with zipfile.ZipFile(w/"good.zip") as z:assert z.testzip() is None and z.read("meshes/1.glb")==mesh
 subprocess.run([w/"test","--stage",w/"good.zip",w/"mesh.glb",w/"corrupt.zip",w/"invalid.zip",w/"unbound.zip",w/"multi.zip",w/"multi-corrupt.zip",w/"signed.zip",w/"unsigned.zip",w/"browser.zip",w/"native.zip"],check=True)
 print(f"large GLB exact staged byte tree verified: {len(mesh)} bytes")
