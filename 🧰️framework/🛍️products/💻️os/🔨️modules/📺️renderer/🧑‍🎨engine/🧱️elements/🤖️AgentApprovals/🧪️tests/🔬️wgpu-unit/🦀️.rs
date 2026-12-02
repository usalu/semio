//! 🧪️ wgpu `🤖️AgentApprovals` unit tests — summary parsing (ported truth table), the open/dismiss
//! rule, the control-id contract the shell's hit handler depends on, and the modal's geometry.

use super::*;
use crate::agent_bridge::{AgentBridgeState, GatewayToShell};
use semio_ui_theme::Theme;

/// 🧾️ The shared summary corpus — the same file the React `parseApprovalSummary` asserts against,
/// read at compile time so a moved fixture is a build error, not a skipped test.
const SUMMARY_FIXTURE: &str = include_str!("../🧫️fixtures/🛡️summary/🔣️.json");

fn parked(id: &str, summary: &str) -> PendingAgentApproval {
    PendingAgentApproval { approval_id: id.into(), summary: summary.into(), requested_at_ms: 0.0 }
}

/// 🧾️ Every row of the shared fixture, parsed on THIS bank exactly as the React bank parses it.
#[test]
fn the_shared_summary_fixture_parses_identically_on_this_bank() {
    let fixture: serde_json::Value = serde_json::from_str(SUMMARY_FIXTURE).expect("the shared summary fixture is JSON");
    for row in ["rich", "plainText", "legacyWithoutTheNewFields"] {
        let case = &fixture[row];
        let parsed = parse_approval_summary(case["summary"].as_str().expect("every row carries a wire summary"));
        let expected = &case["parsed"];
        let text = |field: &str| expected[field].as_str().map(str::to_string);
        assert_eq!(parsed.capability_id, text("capabilityId"), "{row}: capabilityId");
        assert_eq!(parsed.capability_title, text("capabilityTitle"), "{row}: capabilityTitle");
        assert_eq!(parsed.description, text("description"), "{row}: description");
        assert_eq!(parsed.artifact_kind, text("artifactKind"), "{row}: artifactKind");
        assert_eq!(Some(parsed.diff_summary.clone()), text("diffSummary"), "{row}: diffSummary");
        assert_eq!(parsed.risk.map(|risk| risk.as_str().to_string()), text("risk"), "{row}: risk");
        assert_eq!(parsed.requested_by, text("requestedBy"), "{row}: requestedBy");
        assert_eq!(parsed.timeout_ms, expected["timeoutMs"].as_u64(), "{row}: timeoutMs");
    }
    assert_eq!(parse_approval_summary(fixture["unusableTimeout"]["summary"].as_str().expect("row")).timeout_ms, None, "a non-positive timeout is nothing to count down");
}

/// ⏱️ The countdown is a duration from arrival, never a wall clock, and it floors at zero.
#[test]
fn the_countdown_counts_from_arrival_and_never_goes_negative() {
    assert_eq!(approval_seconds_remaining(Some(120_000), 1_000.0, 1_000.0), Some(120));
    assert_eq!(approval_seconds_remaining(Some(120_000), 1_000.0, 61_000.0), Some(60));
    assert_eq!(approval_seconds_remaining(Some(120_000), 1_000.0, 999_000.0), Some(0));
    assert_eq!(approval_seconds_remaining(None, 1_000.0, 1_000.0), None);
}

#[test]
fn a_plain_text_summary_becomes_the_diff_summary() {
    let parsed = parse_approval_summary("translate selection by (1,0,0)");
    assert_eq!(parsed.diff_summary, "translate selection by (1,0,0)");
    assert!(parsed.capability_id.is_none());
    assert!(parsed.risk.is_none());
    assert!(parsed.requested_by.is_none());
}

#[test]
fn a_rich_json_summary_yields_capability_diff_risk_and_requester() {
    let parsed = parse_approval_summary(r#"{"capabilityId":"artifact.mutate","diffSummary":"+3 −1","risk":"high","requestedBy":"agent:local"}"#);
    assert_eq!(parsed.capability_id.as_deref(), Some("artifact.mutate"));
    assert_eq!(parsed.diff_summary, "+3 −1");
    assert_eq!(parsed.risk, Some(ApprovalRisk::High));
    assert_eq!(parsed.requested_by.as_deref(), Some("agent:local"));
}

#[test]
fn json_without_any_rich_field_stays_the_plain_text_fallback() {
    let summary = r#"{"diffSummary":"only a diff"}"#;
    let parsed = parse_approval_summary(summary);
    assert_eq!(parsed.diff_summary, summary, "the React twin only takes the rich shape when one of capability/risk/requestedBy is present");
    assert!(parsed.capability_id.is_none());
}

#[test]
fn malformed_json_and_arrays_never_blank_the_dialog() {
    assert_eq!(parse_approval_summary("{not json").diff_summary, "{not json");
    assert_eq!(parse_approval_summary(r#"["a","b"]"#).diff_summary, r#"["a","b"]"#);
    assert_eq!(parse_approval_summary("").diff_summary, "");
}

#[test]
fn an_unknown_risk_word_is_dropped_rather_than_guessed() {
    let parsed = parse_approval_summary(r#"{"capabilityId":"c","risk":"catastrophic"}"#);
    assert_eq!(parsed.capability_id.as_deref(), Some("c"));
    assert_eq!(parsed.risk, None);
}

#[test]
fn the_modal_opens_purely_from_a_non_empty_queue() {
    let mut model = AgentApprovalsModel::default();
    assert!(!model.is_open(&[]));
    let queue = vec![parked("appr_1", "s")];
    model.observe(&queue);
    assert!(model.is_open(&queue));
}

#[test]
fn a_dismissed_modal_reopens_on_a_newly_arrived_request() {
    let mut model = AgentApprovalsModel::default();
    let one = vec![parked("appr_1", "s")];
    model.observe(&one);
    model.dismiss();
    assert!(!model.is_open(&one));
    let two = vec![parked("appr_1", "s"), parked("appr_2", "t")];
    model.observe(&two);
    assert!(model.is_open(&two), "a newly arrived approval must re-open the dialog");
}

#[test]
fn an_emptied_queue_closes_the_modal_without_a_dismissal() {
    let mut model = AgentApprovalsModel::default();
    let one = vec![parked("appr_1", "s")];
    model.observe(&one);
    assert!(model.is_open(&one));
    model.observe(&[]);
    assert!(!model.is_open(&[]));
}

#[test]
fn decision_control_ids_round_trip_for_every_decision() {
    for decision in ApprovalDecision::ALL {
        let id = approval_decision_control_id("appr_1", decision);
        assert_eq!(parse_approval_decision_control_id(&id), Some(("appr_1".to_string(), decision)));
    }
    assert_eq!(parse_approval_decision_control_id("shell.dialog.x.confirm"), None);
    assert_eq!(parse_approval_decision_control_id(APPROVALS_CLOSE_CONTROL_ID), None);
}

#[test]
fn a_simulated_frame_through_the_bridge_produces_a_modal_whose_buttons_resolve_it() {
    let mut bridge = AgentBridgeState::default();
    let mut model = AgentApprovalsModel::default();
    let summary = r#"{"capabilityId":"artifact.mutate","diffSummary":"+3 −1","risk":"medium","requestedBy":"agent:local"}"#;
    bridge.apply_encoded_frame(&GatewayToShell::ApprovalRequested { approval_id: "appr_1".into(), summary: summary.into() }.encode(), 0.0).expect("frame decodes");
    model.observe(&bridge.pending_approvals);
    assert!(model.is_open(&bridge.pending_approvals));

    let parsed = parse_approval_summary(&bridge.pending_approvals[0].summary);
    assert_eq!(approval_row_line_count(&parsed), 5, "subject + diff + requestedBy + risk + countdown");

    let theme = Theme::dark();
    let heights = vec![approval_row_height(&parsed, approvals_modal_width(1280.0, &theme) - 2.0 * theme.padding_standard, &theme)];
    let modal = approvals_modal_rect(1280.0, 800.0, &heights, &theme);
    let list = approvals_list_rect(modal, &theme);
    assert!(modal.w <= APPROVALS_MODAL_WIDTH);
    assert!(list.y >= modal.y && list.y + list.h <= modal.y + modal.h + 0.01);

    let row = Rect::new(list.x, list.y, list.w, heights[0]);
    let buttons = approval_decision_rects(row, &theme);
    assert_eq!(buttons.map(|(decision, _)| decision), ApprovalDecision::ALL);
    for (_, rect) in buttons {
        assert!(rect.y >= row.y && rect.y + rect.h <= row.y + row.h + 0.01, "every decision button stays inside its row");
    }

    let (approval_id, decision) = parse_approval_decision_control_id(&approval_decision_control_id("appr_1", ApprovalDecision::Session)).expect("decision id parses");
    bridge.resolve_approval(&approval_id, decision, None);
    assert!(!bridge.has_pending_approvals());
    model.observe(&bridge.pending_approvals);
    assert!(!model.is_open(&bridge.pending_approvals));
}

#[test]
fn the_modal_never_exceeds_a_small_viewport() {
    let theme = Theme::dark();
    let heights = vec![200.0; 12];
    let modal = approvals_modal_rect(360.0, 240.0, &heights, &theme);
    assert!(modal.w <= 360.0 && modal.h <= 240.0);
    assert!(modal.x >= 0.0 && modal.y >= 0.0);
}

#[test]
fn narrow_decision_rows_fit_every_label_and_keep_disjoint_targets() {
    let fixture: serde_json::Value = serde_json::from_str(SUMMARY_FIXTURE).unwrap();
    let parsed = parse_approval_summary("Translate selection");
    let theme = Theme::dark();
    for case in fixture["decisionLayouts"].as_array().unwrap() {
        let width = case["rowWidth"].as_f64().unwrap() as f32;
        let columns = case["columns"].as_u64().unwrap() as usize;
        let row = Rect::new(8.0, 12.0, width, approval_row_height(&parsed, width, &theme));
        let buttons = approval_decision_rects(row, &theme);
        assert_eq!(buttons.iter().take_while(|(_, rect)| rect.y == buttons[0].1.y).count(), columns);
        for (index, (decision, rect)) in buttons.iter().enumerate() {
            assert!(rect.x >= row.x && rect.x + rect.w <= row.x + row.w + 0.01);
            assert!(rect.y >= row.y + approval_row_line_count(&parsed) as f32 * theme.font_size_small * 1.6);
            assert!(rect.y + rect.h <= row.y + row.h);
            for locale in [Locale::En, Locale::De] {
                assert!(!approvals_decision_label(*decision, locale).is_empty());
            }
            for (_, other) in &buttons[..index] {
                assert!(rect.x >= other.x + other.w || rect.y >= other.y + other.h);
            }
        }
        let last = buttons.last().unwrap().1;
        assert!((last.x + last.w - row.x - row.w).abs() < 0.01);
    }
}

#[test]
fn risk_badges_take_three_distinct_theme_tokens_and_both_locales() {
    let theme = Theme::dark();
    assert_eq!(ApprovalRisk::Low.color(&theme), theme.accent);
    assert_eq!(ApprovalRisk::Medium.color(&theme), theme.warning);
    assert_eq!(ApprovalRisk::High.color(&theme), theme.error);
    assert_eq!(ApprovalRisk::High.label(Locale::En), "High");
    assert_eq!(ApprovalRisk::High.label(Locale::De), "Hoch");
    assert_eq!(approvals_decision_label(ApprovalDecision::Session, Locale::De), "Für Sitzung genehmigen");
}

/// 📝️ The affordance lines of every shared-fixture row, in both locales, are exactly what the React
/// `AgentApprovalAffordance` renders for it — and the painted row reserves exactly that many lines.
#[test]
fn the_affordance_lines_match_the_shared_fixture_in_both_locales() {
    let fixture: serde_json::Value = serde_json::from_str(SUMMARY_FIXTURE).expect("the shared summary fixture is JSON");
    for case in fixture["affordance"].as_array().expect("affordance rows") {
        let row = case["row"].as_str().expect("row name");
        let parsed = parse_approval_summary(fixture[row]["summary"].as_str().expect("wire summary"));
        let seconds_left = case["secondsLeft"].as_u64();
        for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
            let expected: Vec<&str> = case[key].as_array().expect("locale lines").iter().map(|line| line.as_str().expect("line")).collect();
            let lines = approval_row_lines(&parsed, seconds_left, locale);
            assert_eq!(lines.iter().map(|line| line.text.as_str()).collect::<Vec<_>>(), expected, "{row} {key} at {seconds_left:?}");
            assert_eq!(lines.len(), approval_row_line_count(&parsed), "{row}: the row reserves every line it paints");
        }
    }
}
