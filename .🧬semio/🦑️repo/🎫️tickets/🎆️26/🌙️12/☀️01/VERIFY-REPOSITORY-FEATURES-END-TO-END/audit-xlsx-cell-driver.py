"""🧪 Exercise actual cell driver and prepaid birth with shaped original issuer."""
from pathlib import Path
import runpy,subprocess,shutil,tempfile
ticket=Path(__file__).parent
extract_only=bool(__import__("os").environ.get("REFERENCE_HARNESS_EXTRACT_ONLY"))
__import__("os").environ["REFERENCE_HARNESS_EXTRACT_ONLY"]="1"
prior=runpy.run_path(str(ticket/"audit-xlsx-cell-birth.py"))
__import__("os").environ.pop("REFERENCE_HARNESS_EXTRACT_ONLY")
text=prior["text"]
base=prior["base"]
driver=next(base.rglob("🧮️reference-work/cell-driver.rs")).read_text();driver=driver[driver.index("type Control="):]
driver="pub mod driver {use super::*;use super::birth::{CellFutureCandidate,CellRevisionFuture};use crate::{WorksheetRevisionStep,InsertionRevisionReceipt as WorksheetRevisionReceipt};"+driver+"}"
helper=prior["source_helper"];assert text.count(helper)==1;text=text.replace(helper,driver+helper)
text=text.replace("struct SingletonDestination{sheet_data:usize","struct SingletonDestination{binding:OriginalSourceBinding,sheet_data:usize")
text=text.replace("SingletonDestination{sheet_data:1","SingletonDestination{binding:OriginalSourceBinding(9),sheet_data:1")
law=r"""
fn cell_driver_law<'a>(proof:&'a InsertionRevisionOutput,witness:&'a SingletonDestination,preview:&'a NumericPreview,owner:&'a Arc<XlsxSnapshot>,addresses:&'a InverseAddressCheck,authored:&'a ProvedArrayInverse,owners:&'a ArrayAnchorInverseOwners,live:&Arc<AtomicBool>){
 use cell_revision::driver::CellRevisionDriver as D;
 for mode in 0..10{
  live.store(true,Ordering::Relaxed);let mut input=None;assert!(cell_revision::CellRevisionInput::receive(proof,witness,preview,owner,addresses,authored,owners,7,[8;32],&mut input,&mut cx(usize::MAX,0,0,false)).unwrap());
  let control=Arc::new(Mutex::new(RevisionPollTurn::default()));let control_ptr=Arc::as_ptr(&control);let mut owned=Some(Arc::clone(&control));let mut alias=Some(Arc::clone(&control));let mut birth=cell_revision::birth::CellRevisionBirth::default();
  assert!(birth.allocate(&input,&owned,&mut cx(usize::MAX,usize::MAX,0,false)).unwrap());assert!(birth.publish(&mut input,&mut owned,&mut cx(usize::MAX,0,0,false)).unwrap());let mut candidate=None;assert!(birth.take_output(&mut candidate,&mut cx(usize::MAX,0,0,false)).unwrap());
  let mut driver=None;let mut receive=cx(usize::MAX,0,0,false);receive.reject_post=mode==3;let admitted=D::receive(&mut candidate,&mut alias,&mut driver,&mut receive);
  if mode==3{assert!(admitted.is_err());let mut retry=cx(usize::MAX,0,0,true);retry.reject_post=true;assert!(driver.as_mut().unwrap().recover_metadata_for_close(&None,&None,&mut retry).is_err());assert!(driver.as_ref().unwrap().needs_metadata_recovery());assert!(driver.as_mut().unwrap().recover_metadata_for_close(&None,&None,&mut cx(usize::MAX,0,0,true)).unwrap())}else{assert!(admitted.unwrap())}
  let mut result=None;let mut injected=false;
  for n in 0..20000{
   let d=driver.as_mut().unwrap();if mode==2&&n==8{live.store(false,Ordering::Relaxed)}
   if (mode==1||mode==6)&&n==8&&!d.is_closing(){let mut turn=cx(usize::MAX,0,0,true);turn.reject_post=mode==6;let close=d.begin_close(&mut turn);if mode==6{assert!(close.is_err());assert!(d.recover_metadata_for_close(&result,&None,&mut cx(usize::MAX,0,0,true)).unwrap());}else{assert!(close.unwrap())}}
   let retiring=d.is_closing();let demand=d.demand().unwrap();let mut turn=cx(demand.copy_bytes,demand.capacity_bytes,demand.release_bytes,retiring);
   if !injected&&((mode==4&&!d.is_poll_armed()&&n==0)||(mode==5&&d.is_poll_armed())||(mode==7&&d.result_pending())){turn.reject_post=true;injected=true}
   let step=if retiring{d.close_step(&mut result,&mut turn)}else{d.step(&mut result,&mut turn)};
   if step.is_err(){
    if mode==5&&d.unsettled_receipt().is_some(){let mut retry=cx(usize::MAX,0,0,true);retry.reject_post=true;assert!(d.recover_poll_for_close(&mut retry).is_err());assert!(d.recover_poll_for_close(&mut cx(usize::MAX,0,0,true)).unwrap())}
    else{assert!(d.recover_metadata_for_close(&result,&None,&mut cx(usize::MAX,0,0,true)).unwrap())}
    if result.is_some(){break}continue
   }
   assert!(turn.work_charged<=1);match step.unwrap(){WorksheetRevisionStep::CloseRequired=>{assert!(d.begin_close(&mut cx(usize::MAX,0,0,true)).unwrap())},WorksheetRevisionStep::Complete=>break,_=>{}}
  }
  assert!(result.is_some(),"mode {mode} did not return");
  if mode==0||mode>=8{assert_eq!(result.as_ref().unwrap().proof().authenticate(&cx(usize::MAX,0,0,false)).unwrap().0.revision(),"CELL_EXPECTED")}else{assert!(result.as_ref().unwrap().proof().authenticate(&cx(usize::MAX,0,0,false)).is_err())}
  let d=driver.as_mut().unwrap();let demand=d.future_close_demand();let mut short=cx(usize::MAX,0,demand.release_bytes-1,true);assert!(!d.close_future(&result,&mut short).unwrap());
  let mut closing=cx(usize::MAX,0,demand.release_bytes,true);closing.reject_post=mode==8;let closed=d.close_future(&result,&mut closing);
  if mode==8{assert!(closed.is_err());assert!(d.recover_metadata_for_close(&result,&None,&mut cx(usize::MAX,0,0,true)).unwrap())}else{assert!(closed.unwrap())}
  let mut alias=None;let mut handing=cx(usize::MAX,0,0,true);handing.reject_post=mode==9;let handed=d.take_control(&mut alias,&mut handing);
  if mode==9{assert!(handed.is_err());assert!(d.recover_metadata_for_close(&result,&alias,&mut cx(usize::MAX,0,0,true)).unwrap())}else{assert!(handed.unwrap())}
  assert_eq!(Arc::as_ptr(alias.as_ref().unwrap()),control_ptr);assert!(D::retire(&mut driver,&mut cx(usize::MAX,0,0,true)).unwrap());
  let mut cell=None;let mut original=None;assert!(cell_revision::CellRevisionTurnOutput::split(&mut result,&mut cell,&mut original,&mut cx(usize::MAX,0,0,true)).unwrap());assert_eq!(Arc::as_ptr(original.as_ref().unwrap()),control_ptr);assert!(cell_revision::CellRevisionOutput::close(&mut cell,&mut cx(usize::MAX,0,0,true)).unwrap());drop(alias);drop(original);drop(control);live.store(true,Ordering::Relaxed);
 }
}
""".replace("CELL_EXPECTED",prior["prior"]["expected"])
needle="fn run_case(mode:u8){";assert text.count(needle)==1;text=text.replace(needle,law+needle)
needle="cell_birth_law(proof,&witness,&preview,&owner,&addresses,&authored,&owners);";assert text.count(needle)==1;text=text.replace(needle,needle+"cell_driver_law(proof,&witness,&preview,&owner,&addresses,&authored,&owners,&live);")
if not extract_only:
 with tempfile.TemporaryDirectory(prefix="cell-driver-",dir=ticket/"🗑️generated") as d:
  d=Path(d);src=d/"law.rs";exe=d/"law";src.write_text(text);subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(src),"-o",str(exe)],check=True,timeout=60);subprocess.run([str(exe)],check=True,timeout=30)
 print("actual paid cell driver: one-unit success, cancellation, stale source and refusal recovery passed")
