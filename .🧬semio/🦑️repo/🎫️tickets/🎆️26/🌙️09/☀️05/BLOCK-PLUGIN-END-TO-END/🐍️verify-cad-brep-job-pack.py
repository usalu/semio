"""🧪️ Compile the real Pack-work and CAD job with simulated writer and Source owners."""
from pathlib import Path
from tempfile import TemporaryDirectory
import json,runpy,struct,subprocess,sys
root=Path.cwd();ticket=Path(__file__).parent
base=runpy.run_path(str(ticket/'🐍️verify-cad-brep-job.py'));source=base['source'];cad=base['cad'];sel=base['sel']
source='extern crate self as semio_s_artifact_cad_cad_io; extern crate self as semio_s_artifact_stdio_semio_brep;\n'+source
source=source.replace('pub struct RetirementDemand {pub copy_bytes:usize,pub capacity_bytes:usize,pub depth:usize}', 'pub struct RetirementDemand {pub copy_bytes:usize,pub capacity_bytes:usize,pub release_bytes:usize,pub depth:usize}')
source=source.replace('pub struct RetainedCloneProgress{pub copied_items:usize,pub copied_bytes:usize,pub retained_capacity_bytes:usize}', 'pub struct RetainedCloneProgress{pub copied_items:usize,pub copied_bytes:usize,pub retained_capacity_bytes:usize,pub released_bytes:usize}')
source=source.replace('fn original_source_parent(&self)', 'fn retained_progress(&self)->RetainedCloneProgress{Default::default()}fn original_source_parent(&self)')
source=source.replace('pub struct SemioModelSnapshot{pub elements:Vec<Element>}', 'pub struct SemioModelSnapshot{pub elements:Vec<Element>}pub struct SemioBrepSnapshot{pub bytes:Vec<u8>}')
source=source.replace('pub struct CadSnapshot{pub branch:Branch}pub struct Branch', 'pub struct CadSnapshot{pub branch:Branch,pub breps:Vec<Child>}pub struct Child{pub child_id:String}pub struct Branch')
source=source.replace('pub struct ChildContentView{pub bytes:Vec<u8>,pub model:schema::snapshot::SemioModelSnapshot,pub revision:std::cell::Cell<[u8;32]>}', 'pub struct ChildContentView{pub root:Option<std::sync::Arc<()>>,pub bytes:Vec<u8>,pub model:schema::snapshot::SemioModelSnapshot,pub brep:schema::snapshot::SemioBrepSnapshot,pub revision:std::cell::Cell<[u8;32]>}')
source=source.replace("pub fn typed_read<T:'static>(&self,_:&str,_:&str)->Result<&T,Fault>{(&self.model as &dyn std::any::Any).downcast_ref().ok_or(Fault(\"bad\"))}", "pub fn typed_read<T:'static>(&self,slot:&str,_:&str)->Result<&T,Fault>{let value:&dyn std::any::Any=if slot==\"breps\"{&self.brep}else{&self.model};value.downcast_ref().ok_or(Fault(\"bad\"))}")
source=source.replace('ChildContentView{bytes:bytes.to_vec(),model:model(),revision:std::cell::Cell::new([1;32])}', 'ChildContentView{root:Some(std::sync::Arc::new(())),bytes:bytes.to_vec(),model:model(),brep:schema::snapshot::SemioBrepSnapshot{bytes:bytes.to_vec()},revision:std::cell::Cell::new([1;32])}')
source=source.replace('snapshot::CadSnapshot{branch:snapshot::Branch{child_id:"model-a".into()}}','snapshot::CadSnapshot{branch:snapshot::Branch{child_id:"model-a".into()},breps:vec![snapshot::Child{child_id:"板".into()}]}')
needle='pub mod os_store{pub mod serialization{';assert needle in source
extra=r"""
pub enum RetainedCloneStep{Complete(RetainedCloneProgress)}pub struct RetainedWorkOutcome<T>{pub result:Result<T,ValueError>,pub work:u64}
pub fn close_original_retained_step(_: &mut StepContext<'_>,_:RetirementDemand,f:impl FnOnce(())->RetainedWorkOutcome<RetainedCloneStep>)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{let outcome=f(()).result?;let RetainedCloneStep::Complete(progress)=outcome;Ok(InteractiveJobCloseStep::Complete{progress})}
"""
source=source.replace(needle,extra+needle)
needle='#[derive(Debug)]pub struct OriginalSnapshotPackOutput{pub bytes:Vec<u8>}';assert needle in source
writer=r"""
pub trait ArtifactStoreSnapshot{fn native_pack_source(&self)->Option<View<'_>>;}pub struct View<'a>{bytes:&'a[u8]}impl ArtifactStoreSnapshot for crate::schema::snapshot::SemioBrepSnapshot{fn native_pack_source(&self)->Option<View<'_>>{Some(View{bytes:&self.bytes})}}
pub struct OriginalSnapshotPackExport{bytes:Vec<u8>,ready:bool,empty:bool}impl OriginalSnapshotPackExport{
 pub fn capture_demands()->crate::RetirementDemand{Default::default()}pub fn take_demands()->crate::RetirementDemand{Default::default()}pub fn boxed_release_demands()->crate::RetirementDemand{Default::default()}
 pub fn admit(view:View<'_>,_:u64,_:usize,_:&mut crate::StepContext<'_>,out:&mut Option<Box<Self>>)->Result<bool,crate::OriginalTurnFailure>{*out=Some(Box::new(Self{bytes:view.bytes.to_vec(),ready:false,empty:false}));Ok(true)}
 pub fn ready(&self)->bool{self.ready}pub fn terminal_is_empty(&self)->bool{self.empty}pub fn advance_demands(&self)->Result<crate::RetirementDemand,crate::ValueError>{Ok(Default::default())}pub fn close_demands(&self)->Result<crate::RetirementDemand,crate::ValueError>{Ok(Default::default())}
 pub fn advance(&mut self,_:View<'_>,_:u64,_:&mut crate::StepContext<'_>)->Result<bool,crate::OriginalTurnFailure>{self.ready=true;Ok(true)}pub fn take(&mut self,_:&mut crate::StepContext<'_>,out:&mut Option<OriginalSnapshotPackOutput>)->Result<bool,crate::OriginalTurnFailure>{*out=Some(OriginalSnapshotPackOutput{bytes:self.bytes.clone()});self.empty=true;Ok(true)}pub fn close(&mut self,_:&mut crate::StepContext<'_>)->Result<bool,crate::OriginalTurnFailure>{self.empty=true;Ok(true)}
}
"""
source=source.replace(needle,writer+needle)
start=source.index('mod cad {');end=source.index('\nfn ctx(',start);source=source[:start]+f'#[path = {json.dumps(str(sel),ensure_ascii=False)}] pub mod brep_selection;\n#[path = {json.dumps(str(cad/"🦀️.rs"),ensure_ascii=False)}] mod cad;\n'+source[end:]
start=source.index(' let mut cx=ctx(1);let mut staging=');end=source.index(' let mut cx=ctx(1);let mut job=',start);source=source[:start]+source[end:]
needle=' let mut pages=prepared::OriginalDownloadPages::new("x","text/plain",||Fault("size"),||Fault("memory"));'
check=r"""
 let mut cx=ctx(1);let parent=snapshot::CadSnapshot{branch:snapshot::Branch{child_id:"model-a".into()},breps:vec![snapshot::Child{child_id:"板".into()},snapshot::Child{child_id:"板".into()}]};let children=children_for(&original);let id=String::from("板");let mut pack=cad::CadBrepPackWork::default();let mut out=None;assert!(!pack.advance(&parent,&children,&id,carrier::MAX_SOURCE_PACK_BYTES,&mut cx,&mut out).unwrap());cx.fail_receipt=true;let failure=pack.advance(&parent,&children,&id,carrier::MAX_SOURCE_PACK_BYTES,&mut cx,&mut out).unwrap_err();assert_eq!(failure.effects.copied_items,1);assert!(failure.receipt_refusal.is_some());assert!(matches!(failure.primary,OriginalTurnPrimary::Fault(Fault("cad.export.brep-child-not-owned"))));assert!(out.is_none());cx.fail_receipt=false;while !pack.terminal_is_empty(){pack.close(&mut cx).unwrap();}
"""
assert needle in source;source=source.replace(needle,check+needle,1)
generated=ticket/'🗑️generated';generated.mkdir(exist_ok=True)
with TemporaryDirectory(prefix='cad-job-pack-',dir=generated) as d:
 p=Path(d);(p/'derive.rs').write_text('extern crate proc_macro; use proc_macro::TokenStream; #[proc_macro_derive(RetireOwned)] pub fn derive(_:TokenStream)->TokenStream{TokenStream::new()}');ext='.dll' if sys.platform=='win32' else '.dylib' if sys.platform=='darwin' else '.so';lib=p/('libretire_stub'+ext)
 subprocess.run(['rustc','--crate-name','retire_stub','--crate-type','proc-macro',str(p/'derive.rs'),'-o',str(lib)],check=True);(p/'test.rs').write_text(source);exe=p/'test';subprocess.run(['rustc','--edition=2024','-Awarnings','--extern',f'retire_stub={lib}',str(p/'test.rs'),'-o',str(exe)],check=True)
 fixture=json.loads((ticket/'🔣️cad-brep-download.json').read_text())[-1];sample=root/fixture['pack'];original=sample.read_bytes();lines=subprocess.check_output([str(exe.resolve()),str(sample)],text=True).splitlines();output=bytes.fromhex(next(x[4:] for x in lines if x.startswith('JOB:')));claim='板'.encode();expected=b'SBRP\x01'+bytes([1,2])+struct.pack('<HI',len(claim),len(original))+claim+original
 assert output==expected
 print(next(x for x in lines if x.startswith('JOBTURNS:')))
 print(f'PASS live CAD selection, Pack-work, staging and job with {len(original)} Pack bytes; model/writer/Source are simulated')
