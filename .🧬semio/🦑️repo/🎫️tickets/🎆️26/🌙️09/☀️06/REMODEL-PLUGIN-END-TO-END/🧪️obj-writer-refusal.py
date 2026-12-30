from pathlib import Path
import json,sqlite3,subprocess,tempfile
root=Path.cwd();ticket=next(Path('.🧬semio').rglob('REMODEL-PLUGIN-END-TO-END'));generated=ticket/'🗑️generated/28';generated.mkdir(parents=True,exist_ok=True)
base=root/'✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor'
writer=(base/'🧰️kit/📦️mesh-files/🦀️.rs').read_text().replace('#[path = "🖼️texture/🦀️.rs"]\nmod texture;\npub use texture::*;','',1).replace('#[cfg(test)]\n#[path = "🧪️tests/🔬️unit/🦀️.rs"]\nmod tests;','',1)
join=(base/'🎞️mesh-export/📦️file-work/🦀️.rs').read_text();start=join.index('    fn advance_write(&mut self, cx: &mut StepContext');opening=join.index('{',start);depth=0
for end in range(opening,len(join)):
 depth+=(join[end]=='{')-(join[end]=='}')
 if depth==0:break
method=join[start:end+1]
start=join.index('fn unwritable(error: MeshFileError)');opening=join.index('{',start);depth=0
for end in range(opening,len(join)):
 depth+=(join[end]=='{')-(join[end]=='}')
 if depth==0:break
fault_mapper=join[start:end+1]
fixture=json.loads((ticket/'🧪️obj-writer-refusal.json').read_text())
row=sqlite3.connect(':memory:').execute('select ? >= ?, ? = 0, ? = 1, ? = 0',(fixture['index'],fixture['vertices'],fixture['expected']['published'],fixture['expected']['inputRetained'],fixture['expected']['textureDeallocations'])).fetchone();assert row==(1,1,1,1)
harness=r'''
use std::alloc::{GlobalAlloc,Layout,System};use std::sync::atomic::{AtomicPtr,AtomicUsize,Ordering};
struct TrackingAllocator;static POINTER:AtomicPtr<u8>=AtomicPtr::new(std::ptr::null_mut());static RELEASES:AtomicUsize=AtomicUsize::new(0);
unsafe impl GlobalAlloc for TrackingAllocator {unsafe fn alloc(&self,l:Layout)->*mut u8{unsafe{System.alloc(l)}} unsafe fn dealloc(&self,p:*mut u8,l:Layout){if p==POINTER.load(Ordering::SeqCst){RELEASES.fetch_add(1,Ordering::SeqCst);}unsafe{System.dealloc(p,l)}}}
#[global_allocator] static ALLOCATOR:TrackingAllocator=TrackingAllocator;
const WRITE_ITEMS:usize=4096;
type OriginalTurnFailure=String;
struct ValueError;impl ValueError{fn invariant(s:&str)->String{s.to_string()}}
fn refused(code:&str,message:impl std::fmt::Display)->String{format!("{code}: {message}")}
fn empty()->String{refused("remodeling.mesh-file.empty","empty")}
fn too_large()->String{refused("remodeling.mesh-file.too-large","too large")}
FAULT_MAPPER
struct ArtifactOutputChunks;impl ArtifactOutputChunks{const MAXIMUM_TOTAL_BYTES:usize=1<<20;fn declare_total(&self,_:usize){}}
struct OutputInner{chunks:Option<ArtifactOutputChunks>}struct Output;impl Output{fn original(&self)->Option<&OutputInner>{None}}
struct StepContext<'a>(std::marker::PhantomData<&'a ()>);impl StepContext<'_>{fn consume_fuel(&mut self,_:u64){}}
#[derive(PartialEq,Debug)]enum Stage{Write,Pages}
struct MeshFileWork{writer:Option<MeshFileWriter>,mesh:MeshFileMesh,file:Vec<u8>,output:Output,name:&'static str,mime:&'static str,stage:Stage,options_fail:bool}
impl MeshFileWork{fn options(&self)->Result<MeshFileOptions,String>{if self.options_fail{return Err("mesh file export has no options".into())}Ok(MeshFileOptions{format:MeshFileFormat::ObjZip,unit:MeshFileUnit::Metre,up:MeshFileUp::Z,transform:MeshFileTransform::default()})}fn enter(&mut self,stage:Stage){self.stage=stage;}
METHOD
}
fn retained_refusal(case:&str){
 let mut mesh=MeshFileMesh{positions:vec![[0.,0.,0.],[1.,0.,0.],[0.,1.,0.]],uvs:vec![[0.,0.],[1.,0.],[0.,1.]],indices:vec![[0,1,2]],texture:Some(MeshTexture{bytes:vec![31u8;8192],mime:MeshTextureMime::Png}),..Default::default()};
 let mut options=MeshFileOptions{format:if case=="las"{MeshFileFormat::Las}else{MeshFileFormat::ObjZip},unit:MeshFileUnit::Metre,up:MeshFileUp::Z,transform:MeshFileTransform::default()};
 match case{"transform"=>options.transform.rotation=[0.;4],"index"=>mesh.indices[0][2]=7,"las"=>mesh.positions[1][0]=3_000_000.,_=>unreachable!()};
 let original=mesh.clone();let pointer=mesh.texture.as_ref().unwrap().bytes.as_ptr();
 let (error,returned)=match MeshFileWriter::new_retaining_mesh(mesh,options){Ok(_)=>panic!("unexpected success"),Err(e)=>e};
 assert_eq!(error,match case{"transform"=>MeshFileError::InvalidTransform,"index"=>MeshFileError::IndexOutOfRange{triangle:0,index:7},_=>MeshFileError::TooLarge});assert_eq!(returned.texture.as_ref().unwrap().bytes.as_ptr(),pointer);assert_eq!(returned,original);
}
fn main(){
 for case in CASES{retained_refusal(case);}
 let texture=vec![42u8;65536];POINTER.store(texture.as_ptr() as *mut u8,Ordering::SeqCst);
 let mesh=MeshFileMesh{positions:vec![[0.,0.,0.],[1.,0.,0.],[0.,1.,0.]],uvs:vec![[0.,0.],[1.,0.],[0.,1.]],indices:vec![[0,1,7]],texture:Some(MeshTexture{bytes:texture,mime:MeshTextureMime::Png}),..Default::default()};
 let mut work=MeshFileWork{writer:None,mesh,file:Vec::new(),output:Output,name:"",mime:"",stage:Stage::Write,options_fail:false};
 let error=work.advance_write(&mut StepContext(std::marker::PhantomData)).unwrap_err();
 assert!(error.starts_with("remodeling.mesh-file.invalid:"),"{error}");assert!(work.writer.is_none());assert!(work.file.is_empty());assert_eq!(work.stage,Stage::Write);assert_eq!(work.mesh.positions.len(),3);assert_eq!(work.mesh.texture.as_ref().unwrap().bytes.as_ptr(),POINTER.load(Ordering::SeqCst));assert_eq!(RELEASES.load(Ordering::SeqCst),0);
 work.options_fail=true;let options_error=work.advance_write(&mut StepContext(std::marker::PhantomData)).unwrap_err();assert_eq!(options_error,"mesh file export has no options");assert_eq!(work.mesh.texture.as_ref().unwrap().bytes.as_ptr(),POINTER.load(Ordering::SeqCst));assert_eq!(RELEASES.load(Ordering::SeqCst),0);
 POINTER.store(std::ptr::null_mut(),Ordering::SeqCst);
 println!("typed_refusal=remodeling.mesh-file.invalid published=false input_retained=true texture_deallocations=0 options_retained=true");
}
'''.replace('METHOD',method).replace('FAULT_MAPPER',fault_mapper).replace('CASES','['+','.join(json.dumps(case) for case in fixture['constructorCases'])+']')
with tempfile.TemporaryDirectory(dir=generated) as work:
 source=Path(work)/'join.rs';binary=Path(work)/'join';source.write_text(writer+'\n'+harness)
 rustc='/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc';subprocess.run([rustc,'--edition=2024',str(source),'-o',str(binary)],check=True,timeout=12)
 result=subprocess.run([str(binary)],check=True,capture_output=True,text=True,timeout=10).stdout.strip();print(result);assert result==f"typed_refusal={fixture['expected']['fault']} published=false input_retained=true texture_deallocations={fixture['expected']['textureDeallocations']} options_retained=true"
print('SQLite verified neutral refusal and custody expectations')
