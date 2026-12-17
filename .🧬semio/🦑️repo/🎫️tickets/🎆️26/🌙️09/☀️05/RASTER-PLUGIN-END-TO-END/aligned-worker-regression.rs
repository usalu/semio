/// 🧪️ Exercises the candidate in the existing paid retained-job fixture. This ticket-only source
/// requires the feature-gated test setter described in the companion report.
#[semio_framework_async_macros::async_test]
async fn aligned_checkpoint_real_worker_32_progress_and_cancel() {
    use artifact_app_laws::FixtureStepOutcome as Outcome;
    use semio_plugin_retained_command::{ArtifactCommandInputs,ArtifactCommandWork,ArtifactCommandWorkStep};
    use std::sync::{Arc,atomic::{AtomicUsize,Ordering}};

    struct Work { calls: Arc<AtomicUsize> }
    impl ArtifactCommandWork<TestApp> for Work {
        fn tool_id(&self)->&'static str { TEST_RETAINED_COMMAND_TOOL }
        fn extent(&self,_:&TestCommand,_:&TestSnapshot,_:&InteractionState,_:Option<&ArtifactOwnedToolJobContext<TestApp>>)->Option<usize>{Some(1)}
        fn terminal_frame_release_bytes(&self)->Option<usize>{Some(std::mem::size_of::<Self>())}
        fn step(&mut self,_:&ArtifactCommandInputs<'_,TestApp>,_:&mut semio_framework_job::StepContext<'_>)->Result<ArtifactCommandWorkStep<TestApp>,semio_framework_job::OriginalTurnFailure>{
            let next=self.calls.fetch_add(1,Ordering::SeqCst)+1;
            assert!(next<=32,"the test cancels after the second checkpoint");
            Ok(ArtifactCommandWorkStep::Progress{stage:"cadence-fixture",preview:b"cadence-fixture"})
        }
    }

    let fixture:Value=serde_json::from_str(include_str!("aligned-worker.fixture.json")).unwrap();
    let completion=ArtifactToolCompletion::<TestApp>::new();
    let consumer=completion.clone();
    let (mut payload,issuer)=test_retained_child_command_payload(completion,Emit::default()).await;
    let calls=Arc::new(AtomicUsize::new(0));
    payload.work=Box::new(Work{calls:calls.clone()});
    let mut job=semio_plugin_retained_command::ArtifactRetainedCommandJob::new(payload);
    job.test_set_aligned_checkpoint_steps(16);
    let policy=semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy();
    let mut caller=semio_framework_job::OriginalJobFixtureCaller::admit(semio_framework_job::OperationId(42),semio_framework_job::Generation(3),crate::job_close_fixture::original_fixture_stock(),||Some(0),u64::MAX,1<<24);
    let mut decoder=caller.receipted_decoder(policy.preparation);
    assert!(caller.turn_with_decoder(policy.preparation,&mut decoder,|cx|job.test_admit_original_source(cx)).unwrap());
    let mut previews=0;let mut checkpoints=Vec::new();let mut cancelled=false;
    for _ in 0..100_000 {
        let outcome=caller.turn(policy.maintenance,|cx|Ok(job_step(&mut job,cx))).unwrap();
        match outcome {
            Outcome::Preview(bytes) if bytes==b"cadence-fixture"=>previews+=1,
            Outcome::Checkpoint{applied_progress,..} if applied_progress>0=>{
                checkpoints.push(applied_progress);
                if applied_progress==32 { caller.cancel().cancel_now(); }
            }
            Outcome::Cancelled=>{cancelled=true;break}
            Outcome::Fault(bytes)=>panic!("unexpected fixture fault: {bytes:?}"),
            Outcome::Complete{..}=>panic!("completed before cancellation"),
            _=>{}
        }
    }
    assert!(cancelled);
    assert_eq!(calls.load(Ordering::SeqCst),fixture["progressCalls"].as_u64().unwrap() as usize);
    assert_eq!(previews,fixture["previewCount"].as_u64().unwrap() as usize);
    assert_eq!(serde_json::to_value(checkpoints).unwrap(),fixture["checkpoints"]);
    job.begin_close();
    drive_job_close_with_decoder(&mut job,&mut caller,&mut decoder);
    assert!(job.terminal_is_empty());issuer.close(&mut caller);
    crate::job_close_fixture::retire_fixture_owned(consumer,&mut caller);
    caller.turn(policy.close,|cx|{close_job_origins(cx);Ok(())}).unwrap();
    crate::job_close_fixture::close_fixture_decoder(&mut caller,&mut decoder);
    caller.retire(crate::job_close_fixture::original_fixture_stock());
}
