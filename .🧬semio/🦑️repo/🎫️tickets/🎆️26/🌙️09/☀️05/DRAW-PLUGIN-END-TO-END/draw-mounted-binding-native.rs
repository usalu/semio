use std::sync::Arc;
use semio_framework_job::{InteractiveJob,InteractiveJobStep,InteractiveJobCloseStep,JobOutcomeBorrow,JobOutcomeDescriptor,JobOutcomeView,OriginalJobReturnClaim,OriginalTurnFailure,StepContext,Operation,OperationId,Generation,RevisionId};
use semio_framework_value::ValueError;
use semio_plugin_original_job_ownership::{ArtifactReservedJob,ArtifactReservedToolJob,ReservedHostPort};
use reserved_blob_pages::ReservedBlobPageExchange;

struct Work{port:Arc<ReservedBlobPageExchange>}
impl InteractiveJob for Work{
 fn step<'a>(&'a mut self,cx:&mut StepContext<'_>,_:&mut OriginalJobReturnClaim<'_>)->InteractiveJobStep<'a>{InteractiveJobStep::from_callback(JobOutcomeBorrow::admit_yield(cx).map_err(Into::into))}
 fn borrow_outcome<'a>(&'a self,_:&'a JobOutcomeDescriptor)->Result<JobOutcomeView<'a>,ValueError>{Err(ValueError::invariant("fixture has no outcome"))}
 fn begin_close(&mut self){}
 fn close_step(&mut self,_:&mut StepContext<'_>)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{Ok(InteractiveJobCloseStep::Complete{progress:Default::default()})}
 fn next_close_copy_byte_demand(&self)->Result<usize,ValueError>{Ok(0)}
 fn next_close_capacity_byte_demand(&self,_:usize)->Result<usize,ValueError>{Ok(0)}
 fn next_close_release_byte_demand(&self)->Result<usize,ValueError>{Ok(0)}
 fn next_close_depth_demand(&self)->Result<usize,ValueError>{Ok(0)}
 fn terminal_is_empty(&self)->bool{true}
}
impl ArtifactReservedJob for Work{fn share_reserved_host_port(&self)->Option<ReservedHostPort>{Some(self.port.clone())}}

#[test]
fn mounted_operation_is_distinct_from_source_and_bound_exactly_once(){
 let mut caller=fixture::OriginalFixtureCaller::admit().unwrap();
 let (port,source)=caller.host_turn(|cx|Ok((Arc::new(ReservedBlobPageExchange::new(cx.original_source_turn_identity().unwrap())),cx.operation()))).unwrap();
 let operation=Operation::new(OperationId(source.0+1),RevisionId(17),Generation(9),21);
 let mut job=ArtifactReservedToolJob::new(Work{port:port.clone()});
 assert!(port.mounted_operation().is_none());job.bind_operation(operation).unwrap();assert_eq!(port.mounted_operation(),Some(operation));
 assert!(job.bind_operation(Operation::new(OperationId(source.0+2),RevisionId(17),Generation(10),21)).is_err());assert_eq!(port.mounted_operation(),Some(operation));
 drop(port);job.begin_close();for _ in 0..10000{if job.terminal_is_empty(){break}caller.host_turn(|cx|cx.with_original_retirement(|cx|job.close_step(cx).map(|_|()))).unwrap();}assert!(job.terminal_is_empty());drop(job);caller.retire_host().unwrap();
}
