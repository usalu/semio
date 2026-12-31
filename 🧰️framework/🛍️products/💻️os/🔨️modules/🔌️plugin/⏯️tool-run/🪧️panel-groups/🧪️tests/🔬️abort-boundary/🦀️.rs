//! 🛑️ The panel and lifecycle agree on cancellation at the actual publication boundary.
use super::*;
use store::os_store::one_item_publication::ArtifactStoreOneItemPublicationPhase as Phase;

#[test]
fn abort_control_matches_the_publication_boundary() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🛑️abort.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let state = match row["state"].as_str().unwrap() { "running" => ToolRunState::Running, "finalizing" => ToolRunState::Finalizing, _ => panic!("unknown state") };
        let phase = match row["phase"].as_str() {
            None => None,
            Some("preparing") => Some(Phase::Preparing),
            Some("preparingCursor") => Some(Phase::PreparingCursor),
            Some("preflightingCommit") => Some(Phase::PreflightingCommit),
            Some("publishing") => Some(Phase::Publishing),
            Some("awaitingAck") => Some(Phase::AwaitingAck),
            Some("closing") => Some(Phase::Closing),
            Some("complete") => Some(Phase::Complete),
            Some("fault") => Some(Phase::Fault),
            _ => panic!("unknown phase"),
        };
        let publishing = tool_run_abort_publishing(row["published"].as_bool().unwrap(), phase);
        let expected = row["enabled"].as_bool().unwrap();
        assert_eq!(panel_action_legal(ToolRunAction::Abort, state, publishing), expected);
        let slot = ToolRunSlot { run: 1, generation: 1, state };
        assert_eq!(ToolRunMachine::apply(Some(slot), ToolRunEvent::Abort { run: 1, generation: 1, publishing }).is_ok(), expected);
    }
    assert!(panel_action_legal(ToolRunAction::Abort, ToolRunState::Finalizing, false));
    let slot = ToolRunSlot { run: 1, generation: 1, state: ToolRunState::Finalizing };
    assert!(ToolRunMachine::apply(Some(slot), ToolRunEvent::Abort { run: 1, generation: 1, publishing: true }).is_err());
}
