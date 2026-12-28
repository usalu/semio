//! 🧪️ Reversible supervisor admission pause laws.

use super::*;

#[tokio::test]
async fn run_pause_corpus_preserves_busy_rollback_and_reuse() {
    let supervisor = Arc::new(RetainedInferenceRunSupervisorV1::new());
    for row in include_str!("🔣️pause.csv").lines() {
        let (action, expected) = row.split_once(',').unwrap();
        match action {
            "rollback" => { let pause = supervisor.try_pause_runs().unwrap().unwrap(); assert!(supervisor.runs_paused()); assert!(!supervisor.resume_runs().unwrap()); drop(pause); }
            "commit" => { supervisor.try_pause_runs().unwrap().unwrap().commit(); }
            "resume" => { assert!(supervisor.resume_runs().unwrap()); }
            "busy" => {
                let control = Arc::new(InferenceOperationControlV1::new(1_000, 1_000).unwrap());
                let task = tokio::spawn(std::future::pending());
                supervisor.operations.lock().unwrap().insert("job".into(), RetainedInferenceRunV1 { key: InferenceRunKeyV1 { job_id: "job".into(), identity_digest: "identity".into(), run_epoch: 1 }, control, task });
                assert!(supervisor.try_pause_runs().unwrap().is_none());
                let operation = supervisor.operations.lock().unwrap().remove("job").unwrap();
                operation.task.abort();
            }
            _ => panic!("unknown case"),
        }
        match expected { "open" | "busy" => assert!(!supervisor.runs_paused()), "parked" => assert!(supervisor.runs_paused()), _ => panic!("unknown outcome") }
    }
    let pause = supervisor.try_pause_runs().unwrap().unwrap();
    assert!(supervisor.try_pause_runs().unwrap().is_none());
    drop(pause);
    assert!(supervisor.try_pause_runs().unwrap().is_some());
}

#[test]
fn run_pause_refuses_contended_and_closing_supervisors() {
    let supervisor = Arc::new(RetainedInferenceRunSupervisorV1::new());
    let operations = supervisor.operations.lock().unwrap();
    assert!(supervisor.try_pause_runs().unwrap().is_none());
    drop(operations);
    supervisor.closing.store(true, Ordering::Release);
    assert!(supervisor.try_pause_runs().unwrap().is_none());
}

#[test]
fn parked_supervisor_can_close_without_reopening_or_work() {
    let supervisor = Arc::new(RetainedInferenceRunSupervisorV1::new());
    assert!(!supervisor.runs_are_parked());
    assert!(!supervisor.finish_parked().unwrap());
    let pause = supervisor.try_pause_runs().unwrap().unwrap();
    assert!(!supervisor.runs_are_parked());
    pause.commit();
    assert!(supervisor.runs_are_parked());
    assert!(supervisor.finish_parked().unwrap());
    assert!(!supervisor.resume_runs().unwrap());
    assert!(supervisor.try_pause_runs().unwrap().is_none());
}

#[test]
fn ensure_runs_open_is_idempotent_and_preserves_a_provisional_pause() {
    let supervisor = Arc::new(RetainedInferenceRunSupervisorV1::new());
    assert!(supervisor.ensure_runs_open().unwrap());
    assert!(supervisor.ensure_runs_open().unwrap());
    let pause = supervisor.try_pause_runs().unwrap().unwrap();
    assert!(!supervisor.ensure_runs_open().unwrap());
    pause.commit();
    assert!(supervisor.ensure_runs_open().unwrap());
    assert!(supervisor.ensure_runs_open().unwrap());
    let operations = supervisor.operations.lock().unwrap();
    assert!(!supervisor.ensure_runs_open().unwrap());
    drop(operations);
    supervisor.closing.store(true, Ordering::Release);
    assert!(!supervisor.ensure_runs_open().unwrap());
}

#[test]
fn unused_open_supervisor_closes_without_disturbing_pause_state() {
    let supervisor = Arc::new(RetainedInferenceRunSupervisorV1::new());
    let pause = supervisor.try_pause_runs().unwrap().unwrap();
    assert!(!supervisor.finish_unpublished().unwrap());
    drop(pause);
    assert!(supervisor.finish_unpublished().unwrap());
    assert!(!supervisor.ensure_runs_open().unwrap());
    assert!(supervisor.try_pause_runs().unwrap().is_none());
    let parked = Arc::new(RetainedInferenceRunSupervisorV1::new());
    parked.try_pause_runs().unwrap().unwrap().commit();
    assert!(!parked.finish_unpublished().unwrap());
}
