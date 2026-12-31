//! 🧪️ Shared-work admission, freshness and mailbox laws.

use semio_framework_tool_run::{ToolRunId, ToolRunIdentity, shared_work::*};

#[test]
fn subscription_binds_only_the_exact_instance_and_revision() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let run = ToolRunIdentity::new(ToolRunId { app_instance_id: row["runInstance"].as_u64().unwrap() as u32, run: 1 }, [row["runRevision"].as_u64().unwrap() as u8; 32]);
        let worker = SharedWorkIdentity { app_instance_id: row["workerInstance"].as_u64().unwrap() as u32, base_revision: [row["workerRevision"].as_u64().unwrap() as u8; 32], generation: 3, worker_id: 9 };
        assert_eq!(SharedWorkSubscription::bind(run, worker).is_some(), row["expected"].as_bool().unwrap(), "{}", row["id"]);
    }
}

#[test]
fn mailbox_coalesces_progress_and_delivers_terminal_once() {
    let run = ToolRunIdentity::new(ToolRunId { app_instance_id: 7, run: 2 }, [19; 32]);
    let worker = SharedWorkIdentity { app_instance_id: 7, base_revision: [19; 32], generation: 3, worker_id: 9 };
    let mut mailbox = SharedWorkMailbox::bind(run, worker).unwrap();
    let progress = SharedWorkUpdate { sequence: 1, stage: 2, completed: 3, total: Some(5), status: SharedWorkStatus::Running, reason: None };
    let terminal = SharedWorkUpdate { sequence: 2, completed: 5, status: SharedWorkStatus::Complete, ..progress };
    assert!(mailbox.publish(run, worker, progress));
    assert!(mailbox.publish(run, worker, terminal));
    assert!(!mailbox.publish(run, worker, SharedWorkUpdate { sequence: 3, ..progress }));
    assert_eq!(mailbox.take(), Some(terminal));
    assert_eq!(mailbox.take(), None);
    assert!(mailbox.is_closed());
    assert!(mailbox.detach());
}
#[test]
fn stale_progress_and_detached_or_terminal_observers_are_refused() {
    let run = ToolRunIdentity::new(ToolRunId { app_instance_id: 7, run: 2 }, [19; 32]);
    let worker = SharedWorkIdentity { app_instance_id: 7, base_revision: [19; 32], generation: 3, worker_id: 9 };
    let mut observer = SharedWorkSubscription::bind(run, worker).unwrap();
    assert!(!observer.accept(run.next_generation(), worker, 1, false));
    assert!(!observer.accept(run, SharedWorkIdentity { worker_id: 10, ..worker }, 1, false));
    assert!(observer.accept(run, worker, 1, false));
    assert!(!observer.accept(run, worker, 1, false));
    assert!(observer.accept(run, worker, 2, true));
    assert!(observer.is_closed());
    assert!(!observer.accept(run, worker, 3, false));
    assert!(observer.detach());
    assert!(!observer.detach());
}
