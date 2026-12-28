"""🧪️ Check CAD carrier view against the real neutral codec and independent struct fixture."""
from pathlib import Path
from tempfile import TemporaryDirectory
import json, struct, subprocess
root=Path.cwd();ticket=Path(__file__).parent
neutral=(root/'✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/🧬️schema/📦️carrier/🦀️.rs').resolve()
live=(root/'✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️native-brep-pack/📦️carrier.rs').resolve()
fixture=json.loads(neutral.with_name('🧪️wire.json').read_text())
source=r'''
extern crate self as semio_framework_job;
extern crate self as semio_plugin;
extern crate self as semio_framework_value;
extern crate self as semio_os_kernel;
extern crate self as semio_s_artifact_stdio_semio_brep_schema;
#[macro_export] macro_rules! artifact_retire_leaf { ($t:ty)=>{}; }
pub trait ByteReadSource: Sync { fn byte_len(&self)->usize; fn byte_at(&self,index:usize)->Option<u8>; fn contiguous_fragment(&self,_:usize)->Option<&[u8]>{None} fn read_bytes(&self,offset:usize,out:&mut[u8])->usize{let n=self.byte_len().saturating_sub(offset).min(out.len());for i in 0..n{out[i]=self.byte_at(offset+i).unwrap()}n} }
impl ByteReadSource for Vec<u8>{fn byte_len(&self)->usize{self.len()}fn byte_at(&self,i:usize)->Option<u8>{self.get(i).copied()}fn contiguous_fragment(&self,i:usize)->Option<&[u8]>{self.get(i..).filter(|s|!s.is_empty())}}
#[derive(Default)] pub struct RetirementDemand;#[derive(Debug)] pub struct ValueError;#[derive(Debug)] pub struct OriginalTurnFailure;
#[derive(Debug)] pub struct Fault;impl From<&str> for Fault{fn from(_: &str)->Self{Self}}
impl From<Fault> for OriginalTurnFailure{fn from(_:Fault)->Self{Self}}
impl From<ValueError> for OriginalTurnFailure {fn from(_:ValueError)->Self{Self}}
#[derive(Default)] pub struct Progress;
pub enum InteractiveJobCloseStep{Complete{progress:Progress},Pending}
pub struct StepContext<'a>{id:u64, marker:std::marker::PhantomData<&'a()>}
#[derive(Clone,Copy)] pub struct OriginalSourceBinding(u64);impl OriginalSourceBinding {pub fn borrow(cx:&StepContext<'_>)->Self{Self(cx.id)} pub fn matches(&self,cx:&StepContext<'_>)->bool{self.0==cx.id}} 
pub fn close_original_source_effect_step(cx:&mut StepContext<'_>,_:RetirementDemand,f:impl FnOnce(&mut ())->bool)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{let _=cx;f(&mut ());Ok(InteractiveJobCloseStep::Pending)}
pub mod retirement {pub mod controlled {
 pub struct ControlledRetirement<T>{value:Option<T>,steps:usize}
 impl<T> ControlledRetirement<T>{pub fn retain(value:T)->Self{Self{value:Some(value),steps:0}} pub fn original(&self)->Option<&T>{self.value.as_ref()} pub fn terminal_is_empty(&self)->bool{self.value.is_none()} pub fn next_demand(&self,_:usize)->Result<crate::RetirementDemand,crate::ValueError>{Ok(crate::RetirementDemand)} pub fn step(&mut self,_:usize,_:&mut())->bool{self.steps+=1;if self.steps==3{self.value=None}true}}
}}
pub mod os_store {pub mod serialization {#[derive(Debug)] pub struct OriginalSnapshotPackOutput{pub bytes:Vec<u8>} impl OriginalSnapshotPackOutput{pub fn bytes(&self)->&Vec<u8>{&self.bytes}}}}
''' + f'#[path = {json.dumps(str(neutral),ensure_ascii=False)}] pub mod carrier;\n#[path = {json.dumps(str(live),ensure_ascii=False)}] mod cad;\n' + r'''
struct Fragments(Vec<u8>);
impl ByteReadSource for Fragments {fn byte_len(&self)->usize{self.0.len()} fn byte_at(&self,i:usize)->Option<u8>{self.0.get(i).copied()} fn contiguous_fragment(&self,i:usize)->Option<&[u8]>{if i>=self.0.len(){None}else{Some(&self.0[i..(i+2).min(self.0.len())])}}}
fn main(){
 let pack=os_store::serialization::OriginalSnapshotPackOutput{bytes:vec![1,2,3]};
 let prefix=cad::prefix("板",&pack).unwrap();let fragments=Fragments(pack.bytes.clone());let view=cad::CadBrepCarrierView::new(&prefix,&fragments).unwrap();
 let mut all=vec![0;view.byte_len()];assert_eq!(view.read_bytes(0,&mut all),all.len());
 let decoded=carrier::parse_source_carrier(&all).unwrap();assert_eq!(decoded.claimed_source_id,"板");assert_eq!(decoded.unit,carrier::Unit::Metre);assert_eq!(decoded.frame,carrier::Frame::ZUp);assert_eq!(decoded.pack,&[1,2,3]);
 for start in 0..=all.len()+1 {for len in 0..=all.len()+1 {let mut out=vec![0;len];let n=view.read_bytes(start,&mut out);let expect=all.get(start..).unwrap_or(&[]);assert_eq!(&out[..n],&expect[..expect.len().min(len)]);}}
 for i in 0..all.len(){assert_eq!(view.byte_at(i),Some(all[i]));assert_eq!(view.contiguous_fragment(i).unwrap()[0],all[i]);}assert!(view.byte_at(all.len()).is_none());
 let mut bad=prefix.clone();bad.push(0);assert!(cad::CadBrepCarrierView::new(&bad,&fragments).is_err());assert!(cad::CadBrepCarrierView::new(&prefix,&Fragments(vec![1,2])).is_err());
 let mut cx=StepContext{id:1,marker:std::marker::PhantomData};let foreign=StepContext{id:2,marker:std::marker::PhantomData};let wrong=cad::CadBrepCarrierRetirement::new("foreign",prefix.clone(),os_store::serialization::OriginalSnapshotPackOutput{bytes:vec![1,2,3]},&cx);assert!(wrong.is_err());let mut wrong_unit=prefix.clone();wrong_unit[5]=2;assert!(cad::CadBrepCarrierRetirement::new("板",wrong_unit,os_store::serialization::OriginalSnapshotPackOutput{bytes:vec![1,2,3]},&cx).is_err());let mut wrong_frame=prefix.clone();wrong_frame[6]=1;assert!(cad::CadBrepCarrierRetirement::new("板",wrong_frame,os_store::serialization::OriginalSnapshotPackOutput{bytes:vec![1,2,3]},&cx).is_err());let mut owner=cad::CadBrepCarrierRetirement::new("板",prefix.clone(),pack,&cx).unwrap();assert!(owner.view(&cx).unwrap().is_some());assert!(owner.view(&foreign).is_err());assert!(owner.close(1024,&mut StepContext{id:2,marker:std::marker::PhantomData}).is_err());owner.close(1024,&mut cx).unwrap();assert!(owner.view(&cx).unwrap().is_none());while !owner.terminal_is_empty(){owner.close(1024,&mut cx).unwrap();}
 println!("{}",all.iter().map(|b|format!("{b:02x}")).collect::<String>());
 let path=std::env::args().nth(1).unwrap();let original=std::fs::read(path).unwrap();let fixture_pack=os_store::serialization::OriginalSnapshotPackOutput{bytes:original.clone()};
 let fixture_prefix=cad::prefix("板",&fixture_pack).unwrap();let fragmented=Fragments(original.clone());let composed=cad::CadBrepCarrierView::new(&fixture_prefix,&fragmented).unwrap();
 let mut bytes=vec![0;composed.byte_len()];let mut at=0;while at<bytes.len(){let end=(at+31).min(bytes.len());assert_eq!(composed.read_bytes(at,&mut bytes[at..end]),end-at);at=end;}
 assert_eq!(carrier::parse_source_carrier(&bytes).unwrap().pack,original.as_slice());
 println!("{}",bytes.iter().map(|b|format!("{b:02x}")).collect::<String>());
}
'''
generated=ticket/'🗑️generated';generated.mkdir(exist_ok=True)
with TemporaryDirectory(prefix='cad-carrier-',dir=generated) as folder:
 p=Path(folder);(p/'test.rs').write_text(source)
 subprocess.run(['rustc','--edition=2024','-Awarnings',str(p/'test.rs'),'-o',str(p/'test')],check=True)
 paths=[root/'✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/🖼️assets/🧊️solid/🎒️.pack.semio', root/'✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/🧪️tests/🧫️fixtures/🧊️mutate-semio-brep/🎒️.pack.semio']
 for fixture_path in paths:
  lines=subprocess.check_output([str((p/'test').resolve()),str(fixture_path)],text=True).splitlines()
  result=bytes.fromhex(lines[0]);actual=bytes.fromhex(lines[1]);claim=fixture['sourceId'].encode();pack=bytes(fixture['pack'])
  expected=b'SBRP\x01'+bytes([1,2])+struct.pack('<HI',len(claim),len(pack))+claim+pack
  assert result==expected==bytes(fixture['carrier'])
  original=fixture_path.read_bytes(); expected_native=b'SBRP\x01'+bytes([1,2])+struct.pack('<HI',len(claim),len(original))+claim+original
  assert actual==expected_native
  print(f'Real neutral decoder and Python struct preserved {len(original)} native fixture bytes')
