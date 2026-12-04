"""🧪 Exercise actual prepaid cell-future birth against a shaped original issuer."""
from pathlib import Path
import runpy,subprocess,shutil,tempfile
ticket=Path(__file__).parent
prior=runpy.run_path(str(ticket/"audit-xlsx-cell-revision.py"))
base=prior["prior"]["repo"]
birth=next(base.rglob("🧮️reference-work/cell-birth.rs")).read_text();birth=birth[birth.index("/// 🧷 A sealed future"):]
birth="pub mod birth {use super::*;use std::alloc::Layout;"+birth+"}"
source=prior["source"];assert source.endswith("}");source=source[:-1]+birth+"}"
text=prior["text"];old=prior["source"];assert old in text;text=text.replace(old,source)
helper=r"""
fn cell_birth_law<'a>(proof:&'a InsertionRevisionOutput,witness:&'a SingletonDestination,preview:&'a NumericPreview,owner:&'a Arc<XlsxSnapshot>,addresses:&'a InverseAddressCheck,authored:&'a ProvedArrayInverse,owners:&'a ArrayAnchorInverseOwners){
 for mode in 0..6{
  let mut input=None;assert!(cell_revision::CellRevisionInput::receive(proof,witness,preview,owner,addresses,authored,owners,7,[8;32],&mut input,&mut cx(usize::MAX,0,0,false)).unwrap());
  let control=Arc::new(Mutex::new(RevisionPollTurn::default()));let mut source=Some(Arc::clone(&control));let mut birth=cell_revision::birth::CellRevisionBirth::default();
  let demand=cell_revision::birth::CellRevisionBirth::allocation_demand();let mut short=cx(demand.copy_bytes,demand.capacity_bytes-1,0,false);assert!(!birth.allocate(&input,&source,&mut short).unwrap());assert_eq!(short.work_charged,0);
  let mut allocating=cx(usize::MAX,usize::MAX,0,false);allocating.reject_post=mode==3;let allocated=birth.allocate(&input,&source,&mut allocating);
  if mode==3{assert!(allocated.is_err());assert!(birth.is_vacant());assert!(birth.recover_for_close(&mut None,&mut cx(usize::MAX,0,0,true)).unwrap());assert!(birth.cancel(&mut cx(usize::MAX,0,usize::MAX,true)).unwrap());cell_revision::CellRevisionInput::close(&mut input,&mut cx(usize::MAX,0,0,true)).unwrap();continue}
  assert!(allocated.unwrap());assert!(birth.is_vacant());
  if mode==0||mode==1{let d=birth.cancel_demand().unwrap();let mut short=cx(usize::MAX,0,d.release_bytes-1,true);assert!(!birth.cancel(&mut short).unwrap());assert!(birth.cancel(&mut cx(usize::MAX,0,d.release_bytes,true)).unwrap());cell_revision::CellRevisionInput::close(&mut input,&mut cx(usize::MAX,0,0,true)).unwrap();continue}
  let mut publishing=cx(usize::MAX,0,0,false);publishing.reject_post=mode==4;let published=birth.publish(&mut input,&mut source,&mut publishing);
  if mode==4{assert!(published.is_err());assert!(birth.is_published());assert!(birth.recover_for_close(&mut None,&mut cx(usize::MAX,0,0,true)).unwrap())}else{assert!(published.unwrap())}
  assert!(input.is_none()&&source.is_none());let mut candidate=None;let mut taking=cx(usize::MAX,0,0,mode==4);taking.reject_post=mode==5;let taken=birth.take_output(&mut candidate,&mut taking);
  if mode==5{assert!(taken.is_err());assert!(candidate.is_some());assert!(birth.recover_for_close(&mut candidate,&mut cx(usize::MAX,0,0,true)).unwrap())}else{assert!(taken.unwrap())}
  let mut future=cell_revision::test_take_candidate(&mut candidate);let mut poll=Context::from_waker(Waker::noop());let mut out=None;
  for _ in 0..20000{
   {let mut t=control.lock().unwrap();t.funded=true;t.copy_bytes=usize::MAX;t.capacity_bytes=usize::MAX;t.release_bytes=usize::MAX;t.cancel=mode>=4;}
   if let Poll::Ready(value)=future.as_mut().poll(&mut poll){out=Some(value);break}
  }
  drop(future);let returned=out.expect("cell future returned");assert!(Arc::ptr_eq(&returned.control,&control));let mut result=Some(returned.proof);assert!(cell_revision::CellRevisionOutput::close(&mut result,&mut cx(usize::MAX,0,0,true)).unwrap());
 }
}
"""
# Fixture-only extraction of the candidate; production hands this to its funded driver.
source_helper="pub(super) fn test_take_candidate<'a>(slot:&mut Option<birth::CellFutureCandidate<'a>>)->birth::CellRevisionFuture<'a>{let mut candidate=slot.take().unwrap();candidate.future.take().unwrap()} "
needle=source;assert text.count(needle)==1;text=text.replace(needle,source[:-1]+source_helper+"}")
needle="fn run_case(mode:u8){";assert text.count(needle)==1;text=text.replace(needle,helper+needle)
needle="let mut input=None;let mut short=cx(0,0,0,false);";assert text.count(needle)==1;text=text.replace(needle,"cell_birth_law(proof,&witness,&preview,&owner,&addresses,&authored,&owners);"+needle)
if not __import__("os").environ.get("REFERENCE_HARNESS_EXTRACT_ONLY"):
    with tempfile.TemporaryDirectory(prefix="cell-birth-",dir=ticket/"🗑️generated") as d:
     d=Path(d);src=d/"law.rs";exe=d/"law";src.write_text(text);subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(src),"-o",str(exe)],check=True,timeout=60);subprocess.run([str(exe)],check=True,timeout=20)
    print("actual paid future birth: denial, vacant cancellation, moved-control and refused-receipt recovery passed")
