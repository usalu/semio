use super::*;
use semio_framework_actor_retained_turn::{RetainedTurnInput,OriginalActorTurnWork};
use std::collections::VecDeque;

    fn bridge_operation() -> semio_framework_job::Operation {
        semio_framework_job::Operation::new(semio_framework_job::OperationId(91), semio_framework_job::RevisionId(7), semio_framework_job::Generation(3), 0x5eed)
    }

    fn bridge_turn(step_sequence: u64, preview_sequence: u64) -> JobTurn {
        let mut operation = bridge_operation();
        operation.preview_sequence = preview_sequence;
        JobTurn { job: 44, operation: JobOperation::from_job(operation), step_sequence, crossings: 0 }
    }

    fn declared_bridge_grant(field: &str) -> semio_framework_job::RetainedCloneGrant {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/📄️checkpoint/🔣️.json")).unwrap();
        let grant = &fixture[field];
        semio_framework_job::RetainedCloneGrant { maximum_items: grant["maximumItems"].as_u64().unwrap() as usize, maximum_copy_bytes: grant["maximumCopyBytes"].as_u64().unwrap() as usize, maximum_capacity_bytes: grant["maximumCapacityBytes"].as_u64().unwrap() as usize, maximum_release_bytes: grant["maximumReleaseBytes"].as_u64().unwrap() as usize, maximum_depth: grant["maximumDepth"].as_u64().unwrap() as usize }
    }

    fn original_bridge_grant() -> semio_framework_job::RetainedCloneGrant { declared_bridge_grant("originalGrant") }

    const BRIDGE_NOW_US: fn() -> Option<u64> = || Some(10);

    /// 🎬️ Deterministic stand-in for a live producer: each step publishes the next scripted outcome under the incoming turn, a preview advancing the preview cursor exactly once, like the shard does.
    struct ScriptedPublisher {
        outcomes: VecDeque<JobStepOutcome>,
    }

    impl ScriptedPublisher {
        fn replay_script() -> Self {
            Self {
                outcomes: VecDeque::from([
                    JobStepOutcome::Yield,
                    JobStepOutcome::PreviewReady { preview: vec![9, 8] },
                    JobStepOutcome::CheckpointReady { checkpoint: JobCheckpoint { state: vec![7, 6], applied_progress: 5 } },
                    JobStepOutcome::Complete { candidate: JobCommitCandidate { state: vec![3], output: vec![2, 1] } },
                ]),
            }
        }

        fn step(&mut self, turn: JobTurn) -> JobPublication {
            let outcome = self.outcomes.pop_front().expect("scripted outcome remains");
            let mut operation = turn.operation;
            if matches!(outcome, JobStepOutcome::PreviewReady { .. }) {
                operation.preview_sequence += 1;
            }
            JobPublication { turn: JobTurn { operation, ..turn }, outcome }
        }
    }

    #[test]
    fn mounted_fixed_replay_capture_is_deterministic_and_returns_the_exact_live_owner() {
        fn run(worker_count: u16, worker_slot: u16) -> [u64; 4] {
            let mut original_recipient = semio_framework_job::RetainedCloneProgress::default();
            let operation = bridge_operation();
            let mut job = ScriptedPublisher::replay_script();
            let route = JobReplayRoute { plugin: [1; 32], package: [2; 32], controller: [3; 32], tool: [4; 32], window: 5, artifact: [6; 32], request_schema: [7; 32], request_version: 1, request_digest: [8; 32] };
            let mut log = JobReplayLog::new(route, operation.generation.0).expect("fixed replay authority");
            let mut turn = bridge_turn(0, 0);
            loop {
                let publication = job.step(turn);
                let terminal = matches!(&publication.outcome, JobStepOutcome::Complete { .. });
                turn = JobTurn { step_sequence: publication.turn.step_sequence + 1, ..publication.turn };
                let payload_identity = match &publication.outcome {
                    JobStepOutcome::PreviewReady { preview } => preview.as_ptr(),
                    JobStepOutcome::CheckpointReady { checkpoint } => checkpoint.state.as_ptr(),
                    JobStepOutcome::Complete { candidate } => candidate.output.as_ptr(),
                    _ => std::ptr::null(),
                };
                let mut preview_sequence = publication.turn.operation.preview_sequence;
                let mut context = semio_framework_job::StepContext::new(operation.operation, operation.generation, semio_framework_job::StepBudget::new(1, 20, original_bridge_grant()), semio_framework_job::root_cancel_token(), BRIDGE_NOW_US, &mut preview_sequence, &mut original_recipient);
                log.begin_capture(&mut context, ActorId(9), JobReplaySchedule { worker_count, worker_slot, granted_fuel: 1, deadline_class_ms: 4 }, publication).expect("capture admission");
                drop(context);
                loop {
                    let mut preview_sequence = turn.operation.preview_sequence;
                    let mut context = semio_framework_job::StepContext::new(operation.operation, operation.generation, semio_framework_job::StepBudget::new(1, 20, original_bridge_grant()), semio_framework_job::root_cancel_token(), BRIDGE_NOW_US, &mut preview_sequence, &mut original_recipient);
                    if log.capture_step(&mut context) == JobReplayStep::PublicationReady {
                        break;
                    }
                }
                let publication = log.take_captured_publication().expect("same live publication");
                let returned_identity = match &publication.outcome {
                    JobStepOutcome::PreviewReady { preview } => preview.as_ptr(),
                    JobStepOutcome::CheckpointReady { checkpoint } => checkpoint.state.as_ptr(),
                    JobStepOutcome::Complete { candidate } => candidate.output.as_ptr(),
                    _ => std::ptr::null(),
                };
                assert_eq!(returned_identity, payload_identity);
                drop(publication);
                let now = BRIDGE_NOW_US().expect("original replay clock");
                let mut sequence = 0;
                let mut context = semio_framework_job::StepContext::new(
                    semio_framework_job::OperationId(operation.operation.0),
                    semio_framework_job::Generation(operation.generation.0),
                    semio_framework_job::StepBudget::from_duration(1, now, 4_000, original_bridge_grant()).expect("test deadline"),
                    semio_framework_job::root_cancel_token(),
                    BRIDGE_NOW_US,
                    &mut sequence, &mut original_recipient);
                log.acknowledge_publication(&mut context, JobReplayPublicationPolicy::Accepted).expect("P2d ACK");
                drop(context);
                if terminal {
                    break;
                }
            }
            log.begin_replay(operation.generation.0).expect("sealed generation replay");
            let mut replay_job = ScriptedPublisher::replay_script();
            let mut replay_turn = bridge_turn(0, 0);
            loop {
                let publication = replay_job.step(replay_turn);
                assert_eq!(log.expected_turn(), Some(publication.turn));
                let terminal = matches!(&publication.outcome, JobStepOutcome::Complete { .. });
                replay_turn = JobTurn { step_sequence: publication.turn.step_sequence + 1, ..publication.turn };
                let mut preview_sequence = publication.turn.operation.preview_sequence;
                let mut context = semio_framework_job::StepContext::new(operation.operation, operation.generation, semio_framework_job::StepBudget::new(1, 20, original_bridge_grant()), semio_framework_job::root_cancel_token(), BRIDGE_NOW_US, &mut preview_sequence, &mut original_recipient);
                log.begin_capture(&mut context, ActorId(9), JobReplaySchedule { worker_count, worker_slot, granted_fuel: 1, deadline_class_ms: 4 }, publication).expect("replay capture admission");
                drop(context);
                loop {
                    let mut preview_sequence = replay_turn.operation.preview_sequence;
                    let mut context = semio_framework_job::StepContext::new(operation.operation, operation.generation, semio_framework_job::StepBudget::new(1, 20, original_bridge_grant()), semio_framework_job::root_cancel_token(), BRIDGE_NOW_US, &mut preview_sequence, &mut original_recipient);
                    if log.capture_step(&mut context) == JobReplayStep::PublicationReady {
                        break;
                    }
                }
                drop(log.take_captured_publication().expect("matched replay publication"));
                let mut preview_sequence = replay_turn.operation.preview_sequence;
                let mut context = semio_framework_job::StepContext::new(operation.operation, operation.generation, semio_framework_job::StepBudget::new(1, 20, original_bridge_grant()), semio_framework_job::root_cancel_token(), BRIDGE_NOW_US, &mut preview_sequence, &mut original_recipient);
                log.acknowledge_publication(&mut context, JobReplayPublicationPolicy::Accepted).expect("matched replay policy");
                drop(context);
                while log.has_pending_work() {
                    let mut preview_sequence = replay_turn.operation.preview_sequence;
                    let mut context = semio_framework_job::StepContext::new(operation.operation, operation.generation, semio_framework_job::StepBudget::new(1, 20, original_bridge_grant()), semio_framework_job::root_cancel_token(), BRIDGE_NOW_US, &mut preview_sequence, &mut original_recipient);
                    let _ = log.maintenance_step(&mut context);
                }
                if terminal {
                    break;
                }
            }
            assert!(log.expected_turn().is_none());
            let digests = std::array::from_fn(|index| log.record_header(index).expect("sealed record").prefix_digest);
            log.begin_close();
            while !log.terminal_is_empty() {
                let mut preview_sequence = 0;
                let mut context = semio_framework_job::StepContext::new(operation.operation, operation.generation, semio_framework_job::StepBudget::new(1, 20, original_bridge_grant()), semio_framework_job::root_cancel_token(), BRIDGE_NOW_US, &mut preview_sequence, &mut original_recipient);
                let _ = log.close_step(&mut context);
            }
            digests
        }

        let host_default = u16::try_from(std::thread::available_parallelism().map_or(1, std::num::NonZeroUsize::get)).unwrap_or(u16::MAX);
        for worker_count in [1, 2, 4, host_default] {
            assert_eq!(run(worker_count, 0), run(worker_count, 0), "1/2/4/default worker replay preserves the exact ordered publication identity");
        }
    }

    #[test]
    fn mounted_replay_records_and_replays_the_exact_cancelled_terminal_classification() {
        let mut original_recipient = semio_framework_job::RetainedCloneProgress::default();
        let operation = bridge_operation();
        let route = JobReplayRoute { plugin: [11; 32], package: [13; 32], controller: [17; 32], tool: [19; 32], window: 23, artifact: [29; 32], request_schema: [31; 32], request_version: 1, request_digest: [37; 32] };
        let mut log = JobReplayLog::new(route, operation.generation.0).expect("fixed replay authority");
        let turn = bridge_turn(0, 0);
        for replaying in [false, true] {
            let publication = JobPublication { turn, outcome: JobStepOutcome::Cancelled };
            let mut sequence = 0;
            let mut context = semio_framework_job::StepContext::new(operation.operation, operation.generation, semio_framework_job::StepBudget::new(1, 20, original_bridge_grant()), semio_framework_job::root_cancel_token(), BRIDGE_NOW_US, &mut sequence, &mut original_recipient);
            log.begin_capture(&mut context, ActorId(9), JobReplaySchedule { worker_count: 1, worker_slot: 0, granted_fuel: 1, deadline_class_ms: 4 }, publication).expect("cancel capture admission");
            drop(context);
            loop {
                let mut sequence = 0;
                let mut context = semio_framework_job::StepContext::new(operation.operation, operation.generation, semio_framework_job::StepBudget::new(1, 20, original_bridge_grant()), semio_framework_job::root_cancel_token(), BRIDGE_NOW_US, &mut sequence, &mut original_recipient);
                if log.capture_step(&mut context) == JobReplayStep::PublicationReady {
                    break;
                }
            }
            assert!(log.record_header(0).expect("cancel record").cancellation_observed);
            assert!(matches!(log.take_captured_publication().expect("exact cancelled owner").outcome, JobStepOutcome::Cancelled));
            let mut sequence = 0;
            let mut context = semio_framework_job::StepContext::new(operation.operation, operation.generation, semio_framework_job::StepBudget::new(1, 20, original_bridge_grant()), semio_framework_job::root_cancel_token(), BRIDGE_NOW_US, &mut sequence, &mut original_recipient);
            log.acknowledge_publication(&mut context, JobReplayPublicationPolicy::Accepted).expect("cancel ACK");
            drop(context);
            if !replaying {
                log.begin_replay(operation.generation.0).expect("cancel replay generation");
            }
        }
        assert!(log.expected_turn().is_none());
        log.begin_close();
        while !log.terminal_is_empty() {
            let mut sequence = 0;
            let mut context = semio_framework_job::StepContext::new(operation.operation, operation.generation, semio_framework_job::StepBudget::new(1, 20, original_bridge_grant()), semio_framework_job::root_cancel_token(), BRIDGE_NOW_US, &mut sequence, &mut original_recipient);
            let _ = log.close_step(&mut context);
        }
    }

    #[test]
    fn mounted_replay_cancel_deadline_and_stale_refuse_the_exact_publication_owner_unchanged() {
        let mut original_recipient = semio_framework_job::RetainedCloneProgress::default();
        let operation = bridge_operation();
        let route = JobReplayRoute { plugin: [41; 32], package: [43; 32], controller: [47; 32], tool: [53; 32], window: 59, artifact: [61; 32], request_schema: [67; 32], request_version: 1, request_digest: [71; 32] };
        let mut log = JobReplayLog::new(route, operation.generation.0).expect("fixed replay authority");
        let publication = |generation: u64| JobPublication { turn: JobTurn { operation: JobOperation { generation, ..bridge_turn(0, 0).operation }, ..bridge_turn(0, 0) }, outcome: JobStepOutcome::PreviewReady { preview: vec![73, 79] } };

        let cancelled = publication(operation.generation.0);
        let cancelled_identity = match &cancelled.outcome {
            JobStepOutcome::PreviewReady { preview } => preview.as_ptr(),
            _ => unreachable!(),
        };
        let cancel = semio_framework_job::root_cancel_token();
        cancel.cancel_now();
        let mut sequence = 0;
        let mut context = semio_framework_job::StepContext::new(operation.operation, operation.generation, semio_framework_job::StepBudget::new(1, 20, original_bridge_grant()), cancel, BRIDGE_NOW_US, &mut sequence, &mut original_recipient);
        let cancelled = log.begin_capture(&mut context, ActorId(9), JobReplaySchedule { worker_count: 1, worker_slot: 0, granted_fuel: 1, deadline_class_ms: 4 }, cancelled).expect_err("cancelled capture refuses before transfer").into_publication();
        drop(context);
        assert!(matches!(&cancelled.outcome, JobStepOutcome::PreviewReady { preview } if preview.as_ptr() == cancelled_identity));

        let expired = publication(operation.generation.0);
        let expired_identity = match &expired.outcome {
            JobStepOutcome::PreviewReady { preview } => preview.as_ptr(),
            _ => unreachable!(),
        };
        let mut sequence = 0;
        let mut context = semio_framework_job::StepContext::new(operation.operation, operation.generation, semio_framework_job::StepBudget::new(1, 10, original_bridge_grant()), semio_framework_job::root_cancel_token(), BRIDGE_NOW_US, &mut sequence, &mut original_recipient);
        let expired = log.begin_capture(&mut context, ActorId(9), JobReplaySchedule { worker_count: 1, worker_slot: 0, granted_fuel: 1, deadline_class_ms: 4 }, expired).expect_err("expired capture refuses before transfer").into_publication();
        drop(context);
        assert!(matches!(&expired.outcome, JobStepOutcome::PreviewReady { preview } if preview.as_ptr() == expired_identity));

        let stale = publication(operation.generation.0 + 1);
        let stale_identity = match &stale.outcome {
            JobStepOutcome::PreviewReady { preview } => preview.as_ptr(),
            _ => unreachable!(),
        };
        let mut sequence = 0;
        let mut context = semio_framework_job::StepContext::new(operation.operation, operation.generation, semio_framework_job::StepBudget::new(1, 20, original_bridge_grant()), semio_framework_job::root_cancel_token(), BRIDGE_NOW_US, &mut sequence, &mut original_recipient);
        let stale = log.begin_capture(&mut context, ActorId(9), JobReplaySchedule { worker_count: 1, worker_slot: 0, granted_fuel: 1, deadline_class_ms: 4 }, stale).expect_err("stale capture refuses before transfer").into_publication();
        drop(context);
        assert!(matches!(&stale.outcome, JobStepOutcome::PreviewReady { preview } if preview.as_ptr() == stale_identity));
        assert_eq!(log.sealed_records(), 0);
        assert!(!log.has_pending_work());
        log.begin_close();
        assert!(log.terminal_is_empty());
    }

    #[test]
    fn mounted_replay_preserves_the_exact_fault_payload_and_prefix_across_replay() {
        let mut original_recipient = semio_framework_job::RetainedCloneProgress::default();
        let operation = bridge_operation();
        let route = JobReplayRoute { plugin: [73; 32], package: [79; 32], controller: [83; 32], tool: [89; 32], window: 97, artifact: [101; 32], request_schema: [103; 32], request_version: 1, request_digest: [107; 32] };
        let mut log = JobReplayLog::new(route, operation.generation.0).expect("fixed replay authority");
        let turn = bridge_turn(0, 0);
        for replaying in [false, true] {
            let publication = JobPublication { turn, outcome: JobStepOutcome::Fault { detail: vec![109, 113, 127] } };
            let payload_identity = match &publication.outcome {
                JobStepOutcome::Fault { detail } => detail.as_ptr(),
                _ => unreachable!(),
            };
            let mut sequence = 0;
            let mut context = semio_framework_job::StepContext::new(operation.operation, operation.generation, semio_framework_job::StepBudget::new(1, 20, original_bridge_grant()), semio_framework_job::root_cancel_token(), BRIDGE_NOW_US, &mut sequence, &mut original_recipient);
            log.begin_capture(&mut context, ActorId(9), JobReplaySchedule { worker_count: 1, worker_slot: 0, granted_fuel: 1, deadline_class_ms: 4 }, publication).expect("fault capture admission");
            drop(context);
            loop {
                let mut sequence = 0;
                let mut context = semio_framework_job::StepContext::new(operation.operation, operation.generation, semio_framework_job::StepBudget::new(1, 20, original_bridge_grant()), semio_framework_job::root_cancel_token(), BRIDGE_NOW_US, &mut sequence, &mut original_recipient);
                if log.capture_step(&mut context) == JobReplayStep::PublicationReady {
                    break;
                }
            }
            let publication = log.take_captured_publication().expect("exact fault owner");
            assert!(matches!(&publication.outcome, JobStepOutcome::Fault { detail } if detail.as_ptr() == payload_identity && detail.as_slice() == [109, 113, 127]));
            let mut sequence = 0;
            let mut context = semio_framework_job::StepContext::new(operation.operation, operation.generation, semio_framework_job::StepBudget::new(1, 20, original_bridge_grant()), semio_framework_job::root_cancel_token(), BRIDGE_NOW_US, &mut sequence, &mut original_recipient);
            log.acknowledge_publication(&mut context, JobReplayPublicationPolicy::Accepted).expect("fault ACK");
            drop(context);
            if !replaying {
                log.begin_replay(operation.generation.0).expect("fault replay generation");
            }
        }
        assert!(log.expected_turn().is_none());
        log.begin_close();
        while !log.terminal_is_empty() {
            let mut sequence = 0;
            let mut context = semio_framework_job::StepContext::new(operation.operation, operation.generation, semio_framework_job::StepBudget::new(1, 20, original_bridge_grant()), semio_framework_job::root_cancel_token(), BRIDGE_NOW_US, &mut sequence, &mut original_recipient);
            let _ = log.close_step(&mut context);
        }
    }
    fn crossing_header(crossings: u32) -> JobReplayRecordHeader {
        let turn = JobTurn { crossings, ..bridge_turn(3, 1) };
        JobReplayRecordHeader { actor: ActorId(9), turn, ordinal: 3, granted_fuel: 1, deadline_class_ms: 4, worker_count: 1, worker_slot: 0, cancellation_observed: false, kind: JobReplayPublicationKind::Yield, policy: JobReplayPublicationPolicy::Accepted, applied_progress: 0, payload_items: 0, payload_bytes: 0, payload_digest: 0, prefix_digest: 0 }
    }

    #[test]
    fn the_replay_digest_and_record_match_include_the_recorded_crossing_count() {
        use super::replay_log::{replay_header_digest, replay_record_matches};
        use super::replay_records_and_capture::JobReplayRecord;
        let route = JobReplayRoute { plugin: [1; 32], package: [2; 32], controller: [3; 32], tool: [4; 32], window: 5, artifact: [6; 32], request_schema: [7; 32], request_version: 1, request_digest: [8; 32] };
        let seed = 0xcbf2_9ce4_8422_2325;
        assert_eq!(replay_header_digest(seed, &route, &crossing_header(3)), replay_header_digest(seed, &route, &crossing_header(3)), "the digest is deterministic");
        assert_ne!(replay_header_digest(seed, &route, &crossing_header(3)), replay_header_digest(seed, &route, &crossing_header(2)), "a different crossing count changes the digest");
        assert!(replay_record_matches(&JobReplayRecord::new(crossing_header(3)), &JobReplayRecord::new(crossing_header(3))));
        assert!(!replay_record_matches(&JobReplayRecord::new(crossing_header(3)), &JobReplayRecord::new(crossing_header(2))), "a replayed record with another crossing count is refused");
    }

    #[test]
    fn a_publication_turn_codec_round_trips_its_crossing_count() {
        let turn = JobTurn { crossings: 7, ..bridge_turn(2, 1) };
        let bytes = semio_framework_async::block_on(async {
            let mut bytes = Vec::new();
            turn.pack_encode(&mut bytes).await;
            bytes
        });
        let mut position = 0;
        let decoded = semio_framework_async::block_on(JobTurn::pack_decode(&bytes, &mut position)).expect("decode turn");
        assert_eq!((decoded, position), (turn, bytes.len()));
        assert_eq!(turn.live().crossings, 0);
    }

    //#endregion 🪪️JobBridge

    //#region 🔖️JobProgressOverlay
    const PROGRESS_NOW_US: fn() -> Option<u64> = || Some(0);

    fn with_progress_context<T>(operation: u64, generation: u64, cancel: semio_framework_job::CancelToken, run: impl FnOnce(&mut semio_framework_job::StepContext<'_>) -> T) -> T {
        let mut original_recipient = semio_framework_job::RetainedCloneProgress::default();
        let mut preview_sequence = 0;
        let mut context = semio_framework_job::StepContext::new(semio_framework_job::OperationId(operation), semio_framework_job::Generation(generation), semio_framework_job::StepBudget::new(8, 10, original_bridge_grant()), cancel, PROGRESS_NOW_US, &mut preview_sequence, &mut original_recipient);
        run(&mut context)
    }

    fn progress_publication(job: u64, operation: u64, base_revision: u64, generation: u64, step_sequence: u64, preview_sequence: u64, outcome: JobStepOutcome) -> JobPublication {
        JobPublication { turn: JobTurn { job, operation: JobOperation { operation, base_revision, generation, preview_sequence, seed: 13 }, step_sequence, crossings: 0 }, outcome }
    }

    fn admit_progress(store: &mut JobProgressOverlayStore, actor: ActorId, publication: JobPublication) -> JobProgressReceipt {
        let live = store.live_authority(actor, publication.turn.job).expect("job operation was admitted before its publication");
        with_progress_context(publication.turn.operation.operation, publication.turn.operation.generation, semio_framework_job::root_cancel_token(), |context| {
            let admission = store.preflight(context, actor, &publication, live).expect("publication preflight");
            store.publish_reserved(context, admission, publication, live).expect("reserved publication")
        })
    }

    fn drive_progress_close(store: &mut JobProgressOverlayStore) {
        for _ in 0..(JOB_PROGRESS_TOTAL_MAXIMUM_ITEMS + JOB_PROGRESS_ACTIVE_CAPACITY * 3 + 8) {
            if store.terminal_is_empty() {
                return;
            }
            let step = with_progress_context(0, 0, semio_framework_job::root_cancel_token(), |context| store.close_step(context));
            assert!(matches!(step, JobProgressCloseStep::Pending { released_items: 0 | 1, .. } | JobProgressCloseStep::Complete));
        }
        panic!("job progress overlay did not reach its terminal witness");
    }

    #[test]
    fn job_progress_preview_is_distinct_owned_and_checked_out_drop_hands_back_exactly() {
        let actor = ActorId(7);
        let live = JobProgressLiveAuthority::new(11, 17, 23);
        let mut store = JobProgressOverlayStore::new();
        store.begin_operation(actor, 29, live).unwrap();
        let preview = Vec::from([1, 2, 3, 4]);
        let pointer = preview.as_ptr();
        let receipt = admit_progress(&mut store, actor, progress_publication(29, 11, 17, 23, 0, 1, JobStepOutcome::PreviewReady { preview }));
        assert_eq!(receipt.kind(), JobProgressKind::Preview);
        store.acknowledge(receipt).unwrap();
        {
            let checkout = store.take(actor, 29).unwrap();
            assert_eq!(checkout.preview().as_ptr(), pointer);
            assert_eq!(checkout.preview(), &[1, 2, 3, 4]);
        }
        assert_eq!(store.take(actor, 29).unwrap().preview().as_ptr(), pointer, "Drop must return the exact preview owner to its fixed slot");
        let replacement = admit_progress(&mut store, actor, progress_publication(29, 11, 17, 23, 1, 2, JobStepOutcome::PreviewReady { preview: vec![8, 9] }));
        store.abort(replacement).unwrap();
        assert_eq!(store.take(actor, 29).unwrap().preview().as_ptr(), pointer, "abort must restore the last valid preview owner rather than exposing the staged replacement");
        let checkpoint = admit_progress(&mut store, actor, progress_publication(29, 11, 17, 23, 1, 1, JobStepOutcome::CheckpointReady { checkpoint: JobCheckpoint { state: vec![10], applied_progress: 1 } }));
        store.abort(checkpoint).unwrap();
        assert_eq!(store.take(actor, 29).unwrap().preview().as_ptr(), pointer, "aborting scalar progress must retain the prior preview without an unnecessary owner move");
        store.begin_close_actor(actor).unwrap();
        drive_progress_close(&mut store);
    }

    #[test]
    fn job_progress_fixed_capacity_and_aba_admission_fail_closed() {
        let mut store = JobProgressOverlayStore::new();
        for ordinal in 0..JOB_PROGRESS_ACTIVE_CAPACITY {
            store.begin_operation(ActorId(ordinal as u64 + 1), 5, JobProgressLiveAuthority::new(ordinal as u64 + 10, 0, 1)).unwrap();
        }
        assert_eq!(store.begin_operation(ActorId(1000), 5, JobProgressLiveAuthority::new(1000, 0, 1)), Err(JobProgressFault::Capacity));
        assert_eq!(store.begin_operation(ActorId(1), 5, JobProgressLiveAuthority::new(10, 0, 1)), Err(JobProgressFault::Busy));
        store.begin_close_all();
        drive_progress_close(&mut store);
        store.begin_operation(ActorId(1), 5, JobProgressLiveAuthority::new(99, 0, 2)).unwrap();
        assert_eq!(store.live_authority(ActorId(1), 5), Some(JobProgressLiveAuthority::new(99, 0, 2)));
        store.begin_close_all();
        drive_progress_close(&mut store);
    }

    #[test]
    fn job_progress_mounted_aggregate_item_and_byte_caps_reject_plus_one_exactly() {
        let mut item_store = JobProgressOverlayStore::new();
        for ordinal in 0..JOB_PROGRESS_ACTIVE_CAPACITY {
            let actor = ActorId(ordinal as u64 + 1);
            let live = JobProgressLiveAuthority::new(ordinal as u64 + 10, 0, 1);
            item_store.begin_operation(actor, 5, live).unwrap();
            let receipt = admit_progress(&mut item_store, actor, progress_publication(5, live.operation, 0, 1, 0, 1, JobStepOutcome::PreviewReady { preview: Vec::new() }));
            item_store.acknowledge(receipt).unwrap();
        }
        for ordinal in 0..JOB_PROGRESS_RETIREMENT_CAPACITY {
            item_store
                .retain_rejected(JobProgressRejected::new(
                    JobProgressFault::Stale,
                    progress_publication(1_000 + ordinal as u64, 2_000 + ordinal as u64, 0, 1, 0, 0, JobStepOutcome::Complete { candidate: JobCommitCandidate { state: Vec::new(), output: Vec::new() } }),
                ))
                .unwrap();
        }
        assert_eq!(item_store.owned_items, JOB_PROGRESS_TOTAL_MAXIMUM_ITEMS);
        let rejected = JobProgressRejected::new(JobProgressFault::Stale, progress_publication(9_999, 8_888, 0, 1, 0, 0, JobStepOutcome::Yield));
        let returned = item_store.retain_rejected(rejected).unwrap_err();
        assert_eq!(returned.publication().turn.job, 9_999);
        item_store.begin_close_all();
        drive_progress_close(&mut item_store);

        let mut byte_store = JobProgressOverlayStore::new();
        for ordinal in 0..JOB_PROGRESS_ACTIVE_CAPACITY {
            let actor = ActorId(ordinal as u64 + 101);
            let live = JobProgressLiveAuthority::new(ordinal as u64 + 301, 0, 1);
            byte_store.begin_operation(actor, 7, live).unwrap();
            let receipt = admit_progress(&mut byte_store, actor, progress_publication(7, live.operation, 0, 1, 0, 1, JobStepOutcome::PreviewReady { preview: vec![3; JOB_PROGRESS_PAGE_MAXIMUM_BYTES] }));
            byte_store.acknowledge(receipt).unwrap();
        }
        for ordinal in 0..96 {
            byte_store
                .retain_rejected(JobProgressRejected::new(
                    JobProgressFault::Stale,
                    progress_publication(3_000 + ordinal, 4_000 + ordinal, 0, 1, 0, 0, JobStepOutcome::Complete { candidate: JobCommitCandidate { state: vec![4; JOB_PROGRESS_PAGE_MAXIMUM_BYTES], output: vec![5; JOB_PROGRESS_PAGE_MAXIMUM_BYTES] } }),
                ))
                .unwrap();
        }
        assert_eq!(byte_store.owned_bytes, JOB_PROGRESS_TOTAL_MAXIMUM_BYTES);
        let plus_one = vec![9];
        let pointer = plus_one.as_ptr();
        let returned = byte_store.retain_rejected(JobProgressRejected::new(JobProgressFault::Stale, progress_publication(7_777, 8_888, 0, 1, 0, 1, JobStepOutcome::PreviewReady { preview: plus_one }))).unwrap_err();
        assert!(matches!(&returned.publication().outcome, JobStepOutcome::PreviewReady { preview } if preview.as_ptr() == pointer));
        byte_store.begin_close_all();
        drive_progress_close(&mut byte_store);
    }

    #[test]
    fn job_progress_page_boundary_plus_one_stale_order_and_cancel_preserve_owner() {
        let actor = ActorId(31);
        let live = JobProgressLiveAuthority::new(37, 41, 43);
        let mut store = JobProgressOverlayStore::new();
        store.begin_operation(actor, 47, live).unwrap();
        let exact = vec![5; JOB_PROGRESS_PAGE_MAXIMUM_BYTES];
        let exact_pointer = exact.as_ptr();
        let exact_publication = progress_publication(47, 37, 41, 43, 0, 1, JobStepOutcome::PreviewReady { preview: exact });
        let admission = with_progress_context(37, 43, semio_framework_job::root_cancel_token(), |context| store.preflight(context, actor, &exact_publication, live)).unwrap();
        assert_eq!(
            match &exact_publication.outcome {
                JobStepOutcome::PreviewReady { preview } => preview.as_ptr(),
                _ => unreachable!(),
            },
            exact_pointer
        );
        store.cancel_admission(admission).unwrap();

        let oversized = vec![7; JOB_PROGRESS_PAGE_MAXIMUM_BYTES + 1];
        let oversized_pointer = oversized.as_ptr();
        let oversized_publication = progress_publication(47, 37, 41, 43, 0, 1, JobStepOutcome::PreviewReady { preview: oversized });
        let oversized_fault = with_progress_context(37, 43, semio_framework_job::root_cancel_token(), |context| store.preflight(context, actor, &oversized_publication, live)).unwrap_err();
        assert_eq!(oversized_fault, JobProgressFault::Oversized);
        assert_eq!(
            match &oversized_publication.outcome {
                JobStepOutcome::PreviewReady { preview } => preview.as_ptr(),
                _ => unreachable!(),
            },
            oversized_pointer
        );

        let stale = progress_publication(47, 37, 42, 43, 0, 1, JobStepOutcome::PreviewReady { preview: vec![1] });
        assert_eq!(with_progress_context(37, 43, semio_framework_job::root_cancel_token(), |context| store.preflight(context, actor, &stale, live)).unwrap_err(), JobProgressFault::Stale);
        let out_of_order = progress_publication(47, 37, 41, 43, 1, 1, JobStepOutcome::Yield);
        assert_eq!(with_progress_context(37, 43, semio_framework_job::root_cancel_token(), |context| store.preflight(context, actor, &out_of_order, live)).unwrap_err(), JobProgressFault::StepSequence);

        let cancelled = progress_publication(47, 37, 41, 43, 0, 1, JobStepOutcome::PreviewReady { preview: vec![9] });
        let cancelled_pointer = match &cancelled.outcome {
            JobStepOutcome::PreviewReady { preview } => preview.as_ptr(),
            _ => unreachable!(),
        };
        let cancel = semio_framework_job::root_cancel_token();
        cancel.cancel_now();
        assert_eq!(with_progress_context(37, 43, cancel, |context| store.preflight(context, actor, &cancelled, live)).unwrap_err(), JobProgressFault::Cancelled);
        assert_eq!(
            match &cancelled.outcome {
                JobStepOutcome::PreviewReady { preview } => preview.as_ptr(),
                _ => unreachable!(),
            },
            cancelled_pointer
        );
        store.begin_close_actor(actor).unwrap();
        drive_progress_close(&mut store);
    }

    #[test]
    fn job_progress_commit_validates_live_authority_and_rejected_close_is_incremental() {
        let actor = ActorId(53);
        let live = JobProgressLiveAuthority::new(59, 61, 67);
        let mut store = JobProgressOverlayStore::new();
        store.begin_operation(actor, 71, live).unwrap();
        let stale = progress_publication(71, 59, 61, 68, 0, 0, JobStepOutcome::Complete { candidate: JobCommitCandidate { state: vec![1], output: vec![2] } });
        assert_eq!(with_progress_context(59, 68, semio_framework_job::root_cancel_token(), |context| store.preflight(context, actor, &stale, JobProgressLiveAuthority::new(59, 61, 68))).unwrap_err(), JobProgressFault::Stale);

        let complete = progress_publication(71, 59, 61, 67, 0, 0, JobStepOutcome::Complete { candidate: JobCommitCandidate { state: vec![3], output: vec![4] } });
        let receipt = admit_progress(&mut store, actor, complete);
        assert_eq!(receipt.kind(), JobProgressKind::CommitValidated);
        store.acknowledge(receipt).unwrap();
        assert!(store.has_close_work(), "committed candidates retire outside the preview overlay");
        drive_progress_close(&mut store);

        let mut rejected_store = JobProgressOverlayStore::new();
        let detail = Vec::from([8, 9, 10]);
        let pointer = detail.as_ptr();
        let rejected = JobProgressRejected::new(JobProgressFault::Stale, progress_publication(73, 79, 83, 89, 0, 0, JobStepOutcome::Fault { detail }));
        assert_eq!(
            match &rejected.publication().outcome {
                JobStepOutcome::Fault { detail } => detail.as_ptr(),
                _ => unreachable!(),
            },
            pointer
        );
        rejected_store.retain_rejected(rejected).unwrap();
        let first = with_progress_context(0, 0, semio_framework_job::root_cancel_token(), |context| rejected_store.close_step(context));
        assert!(matches!(first, JobProgressCloseStep::Pending { released_items: 1, released_bytes } if released_bytes >= 3));
        assert!(!rejected_store.terminal_is_empty(), "publication shell retires on a distinct grant");
        drive_progress_close(&mut rejected_store);
    }

    #[test]
    fn job_progress_replay_is_deterministic_for_identical_publications() {
        let actor = ActorId(97);
        let live = JobProgressLiveAuthority::new(101, 103, 107);
        let mut left = JobProgressOverlayStore::new();
        let mut right = JobProgressOverlayStore::new();
        left.begin_operation(actor, 109, live).unwrap();
        right.begin_operation(actor, 109, live).unwrap();
        for (step, preview_sequence, byte) in [(0, 1, 11), (1, 2, 13)] {
            let left_receipt = admit_progress(&mut left, actor, progress_publication(109, 101, 103, 107, step, preview_sequence, JobStepOutcome::PreviewReady { preview: vec![byte] }));
            let right_receipt = admit_progress(&mut right, actor, progress_publication(109, 101, 103, 107, step, preview_sequence, JobStepOutcome::PreviewReady { preview: vec![byte] }));
            assert_eq!(left_receipt.identity(), right_receipt.identity());
            assert_eq!(left_receipt.kind(), right_receipt.kind());
            left.acknowledge(left_receipt).unwrap();
            right.acknowledge(right_receipt).unwrap();
        }
        assert_eq!(left.take(actor, 109).unwrap().preview(), right.take(actor, 109).unwrap().preview());
        left.begin_close_actor(actor).unwrap();
        right.begin_close_actor(actor).unwrap();
        drive_progress_close(&mut left);
        drive_progress_close(&mut right);
    }

