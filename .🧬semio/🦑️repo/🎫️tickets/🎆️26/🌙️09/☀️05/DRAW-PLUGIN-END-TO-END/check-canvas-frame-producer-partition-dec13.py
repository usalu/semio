from pathlib import Path
from zipfile import ZipFile
import sqlite3,subprocess,sys

ticket=Path(__file__).resolve().parent;out=ticket/'🗑️generated';source=(ticket/'canvas-frame-producer-partition-dec13.rs').read_text()
with ZipFile(out/'wgpu-canvas-frame-host-partition-dec13.zip') as archive:
    full=archive.read(next(n for n in archive.namelist() if n.endswith('📄️retained-document-consumer/🦀️.rs'))).decode()
assert full.endswith(source) and 'native_decoder: CanvasFrameDecoderOwner' in full and 'return self.native_decoder.close_original_step(cx)' in full
with sqlite3.connect(':memory:') as db:
    for total in range(10):
        for quote in range(total+1):
            for favor in (0,1):
                frame,producer=db.execute('select max(?, (? / 2) + (? * (? % 2))), ? - max(?, (? / 2) + (? * (? % 2)))',(quote,total,favor,total,total,quote,total,favor,total)).fetchone()
                assert frame>=quote and frame+producer==total
rust='''use semio_framework_job::{Generation,OperationId,OriginalJobFixtureCaller,RetainedCloneGrant,RetainedCloneProgress,receive_original_retained_work};
use semio_framework_value::{ValueError,RetainedCloneStep,RetainedWorkOutcome};
''' + source + '''
const STOCK:RetainedCloneGrant=RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<26,maximum_capacity_bytes:1<<26,maximum_release_bytes:1<<26,maximum_depth:128};
#[test] fn partition_never_double_spends_and_denied_quote_does_not_run(){
 for total in 0..10 {for quote in 0..=total {for favor in [false,true] {let grant=RetainedCloneGrant{maximum_items:total,maximum_copy_bytes:total,maximum_capacity_bytes:total,maximum_release_bytes:total,maximum_depth:8};let required=RetainedCloneGrant{maximum_items:quote,maximum_copy_bytes:quote,maximum_capacity_bytes:quote,maximum_release_bytes:quote,maximum_depth:4};let(frame,producer)=partition_canvas_frame_grant(grant,required,favor).unwrap();assert_eq!(frame.maximum_items+producer.maximum_items,total);assert_eq!(frame.maximum_copy_bytes+producer.maximum_copy_bytes,total);assert_eq!(frame.maximum_capacity_bytes+producer.maximum_capacity_bytes,total);assert_eq!(frame.maximum_release_bytes+producer.maximum_release_bytes,total);assert!(frame.maximum_items>=quote);assert_eq!((frame.maximum_depth,producer.maximum_depth),(8,8));}}}
 let mut job=OriginalJobFixtureCaller::admit(OperationId(91),Generation(9),STOCK,||Some(0),u64::MAX,1<<22);
 job.turn(STOCK,|cx|{let before=cx.retained_progress();let mut result=None;let mut error=None;let outcome=run_partitioned_canvas_frame(cx,RetainedCloneGrant::default(),false,&mut result,&mut error,|producer,frame|{assert!(producer.charge_retained_item(9,0,0).unwrap());RetainedCloneProgress{copied_items:1,copied_bytes:frame.maximum_copy_bytes,..Default::default()}})?;assert_eq!(outcome,CanvasPartitionedFrameTurn::Complete);assert!(error.is_none());cx.consume_retained(result.take().unwrap())?;let after=cx.retained_progress();assert!(after.copied_bytes-before.copied_bytes<=STOCK.maximum_copy_bytes);Ok(())}).unwrap();
 job.turn(STOCK,|cx|{let mut result=None::<()>;let mut error=None;let impossible=RetainedCloneGrant{maximum_items:STOCK.maximum_items+1,..Default::default()};let before=cx.retained_progress();let outcome=run_partitioned_canvas_frame(cx,impossible,false,&mut result,&mut error,|_,_|panic!("unfunded turn ran"))?;assert_eq!(outcome,CanvasPartitionedFrameTurn::Pending);assert_eq!(cx.retained_progress(),before);assert!(result.is_none()&&error.is_none());Ok(())}).unwrap();job.retire(STOCK);
}
#[test] fn decoder_refusals_and_failure_retire_under_original_turn(){let mut job=OriginalJobFixtureCaller::admit(OperationId(92),Generation(9),STOCK,||Some(0),u64::MAX,1<<22);let mut owner=CanvasFrameDecoderOwner::default();
 job.turn(STOCK,|cx|{let(result,work)=cx.with_original_effect(STOCK,|_,effect|owner.admit_original(effect))?.unwrap();receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(result?.unwrap())),work})?;Ok(())}).unwrap();
 let(_,scope,receipt,inner,outer,producer)=owner.turn_parts_mut().unwrap();*scope=Some(ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue,"x".repeat(3000)));*receipt=Some(ValueError::invariant("receipt"));*inner=Some(ValueError::invariant("inner").into());*outer=Some(ValueError::invariant("outer").into());*producer=Some(ValueError::invariant("producer").into());*owner.frame_receipt_slot_mut()=Some(ValueError::invariant("frame receipt"));assert!(owner.turn_parts_mut().is_none());assert!(!owner.terminal_is_empty());
 for _ in 0..10000 {if owner.terminal_is_empty(){break}job.turn(STOCK,|cx|cx.with_original_retirement(|cx|{owner.close_original_step(cx)?;Ok(())})).unwrap()}assert!(owner.terminal_is_empty());drop(owner);job.retire(STOCK);}
#[test] fn output_survives_nested_failure_and_failure_is_retired(){let mut job=OriginalJobFixtureCaller::admit(OperationId(93),Generation(9),STOCK,||Some(0),u64::MAX,1<<22);let mut owner=CanvasFrameDecoderOwner::default();
 job.turn(STOCK,|cx|{assert!(owner.admit_on_step(cx)?);let (_,_,_,_,failure,_)=owner.turn_parts_mut().unwrap();let mut result=None;let outcome=run_partitioned_canvas_frame_into(cx,RetainedCloneGrant::default(),false,&mut result,failure,|_,_,slot|{*slot=Some(37u8);Err(ValueError::invariant("failed after frame").into())})?;assert_eq!(outcome,CanvasPartitionedFrameTurn::Fault);assert_eq!(result,Some(37));assert!(failure.is_some());Ok(())}).unwrap();
 for _ in 0..10000{if owner.terminal_is_empty(){break}job.turn(STOCK,|cx|cx.with_original_retirement(|cx|{owner.close_original_step(cx)?;Ok(())})).unwrap()}assert!(owner.terminal_is_empty());drop(owner);job.retire(STOCK);}
'''
cache=Path('.cache/b/r/m/u/l/p43afb/debug/build').resolve();args=[]
for d in sorted(cache.glob('*/*/out')):
    if d.is_dir():args+=['-L','dependency='+str(d)]
for name,h in [('job','f407eafd877c74fe'),('value','c2fd20ac28986b25')]:
    crate='semio_framework_'+name
    for ext in ('.rmeta','.rlib'):args+=['--extern',crate+'='+str(cache/('semio-framework-'+name)/h/'out'/('lib'+crate+'-'+h+ext))]
binary=out/('frame-partition.exe' if sys.platform=='win32' else 'frame-partition');rsp=out/'frame-partition.rsp'
try:
    rsp.write_text('\n'.join(args)+'\n');subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2024','--test','-','@'+str(rsp),'-o',str(binary)],input=rust,text=True,check=True);subprocess.run([str(binary.resolve()),'--nocapture'],check=True)
    subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2024','-Zparse-crate-root-only','-'],input=full,text=True,check=True)
finally:binary.unlink(missing_ok=True);rsp.unlink(missing_ok=True)
print('SQLite',sqlite3.sqlite_version,'matched all bounded partition cases')
