/// ⏱️ Drives `STEPS` retained work progress steps and reports `(turns, checkpoints, previews)` spent until the last step ran.
async fn retained_progress_turns(checkpoint_interval: u32, progress_interval: u32) -> (usize, usize, usize) {
    use artifact_app_laws::FixtureStepOutcome as Outcome;
    use semio_plugin_retained_command::{ArtifactCommandInputs,ArtifactCommandWork,ArtifactCommandWorkStep};
    use std::sync::{Arc,atomic::{AtomicUsize,Ordering}};
    let vectors: serde_json::Value = serde_json::from_str(include_str!("cadence.json")).unwrap();
    assert_eq!(vectors["workCycle"], serde_json::json!(["pending", "replay", "progress"]));
    let steps = vectors["workCallbacks"].as_u64().unwrap() as usize;
    struct Work { calls: Arc<AtomicUsize> }
    impl ArtifactCommandWork<TestApp> for Work {
        fn tool_id(&self)->&'static str { TEST_RETAINED_COMMAND_TOOL }
        fn extent(&self,_:&TestCommand,_:&TestSnapshot,_:&InteractionState,_:Option<&ArtifactOwnedToolJobContext<TestApp>>)->Option<usize>{Some(1)}
        fn terminal_frame_release_bytes(&self)->Option<usize>{Some(std::mem::size_of::<Self>())}
        fn step(&mut self,_:&ArtifactCommandInputs<'_,TestApp>,_:&mut semio_framework_job::StepContext<'_>)->Result<ArtifactCommandWorkStep<TestApp>,semio_framework_job::OriginalTurnFailure>{
            let call = self.calls.fetch_add(1,Ordering::SeqCst);
            Ok(match call % 3 {
                0 => ArtifactCommandWorkStep::Pending{stage:"turn-bound",preview:b"turn-bound"},
                1 => ArtifactCommandWorkStep::Replay{stage:"turn-bound",preview:b"turn-bound"},
                _ => ArtifactCommandWorkStep::Progress{stage:"turn-bound",preview:b"turn-bound"},
            })
        }
    }
    let completion=ArtifactToolCompletion::<TestApp>::new();
    let consumer=completion.clone();
    let (mut payload,issuer)=test_retained_child_command_payload(completion,Emit::default()).await;
    payload.contract.checkpoint_every_steps=checkpoint_interval;
    payload.contract.progress_every_steps=progress_interval;
    let calls=Arc::new(AtomicUsize::new(0));
    payload.work=Box::new(Work{calls:calls.clone()});
    let mut job=semio_plugin_retained_command::ArtifactRetainedCommandJob::new(payload);
    let policy=semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy();
    let grant=policy.maintenance;
    let mut caller=semio_framework_job::OriginalJobFixtureCaller::admit(semio_framework_job::OperationId(43),semio_framework_job::Generation(3),crate::job_close_fixture::original_fixture_stock(),||Some(0),u64::MAX,1<<24);
    let mut decoder=caller.receipted_decoder(policy.preparation);
    assert!(caller.turn_with_decoder(policy.preparation,&mut decoder,|cx|job.test_admit_original_source(cx)).unwrap());
    let (mut turns,mut at_last_step,mut checkpoints,mut previews)=(0usize,0usize,0usize,0usize);
    while calls.load(Ordering::SeqCst)<steps && turns<200_000 {
        turns+=1;
        match caller.turn(grant,|cx|Ok(job_step(&mut job,cx))).unwrap() {
            Outcome::Checkpoint{applied_progress,..} if applied_progress>0=>checkpoints+=1,
            Outcome::Preview(bytes) if bytes==b"turn-bound"=>previews+=1,
            Outcome::Fault(bytes)=>panic!("unexpected fixture fault: {bytes:?}"),
            _=>{}
        }
        if calls.load(Ordering::SeqCst)==steps { at_last_step=turns; }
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

/// ⏱️ Retained work honors independent checkpoint and preview intervals across every work callback.
#[semio_framework_async_macros::async_test]
async fn retained_progress_steps_cost_a_bounded_number_of_original_turns() {
    let vectors: serde_json::Value = serde_json::from_str(include_str!("cadence.json")).unwrap();
    let every_step=retained_progress_turns(1,1).await;
    let aligned=retained_progress_turns(vectors["checkpointEvery"].as_u64().unwrap() as u32,vectors["progressEvery"].as_u64().unwrap() as u32).await;
    let slower_preview=retained_progress_turns(1,vectors["alternateProgressEvery"].as_u64().unwrap() as u32).await;
    eprintln!("RETAINED_PROGRESS_TURNS every_step={every_step:?} checkpoint64_progress1={aligned:?} checkpoint1_progress7={slower_preview:?}");
    assert!(aligned.0<every_step.0,"aligned cadence must spend fewer turns than per-step checkpoints: {aligned:?} vs {every_step:?}");
    assert_eq!(aligned.1,vectors["checkpointsBeforeLastCallback"].as_u64().unwrap() as usize,"checkpoint cadence counts all work callback variants");
    assert_eq!(aligned.2,vectors["previewsBeforeLastCallback"].as_u64().unwrap() as usize,"preview cadence is independent of checkpoint cadence");
    assert_eq!(slower_preview.2,vectors["alternatePreviewsBeforeLastCallback"].as_u64().unwrap() as usize,"preview intervals also hold when checkpoints are more frequent");
    assert!(aligned.0<=129*20,"a small import step must cost at most 20 original turns: {aligned:?}");
}
