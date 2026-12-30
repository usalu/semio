"""🧪️ Compile live staging with real carrier/download code and simulated Pack/Source owners."""
from pathlib import Path
from tempfile import TemporaryDirectory
import json,runpy,struct,subprocess,sys
root=Path.cwd();ticket=Path(__file__).parent
base=runpy.run_path(str(ticket/'🐍️verify-cad-brep-download.py'));source=base['source'];cad=base['cad']
source='extern crate self as semio_s_artifact_cad_cad_model;\n'+source
source=source.replace('fn charge_work_unit(&mut self)->bool{!self.deny}', 'fn charge_work_unit(&mut self)->bool{!self.deny}fn charge_retirement_retained_item(&mut self,_:usize,_:usize,_:usize)->Result<bool,OriginalTurnFailure>{Ok(!self.deny)}')
needle='pub mod os_store{pub mod serialization{';assert needle in source
source=source.replace(needle,'pub mod snapshot{pub struct CadSnapshot;}pub struct ChildContentView{pub bytes:Vec<u8>}\n'+needle)
needle=f'#[path = {json.dumps(str(cad/"📤️download.rs"),ensure_ascii=False)}] pub mod download; }}';assert needle in source
insert=f'#[path = {json.dumps(str(cad/"📤️download.rs"),ensure_ascii=False)}] pub mod download; #[path = {json.dumps(str(cad/"📦️staging.rs"),ensure_ascii=False)}] pub mod staging;'+r"""
 #[derive(Default)]pub struct CadBrepPackWork{done:bool}
 impl CadBrepPackWork{
  pub fn advance_demand(&self)->Result<crate::RetirementDemand,crate::ValueError>{Ok(Default::default())}
  pub fn advance(&mut self,_:&crate::snapshot::CadSnapshot,c:&crate::ChildContentView,_:&str,_:usize,cx:&mut crate::StepContext<'_>,out:&mut Option<crate::os_store::serialization::OriginalSnapshotPackOutput>)->Result<bool,crate::OriginalTurnFailure>{if cx.deny{return Ok(false)}*out=Some(crate::os_store::serialization::OriginalSnapshotPackOutput{bytes:c.bytes.clone()});self.done=true;Ok(true)}
  pub fn close_demand(&self)->Result<crate::RetirementDemand,crate::ValueError>{Ok(Default::default())}pub fn terminal_is_empty(&self)->bool{!self.done}
  pub fn close(&mut self,_:&mut crate::StepContext<'_>)->Result<crate::InteractiveJobCloseStep,crate::OriginalTurnFailure>{self.done=false;Ok(crate::InteractiveJobCloseStep::Complete{progress:Default::default()})}
 }
}"""
source=source.replace(needle,insert)
needle=' let mut pages=prepared::OriginalDownloadPages::new("x","text/plain",||Fault("size"),||Fault("memory"));';assert needle in source
insertion=r"""
 let mut cx=ctx(1);let mut staging=cad::staging::CadBrepStaging::new(&cx);let mut q=Some(ArtifactOutputChunks::new(original.len()+100));cx.deny=true;assert!(!staging.receive(&mut q,&mut cx).unwrap());assert!(q.is_some());cx.deny=false;assert!(staging.receive(&mut q,&mut cx).unwrap());assert!(q.is_none());let model=snapshot::CadSnapshot;let children=ChildContentView{bytes:original.clone()};let selected=String::from("板");let changed=String::from("wrong");let mut download=None;
 cx.deny=true;assert!(!staging.advance(&model,&children,&selected,&mut download,&mut cx).unwrap());cx.deny=false;assert!(!staging.advance(&model,&children,&selected,&mut download,&mut cx).unwrap());assert!(staging.advance(&model,&children,&changed,&mut download,&mut cx).is_err());
 for _ in 0..10{if staging.advance(&model,&children,&selected,&mut download,&mut cx).unwrap(){break}}let mut owner=download.unwrap();assert!(staging.deliver_queue(&mut owner,&mut cx).unwrap());let mut output=None;for _ in 0..10000{if let Some(done)=owner.advance(&mut cx).unwrap(){output=Some(done);break}}let bytes=output.unwrap().chunks.inner.borrow().0.concat();println!("STAGE:{}",bytes.iter().map(|b|format!("{b:02x}")).collect::<String>());retire(&mut owner,&mut cx);staging.begin_close();for _ in 0..20{let step=staging.close(&mut cx).unwrap();if let InteractiveJobCloseStep::Complete{..}=step{assert!(staging.terminal_is_empty());break}}assert!(staging.terminal_is_empty());
 let mut stopped=cad::staging::CadBrepStaging::new(&cx);let mut q=Some(ArtifactOutputChunks::new(original.len()+100));assert!(stopped.receive(&mut q,&mut cx).unwrap());let mut none=None;assert!(!stopped.advance(&model,&children,&selected,&mut none,&mut cx).unwrap());cx.cancel=true;assert!(!stopped.advance(&model,&children,&selected,&mut none,&mut cx).unwrap());stopped.begin_close();assert!(stopped.close(&mut ctx(2)).is_err());cx.cancel=false;for _ in 0..20{if let InteractiveJobCloseStep::Complete{..}=stopped.close(&mut cx).unwrap(){break}}assert!(stopped.terminal_is_empty());
 for turns in 1..=5 {let mut cx=ctx(1);let mut work=cad::staging::CadBrepStaging::new(&cx);let mut q=Some(ArtifactOutputChunks::new(original.len()+100));assert!(work.receive(&mut q,&mut cx).unwrap());let mut d=None;for _ in 0..turns{work.advance(&model,&children,&selected,&mut d,&mut cx).unwrap();}cx.cancel=true;work.begin_close();for _ in 0..30{if let InteractiveJobCloseStep::Complete{..}=work.close(&mut cx).unwrap(){assert!(work.terminal_is_empty());break}}assert!(work.terminal_is_empty());if let Some(mut d)=d{retire(&mut d,&mut cx);}}
 let mut cx=ctx(1);let mut work=cad::staging::CadBrepStaging::new(&cx);let mut q=Some(ArtifactOutputChunks::new(original.len()+100));assert!(work.receive(&mut q,&mut cx).unwrap());let mut d=None;assert!(!work.advance(&model,&children,&selected,&mut d,&mut cx).unwrap());assert!(!work.advance(&model,&children,&selected,&mut d,&mut cx).unwrap());cx.fail_receipt=true;assert!(work.advance(&model,&children,&selected,&mut d,&mut cx).is_err());assert!(!work.terminal_is_empty());cx.fail_receipt=false;work.begin_close();for _ in 0..30{if let InteractiveJobCloseStep::Complete{..}=work.close(&mut cx).unwrap(){break}}assert!(work.terminal_is_empty());
"""
source=source.replace(needle,insertion+needle,1)
generated=ticket/'🗑️generated';generated.mkdir(exist_ok=True)
with TemporaryDirectory(prefix='cad-staging-',dir=generated) as d:
 p=Path(d);(p/'derive.rs').write_text('extern crate proc_macro; use proc_macro::TokenStream; #[proc_macro_derive(RetireOwned)] pub fn derive(_:TokenStream)->TokenStream{TokenStream::new()}')
 ext='.dll' if sys.platform=='win32' else '.dylib' if sys.platform=='darwin' else '.so';lib=p/('libretire_stub'+ext)
 subprocess.run(['rustc','--crate-name','retire_stub','--crate-type','proc-macro',str(p/'derive.rs'),'-o',str(lib)],check=True)
 (p/'test.rs').write_text(source);exe=p/'test';subprocess.run(['rustc','--edition=2024','-Awarnings','--extern',f'retire_stub={lib}',str(p/'test.rs'),'-o',str(exe)],check=True)
 fixture=json.loads((ticket/'🔣️cad-brep-download.json').read_text())[-1];sample=root/fixture['pack'];original=sample.read_bytes();lines=subprocess.check_output([str(exe.resolve()),str(sample)],text=True).splitlines();staged=bytes.fromhex(next(x[6:] for x in lines if x.startswith('STAGE:')));claim='板'.encode();expected=b'SBRP\x01'+bytes([1,2])+struct.pack('<HI',len(claim),len(original))+claim+original
 assert staged==expected
 print(f'PASS staged {len(original)} Pack bytes; independent envelope, denial, stale ID, cancellation, wrong Source and close (simulated Pack/Source)')
