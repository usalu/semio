use super::*;

#[test]
fn parametric_runs_have_their_own_lane_and_are_not_restarted_by_edits() {
    let run = definition().run.expect("a run");
    assert!(!run.mutating);
    assert_eq!(run.rebase, ToolRunRebasePolicy::Freeze);
    assert_ne!(definition().id, crate::tools::simulation::TOOL_ID);
}
