//! 🚦️ Cancellation gate law for both preview targets.
use super::*;

pub fn close_flow_session(session: &mut FlowEvalSession) {
    session.begin_close();
    while !session.terminal_is_empty() {
        let copy = session.next_close_copy_byte_demand().expect("cold session copy demand");
        let grant = semio_framework_value::retained_clone::RetainedCloneGrant {
            maximum_items: 1,
            maximum_copy_bytes: copy,
            maximum_capacity_bytes: session.next_close_capacity_byte_demand(copy).expect("cold session capacity demand"),
            maximum_release_bytes: session.next_close_release_byte_demand().expect("cold session release demand"),
            maximum_depth: session.next_close_depth_demand().expect("cold session depth demand").max(1),
        };
        if let Err(error) = session.close_step_cold(grant) {
            panic!("cold session close refused: {:?}", error.kind);
        }
    }
}

#[test]
fn cancellation_blocks_new_hops_for_each_target() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/⏯️preview-eval-run.json")).unwrap();
    for target in law["cancellationGate"]["targets"].as_array().unwrap().iter().map(|target| match target.as_str().unwrap() { "document" => PreviewEvalTarget::Document, "generation" => PreviewEvalTarget::Generation, other => panic!("unknown target {other}") }) {
        let mut document = FlowEvalSession::new();
        let mut generation = FlowEvalSession::new();
        let mut sessions = PreviewEvalSessions { document: &mut document, generation: &mut generation };
        let grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 1048576, maximum_capacity_bytes: 1048576, maximum_release_bytes: 1048576, maximum_depth: 128 };
        sessions.get_mut(target).cancel_preview_evaluation("preview", grant).unwrap();
        let windows = vec![("preview".to_string(), "generation2d-preview", target)];
        assert_eq!(law["cancellationGate"]["whileDraining"], "wait");
        assert_eq!(next_preview_eval_hop(&sessions, &windows), PreviewEvalHop::Wait);
        close_flow_session(&mut document);
        close_flow_session(&mut generation);
    }
}
