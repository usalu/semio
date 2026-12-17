use semio_framework_job_context::{Generation,OperationId,RetainedCloneGrant};
use semio_framework_job_testing_caller::OriginalJobFixtureCaller;
#[test] fn actual_source_action_survives_wrong_work_and_settles() {
 let stock=RetainedCloneGrant{maximum_items:65536,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:128};
 let mut job=OriginalJobFixtureCaller::admit(OperationId(731),Generation(1),stock,||Some(0),u64::MAX,1<<22);
 job.retain_dispatch().unwrap();job.birth_returns(stock);
 job.turn(stock,|cx| { semio_framework_job_context::fixture_issued_work_cursor(cx.original_source_turn_identity().unwrap())?; Ok(()) }).unwrap();
 job.retire_exact();
}
