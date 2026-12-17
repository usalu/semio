use semio_framework_io_control::IoRunControl;
#[path="../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/💼️jobs/🚪️io/🦀️.rs"]
mod io;
use semio_framework_io_control::{native_snapshot_turn,NativeSnapshotFailure};
use semio_framework_job::{OperationId,Generation};
use semio_framework_job_testing_caller::OriginalJobFixtureCaller;
use semio_framework_value::RetainedCloneGrant;

fn main() {
    let stock = RetainedCloneGrant {maximum_items:1<<24,maximum_copy_bytes:1<<27,maximum_capacity_bytes:1<<28,maximum_release_bytes:1<<29,maximum_depth:4096};
    let mut caller=OriginalJobFixtureCaller::admit(OperationId(9413),Generation(1),stock,||Some(1),u64::MAX,1<<36);
    caller.birth_returns(stock);
    let mut owners=io::IoOwners::new();
    let business=RetainedCloneGrant{maximum_items:16384,maximum_copy_bytes:1048576,maximum_capacity_bytes:1048576,maximum_release_bytes:1048576,maximum_depth:128};
    let mut decoder=caller.admitted_decoder();
    for _ in 0..8 {
        if caller.refreshed_turn_with_decoder(business,&mut decoder,io::IoOwners::prepare).unwrap(){break}
    }
    assert!(decoder.receiving_identity().is_some());
    let mut output=None;
    caller.refreshed_turn_with_decoder(business,&mut decoder,|cx|{
        let turn=owners.run(cx,1024,|control|control.receive_nested::<Vec<u8>,Vec<u8>,NativeSnapshotFailure>(&mut output,&mut |slot,result,_,_,_|native_snapshot_turn(|work|{
            work.performed();
            *slot=Some(vec![1,2,3]);
            *result=Some(vec![4,5,6]);
            Ok(())
        })))?;
        eprintln!("turn {:?}, progress {:?}",turn.result,cx.retained_progress());
        turn.result.unwrap();
        Ok(())
    }).unwrap();
    assert_eq!(output,Some(vec![4,5,6]));
    for step in 0..1024 {
        if owners.pending().is_none(){eprintln!("closed at {step}");break}
        caller.refreshed_turn_with_decoder(business,&mut decoder,|cx|cx.with_original_retirement(|cx|owners.retire(cx))).unwrap();
    }
    assert!(owners.pending().is_none());
    caller.close_decoder(&mut decoder,business);
    let left=caller.remaining_grant();
    caller.retire(left);
}
