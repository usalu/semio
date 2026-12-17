//! 🚦️ Retained-editor integration contracts over lower live command definitions.

use crate::*;

#[test]
fn live_tool_contracts_cover_every_live_id_without_retained_overlap() {
    assert_eq!(crate::NORM_LIVE_PUBLICATION_CONTRACTS.iter().map(|c| c.tool_id).collect::<Vec<_>>(), NORM_LIVE_TOOL_IDS);
    assert!(NORM_LIVE_TOOL_IDS.iter().all(|id| !crate::NORM_RETAINED_TOOL_IDS.contains(id)));
}

#[test]
fn every_editor_tool_id_is_declared_exactly_once_as_a_window_action_or_a_whole_artifact_command() {
    let mut declared: Vec<&str> = crate::NORM_EDITOR_ACTION_IDS.iter().chain(crate::NORM_EDITOR_COMMAND_IDS).copied().collect();
    declared.sort_unstable();
    let mut expected: Vec<&str> = crate::NORM_EDITOR_TOOL_IDS.to_vec();
    expected.sort_unstable();
    assert_eq!(declared, expected);
}

#[test]
fn the_editor_tool_ids_are_the_retained_ids_then_the_live_ids_with_matching_contracts() {
    let expected: Vec<&str> = crate::NORM_RETAINED_TOOL_IDS.iter().chain(crate::NORM_LIVE_TOOL_IDS).copied().collect();
    assert_eq!(crate::NORM_EDITOR_TOOL_IDS, expected.as_slice());
    let contracts: Vec<&str> = crate::NORM_EDITOR_PUBLICATION_CONTRACTS.iter().map(|contract| contract.tool_id).collect();
    assert_eq!(contracts, expected);
    for retained in crate::NORM_PUBLICATION_CONTRACTS {
        let editor = crate::NORM_EDITOR_PUBLICATION_CONTRACTS.iter().find(|contract| contract.tool_id == retained.tool_id).expect("retained contract is kept");
        assert_eq!(editor.lanes, retained.lanes);
    }
    for live in crate::NORM_LIVE_PUBLICATION_CONTRACTS {
        let editor = crate::NORM_EDITOR_PUBLICATION_CONTRACTS.iter().find(|contract| contract.tool_id == live.tool_id).expect("live contract is kept");
        assert!(live.lanes.iter().all(|lane| editor.lanes.contains(lane)));
    }
}


#[test]
fn cancel_evaluation_uses_the_originating_window_owner() {
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("cancel-owner.json")).unwrap();
    for row in rows {
        let verb = row["verb"].as_str().unwrap();
        let request = crate::cancel_evaluation_request(verb, row["window"].as_str());
        assert_eq!(crate::norm_requires_current_snapshot(verb), row["requiresCurrentSnapshot"].as_bool().unwrap(), "{row}");
        assert_eq!(request.as_ref().map(semio_s_plugin_norm_compliance::LiveRequest::owner), row["owner"].as_str(), "{row}");
    }
}
