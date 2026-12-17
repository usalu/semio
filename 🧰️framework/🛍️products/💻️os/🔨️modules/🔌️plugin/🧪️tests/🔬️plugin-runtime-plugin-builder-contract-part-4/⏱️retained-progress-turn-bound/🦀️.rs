/// ⏱️ Drives `STEPS` retained work progress steps and reports `(turns, checkpoints, previews)` spent until the last step ran.
async fn retained_progress_turns(aligned: Option<u32>, copy_bytes: Option<usize>) -> (usize, usize, usize) {
    use artifact_app_laws::FixtureStepOutcome as Outcome;
    use semio_plugin_retained_command::{ArtifactCommandInputs,ArtifactCommandWork,ArtifactCommandWorkStep};
    use std::sync::{Arc,atomic::{AtomicUsize,Ordering}};
    const STEPS: usize = 32;
    struct Work { calls: Arc<AtomicUsize> }
    impl ArtifactCommandWork<TestApp> for Work {
        fn tool_id(&self)->&'static str { TEST_RETAINED_COMMAND_TOOL }
        fn extent(&self,_:&TestCommand,_:&TestSnapshot,_:&InteractionState,_:Option<&ArtifactOwnedToolJobContext<TestApp>>)->Option<usize>{Some(1)}
        fn terminal_frame_release_bytes(&self)->Option<usize>{Some(std::mem::size_of::<Self>())}
        fn step(&mut self,_:&ArtifactCommandInputs<'_,TestApp>,_:&mut semio_framework_job::StepContext<'_>)->Result<ArtifactCommandWorkStep<TestApp>,semio_framework_job::OriginalTurnFailure>{
            self.calls.fetch_add(1,Ordering::SeqCst);
            Ok(ArtifactCommandWorkStep::Progress{stage:"turn-bound",preview:b"turn-bound"})
        }
    }
    let completion=ArtifactToolCompletion::<TestApp>::new();
    let consumer=completion.clone();
    let (mut payload,issuer)=test_retained_child_command_payload(completion,Emit::default()).await;
    let calls=Arc::new(AtomicUsize::new(0));
    payload.work=Box::new(Work{calls:calls.clone()});
    let mut job=semio_plugin_retained_command::ArtifactRetainedCommandJob::new(payload);
    if let Some(steps)=aligned { job.test_set_aligned_checkpoint_steps(steps); }
    let policy=semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy();
    let grant=RetainedCloneGrant{maximum_copy_bytes:copy_bytes.unwrap_or(policy.maintenance.maximum_copy_bytes),..policy.maintenance};
    let mut caller=semio_framework_job::OriginalJobFixtureCaller::admit(semio_framework_job::OperationId(43),semio_framework_job::Generation(3),crate::job_close_fixture::original_fixture_stock(),||Some(0),u64::MAX,1<<24);
    let mut decoder=caller.receipted_decoder(policy.preparation);
    assert!(caller.turn_with_decoder(policy.preparation,&mut decoder,|cx|job.test_admit_original_source(cx)).unwrap());
    let (mut turns,mut at_last_step,mut checkpoints,mut previews)=(0usize,0usize,0usize,0usize);
    while calls.load(Ordering::SeqCst)<STEPS && turns<200_000 {
        turns+=1;
        match caller.turn(grant,|cx|Ok(job_step(&mut job,cx))).unwrap() {
            Outcome::Checkpoint{applied_progress,..} if applied_progress>0=>checkpoints+=1,
            Outcome::Preview(bytes) if bytes==b"turn-bound"=>previews+=1,
            Outcome::Fault(bytes)=>panic!("unexpected fixture fault: {bytes:?}"),
            _=>{}
        }
        if calls.load(Ordering::SeqCst)==STEPS { at_last_step=turns; }
    }
    caller.cancel().cancel_now();
    for _ in 0..200_000 { if matches!(caller.turn(grant,|cx|Ok(job_step(&mut job,cx))).unwrap(),Outcome::Cancelled) { break } }
    job.begin_close();
    drive_job_close_with_decoder(&mut job,&mut caller,&mut decoder);
    assert!(job.terminal_is_empty());issuer.close(&mut caller);
    crate::job_close_fixture::retire_fixture_owned(consumer,&mut caller);
    caller.turn(policy.close,|cx|{close_job_origins(cx);Ok(())}).unwrap();
    crate::job_close_fixture::close_fixture_decoder(&mut caller,&mut decoder);
    caller.retire(crate::job_close_fixture::original_fixture_stock());
    (at_last_step,checkpoints,previews)
}

/// ⏱️ A retained work progress step costs a bounded number of original turns however small the work is: aligned cadence batches previews and checkpoints, and checkpoint capture spends its whole copy grant per turn rather than one byte.
#[semio_framework_async_macros::async_test]
async fn retained_progress_steps_cost_a_bounded_number_of_original_turns() {
    let per_byte=retained_progress_turns(None,Some(1)).await;
    let every_step=retained_progress_turns(None,None).await;
    let aligned=retained_progress_turns(Some(16),None).await;
    eprintln!("RETAINED_PROGRESS_TURNS steps=32 per_byte_every_step={per_byte:?} bulk_every_step={every_step:?} bulk_aligned16={aligned:?}");
    assert!(every_step.0*2<per_byte.0,"bulk checkpoint capture must at least halve the turns of byte-per-turn capture: {every_step:?} vs {per_byte:?}");
    assert!(aligned.0<every_step.0,"aligned cadence must spend fewer turns than per-step checkpoints: {aligned:?} vs {every_step:?}");
    assert_eq!(aligned.1,2,"aligned 16 over 32 steps checkpoints exactly twice");
    assert_eq!(aligned.2,2,"aligned 16 over 32 steps previews exactly twice");
    assert!(aligned.0<=32*20,"a small import step must cost at most 20 original turns: {aligned:?}");
}
