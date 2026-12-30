//! 🧪️ Unit tests of the checks window; scenarios in [`🥒️.feature`](🥒️.feature). The independent oracles are `serde_json` for the projected tree and `std` sorting for the order.

use super::{check_row_label, part_text};
use crate::*;
use semio_s_plugin_norm_compliance::{AnnexChoice, LocalizedCopy, SubjectRef};

fn check(id: &str, part: &str, section: &str, entity: &str, utilization: f64, status: CheckStatus) -> CheckResult {
    let mut builder = CheckResult::assess(id, part, ClauseId::new("EN 1993", "1-1", section), SubjectRef::new(entity, format!("members[{entity}].tM"), LocalizedCopy::new(format!("Member {entity}"), format!("Stab {entity}"))), LocalizedCopy::new(format!("check {id}"), format!("Nachweis {id}")))
        .utilization(Quantity::new(QuantityKind::Length, utilization * 0.0125), Quantity::new(QuantityKind::Length, 0.0125))
        .explanation(LocalizedCopy::new("explained", "erläutert"))
        .annex(AnnexChoice::De);
    if status == CheckStatus::Fail {
        builder = builder.remedy(Remedy::at_least(SubjectRef::new(entity, format!("members[{entity}].tM"), LocalizedCopy::new("t", "t")), Quantity::length_m(0.012), Quantity::length_m(0.022), LocalizedCopy::new("Increase thickness", "Dicke erhöhen")));
    }
    builder.status(status).build()
}

fn report() -> CheckReport {
    let mut report = CheckReport::default();
    report.push(check("a", "ULS", "6.2.9", "B1", 0.64, CheckStatus::Pass));
    report.push(check("b", "ULS", "6.2.10", "B2", 1.12, CheckStatus::Fail));
    report.push(check("c", "SLS", "7.2", "B1", 0.95, CheckStatus::Warning));
    report.push(check("d", "SLS", "7.3", "B3", 0.0, CheckStatus::NotApplicable));
    report
}

fn project(node: BuiltNode) -> String {
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("project the checks tree")
}

fn render(report: &CheckReport, state: &ChecksViewState, spec: &ChecksWindowSpec, locale: Locale) -> String {
    project(render_checks_with(report, state, spec, &TreeWindows::unhosted(), locale).expect("checks window"))
}

#[test]
fn the_bar_encodes_value_band_and_the_hundred_percent_tick_with_patterns() {
    assert_eq!(utilisation_bar_text(CheckStatus::Pass, 0.64), "██████░░░░┃░░");
    assert_eq!(utilisation_bar_text(CheckStatus::Warning, 0.9), "▓▓▓▓▓▓▓▓▓░┃░░");
    assert_eq!(utilisation_bar_text(CheckStatus::Fail, 5.0), "▒▒▒▒▒▒▒▒▒▒┃▒▒");
    assert_eq!(utilisation_bar_text(CheckStatus::NotApplicable, 0.0), "············");
    assert_eq!(UtilisationBand::of(CheckStatus::Pass, 1.01), UtilisationBand::Over);
    assert_eq!(UtilisationBand::of(CheckStatus::UnverifiedBasis, 0.5), UtilisationBand::Unverified);
    assert_eq!(status_glyph_text(CheckStatus::UnverifiedBasis, Locale::En), "? Unverified basis");
    assert_eq!(status_glyph_text(CheckStatus::UnverifiedBasis, Locale::De), "? Ungeprüfte Grundlage");
    let fills: std::collections::HashSet<char> = [UtilisationBand::Within, UtilisationBand::Warning, UtilisationBand::Over, UtilisationBand::NotApplicable, UtilisationBand::Unverified].iter().map(|band| band.fill()).collect();
    assert_eq!(fills.len(), 5, "every band has its own pattern");
}

#[test]
fn percent_and_quantities_use_the_locale_decimal_separator() {
    assert_eq!(utilisation_percent_text(0.64, Locale::En), "64 %");
    assert_eq!(utilisation_percent_text(0.056, Locale::En), "5.6 %");
    assert_eq!(utilisation_percent_text(0.056, Locale::De), "5,6 %");
    assert_eq!(utilisation_percent_text(1.0e6, Locale::De), "> 9999 %");
    for (ratio, shown) in [(1.0, "100 %"), (1.0 + 1e-12, "100 %"), (1.0001, "100,1 %"), (1.004, "100,4 %"), (1.0049, "100,5 %"), (1.006, "101 %"), (0.996, "100 %")] {
        assert_eq!(utilisation_percent_text(ratio, Locale::De), shown, "{ratio}");
    }
    assert_eq!(quantity_text(&Quantity::length_m(0.0123), Locale::En), "12.3 mm");
    assert_eq!(quantity_text(&Quantity::length_m(0.0123), Locale::De), "12,3 mm");
}

#[test]
fn view_state_round_trips_and_rejects_unknown_wire_values() {
    let state = ChecksViewState { grouping: ChecksGrouping::Clause, sort: ChecksSort::Title, filter: ChecksFilter { pass: false, query: "b1".into(), ..ChecksFilter::default() }, ..ChecksViewState::default() };
    assert_eq!(ChecksViewState::decode(&state.encode()), Some(state));
    assert_eq!(ChecksViewState::decode("grouping=zone"), None);
    assert_eq!(ChecksViewState::decode("status=x"), None);
    assert_eq!(ChecksViewState::decode("nonsense"), None);
}

#[test]
fn clauses_order_naturally_and_read_in_both_languages() {
    let (nine, ten) = (ClauseId::new("EN 1993", "1-1", "6.2.9"), ClauseId::new("EN 1993", "1-1", "6.2.10"));
    assert_eq!(clause_order(&nine, &ten), std::cmp::Ordering::Less);
    assert_eq!(clause_text(&nine, Locale::En), "EN 1993 1-1 §6.2.9");
    assert_eq!(clause_text(&nine, Locale::De), "EN 1993 1-1 Abschn. 6.2.9");
}

#[test]
fn worst_first_plan_matches_a_std_sort_and_groups_by_entity() {
    let report = report();
    let groups = plan_checks(&report, &ChecksViewState::default(), Locale::En);
    let keys: Vec<&str> = groups.iter().map(|group| group.key.as_str()).collect();
    assert_eq!(keys, ["B2", "B1", "B3"]);
    let mut expected: Vec<usize> = vec![0, 2];
    expected.sort_by(|a, b| report.checks[*b].utilization.partial_cmp(&report.checks[*a].utilization).unwrap());
    assert_eq!(groups[1].rows, expected);
    assert_eq!(groups[1].counts, [1, 1, 0, 0, 0]);
}

#[test]
fn filters_by_status_and_query_and_groups_by_part_or_clause() {
    let report = report();
    let failing = ChecksViewState { filter: ChecksFilter { pass: false, warning: false, not_applicable: false, ..ChecksFilter::default() }, ..ChecksViewState::default() };
    assert_eq!(plan_checks(&report, &failing, Locale::En).iter().flat_map(|group| group.rows.clone()).collect::<Vec<_>>(), [1]);
    let query = ChecksViewState { filter: ChecksFilter { query: "stab b3".into(), ..ChecksFilter::default() }, ..ChecksViewState::default() };
    assert_eq!(plan_checks(&report, &query, Locale::De).iter().flat_map(|group| group.rows.clone()).collect::<Vec<_>>(), [3]);
    let by_part = ChecksViewState { grouping: ChecksGrouping::Part, sort: ChecksSort::ReportOrder, ..ChecksViewState::default() };
    assert_eq!(plan_checks(&report, &by_part, Locale::En).iter().map(|group| group.key.clone()).collect::<Vec<_>>(), ["ULS", "SLS"]);
    let by_clause = ChecksViewState { grouping: ChecksGrouping::Clause, sort: ChecksSort::ClauseOrder, ..ChecksViewState::default() };
    assert_eq!(plan_checks(&report, &by_clause, Locale::En)[0].rows, [0, 1, 2, 3]);
}

#[test]
fn a_check_selects_its_entity_and_field_path() {
    let report = report();
    assert_eq!(check_selection(&report.checks[1]), Some(CheckSelection { entity_id: "B2".into(), path: "members[B2].tM".into() }));
    let mut whole = report.checks[0].clone();
    whole.subject = SubjectRef::whole(LocalizedCopy::new("All", "Alle"));
    assert_eq!(check_selection(&whole), None);
}

#[test]
fn rows_carry_glyph_text_bar_and_status_beyond_colour_in_both_languages() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let report = report();
    let en = render(&report, &ChecksViewState::default(), &ChecksWindowSpec::default(), Locale::En);
    let de = render(&report, &ChecksViewState::default(), &ChecksWindowSpec::default(), Locale::De);
    for glyph in ["✓", "⚠", "✗", "∅", "┃"] {
        assert!(en.contains(glyph), "{glyph}: {en}");
    }
    assert!(en.contains("Does not comply") && de.contains("Nicht erfüllt"), "{en}\n{de}");
    assert!(en.contains("EN 1993 1-1 §6.2.10") && de.contains("Abschn. 6.2.10"), "{de}");
    assert!(en.contains("Increase thickness") && de.contains("Dicke erhöhen"));
    assert!(de.contains("1,12") || de.contains("112 %"), "{de}");
    assert!(en.contains("rogress"), "worst-utilisation progress node: {en}");
    let parsed: serde_json::Value = serde_json::from_str(&en).expect("valid json");
    assert!(parsed.is_object());
}

#[test]
fn a_row_that_compared_nothing_shows_a_dash_and_no_percentage() {
    let base = || CheckResult::assess("a", "Part", ClauseId::new("EN 1993", "1-1", "1"), SubjectRef::new("B1", "members[B1].tM", LocalizedCopy::new("Member B1", "Stab B1")), LocalizedCopy::new("Title", "Titel")).annex(AnnexChoice::De);
    let depth = Quantity::new(QuantityKind::Dimensionless, 64.0);
    for (row, rated) in [(base().informative(depth).build(), false), (base().evidence_only(CheckStatus::UnverifiedBasis).build(), false), (check("a", "Part", "1", "B1", 0.0, CheckStatus::Fail), true)] {
        for locale in [Locale::En, Locale::De] {
            let label = check_row_label(&row, locale);
            assert_eq!((label.contains('%'), label.contains('—')), (rated, !rated), "{label}");
        }
    }
}

/// 🕳️ A row that compared nothing gives its reason instead of `0 / 0`, however long the reason is.
#[test]
fn a_row_that_compared_nothing_says_why_and_a_long_reason_never_refuses_the_window() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    for (length, reason) in [(1, "No fire load is entered.".to_owned()), (400, "No fire load is entered. ".repeat(400))] {
        let mut report = CheckReport::default();
        let mut open = check("fire", "ULS", "4.3", "C1", 0.0, CheckStatus::UnverifiedBasis);
        open.explanation = LocalizedCopy::new(reason.clone(), reason);
        report.push(open);
        let shown = render(&report, &ChecksViewState::default(), &ChecksWindowSpec::default(), Locale::En);
        assert!(shown.contains("No fire load is entered."), "{length}: {shown}");
        assert!(!shown.contains("0 mm / "), "{length}: {shown}");
    }
}

#[test]
fn groups_parts_and_the_overall_bar_show_a_percentage_only_when_something_was_compared() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let base = |id: &str| CheckResult::assess(id, "Part", ClauseId::new("EN 1993", "1-1", "1"), SubjectRef::new("B1", "members[B1].tM", LocalizedCopy::new("Member B1", "Stab B1")), LocalizedCopy::new("Title", "Titel")).annex(AnnexChoice::De);
    let mut report = CheckReport::default();
    report.push(base("info").informative(Quantity::new(QuantityKind::Dimensionless, 64.0)).build());
    report.push(base("open").evidence_only(CheckStatus::UnverifiedBasis).build());
    let worst = |report: &CheckReport| plan_checks(report, &ChecksViewState::default(), Locale::En)[0].worst;
    let shown = |report: &CheckReport, locale| render(report, &ChecksViewState::default(), &ChecksWindowSpec::default(), locale);
    assert_eq!(worst(&report), None);
    for locale in [Locale::En, Locale::De] {
        assert!(!shown(&report, locale).contains('%') && shown(&report, locale).contains("· u —"));
    }
    report.push(check("zero", "Part", "1", "B1", 0.0, CheckStatus::Pass));
    assert_eq!(worst(&report), Some(0.0));
    assert!(shown(&report, Locale::En).contains("· u 0.0 %") && shown(&report, Locale::De).contains("· u 0,0 %"));
}

#[test]
fn a_check_that_compared_nothing_is_spoken_without_a_number() {
    for row in include_str!("🔣️spoken-uncompared.tsv").lines().skip(1) {
        let fields: Vec<_> = row.split('\t').collect();
        let status = match fields[0] {
            "Pass" => CheckStatus::Pass,
            "Fail" => CheckStatus::Fail,
            "NotApplicable" => CheckStatus::NotApplicable,
            "Warning" => CheckStatus::Warning,
            _ => CheckStatus::UnverifiedBasis,
        };
        let check = CheckResult::assess("open", "Part", ClauseId::new("EN", "", ""), SubjectRef::new("B", "members[B]", LocalizedCopy::new("Beam", "Stab")), LocalizedCopy::new("Bending", "Biegung")).evidence_only(status).build();
        for (locale, spoken) in [(Locale::En, fields[1]), (Locale::De, fields[2])] {
            let name = check_accessible_name(&check, locale);
            assert!(name.contains(spoken) && !name.contains('%') && !name.contains("0.000") && !name.contains("0,000"), "{}: {name}", fields[0]);
        }
    }
}

#[test]
fn check_status_and_summary_verdict_are_independent_of_displayed_utilization() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    for row in include_str!("🔣️verdicts.tsv").lines().skip(1) {
        let fields: Vec<_> = row.split('\t').collect();
        let status = match fields[0] {
            "Pass" => CheckStatus::Pass,
            "UnverifiedBasis" => CheckStatus::UnverifiedBasis,
            "Fail" => CheckStatus::Fail,
            _ => panic!("unexpected status"),
        };
        let mut report = CheckReport::default();
        report.push(check("a", "Part", "1", "B1", fields[1].parse().unwrap(), status));
        assert!(check_row_label(&report.checks[0], Locale::En).starts_with(fields[2]));
        for (locale, verdict) in [(Locale::En, fields[3]), (Locale::De, fields[4])] {
            let tree = render(&report, &ChecksViewState::default(), &ChecksWindowSpec::default(), locale);
            assert!(tree.contains(verdict), "{tree}");
            if status == CheckStatus::UnverifiedBasis {
                assert!(tree.contains("?1"), "{tree}");
                assert!(tree.contains("? Part"), "{tree}");
            }
        }
    }
}

#[test]
fn selection_and_remedy_actions_are_bound_only_for_an_editor_controller() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let report = report();
    let viewer = render(&report, &ChecksViewState::default(), &ChecksWindowSpec::default(), Locale::En);
    assert!(!viewer.contains("setSelectedCheckId") && !viewer.contains("applyRemedy"), "{viewer}");
    let editor = render(&report, &ChecksViewState { selected: Some(1), ..ChecksViewState::default() }, &ChecksWindowSpec { controller_id: Some("s.norm.x@1/*#editor"), ..ChecksWindowSpec::default() }, Locale::En);
    assert!(editor.contains("setSelectedCheckId") && editor.contains("applyRemedy"), "{editor}");
}

#[test]
fn entity_groups_pick_the_raw_entity_id_in_the_interaction_domain() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let spec = ChecksWindowSpec { controller_id: Some("s.norm.x@1/*#editor"), interaction_domain: Some("norm.x"), ..ChecksWindowSpec::default() };
    let json = render(&report(), &ChecksViewState::default(), &spec, Locale::En);
    assert!(json.contains("\"B2\"") && json.contains("entity") && json.contains("norm.x"), "{json}");
    let by_part = render(&report(), &ChecksViewState { grouping: ChecksGrouping::Part, ..ChecksViewState::default() }, &spec, Locale::En);
    assert!(!by_part.contains("\"granularity\""), "{by_part}");
}

#[test]
fn optional_controls_cancel_and_clause_links_appear_only_when_declared() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let plain = ChecksWindowSpec { controller_id: Some("s.norm.x@1/*#editor"), ..ChecksWindowSpec::default() };
    let declared = ChecksWindowSpec { actions: ChecksActions { view_controls: true, clause_links: true, cancel_evaluation: true }, ..plain };
    let state = ChecksViewState { pending: Some(ChecksPending { completed: 2, total: 9 }), ..ChecksViewState::default() };
    let without = render(&report(), &state, &plain, Locale::En);
    let with = render(&report(), &state, &declared, Locale::En);
    for action in ["setChecksView", "cancelEvaluation", "openClause"] {
        assert!(!without.contains(action) && with.contains(action), "{action}");
    }
    assert!(with.contains("2 / 9"));
}

#[test]
fn the_table_twin_lines_up_with_the_checks() {
    let report = report();
    assert_eq!(report_table_rows(&report, Locale::En).len(), report.checks.len());
    assert_eq!(report_table_columns(Locale::De).len(), report_table_rows(&report, Locale::De)[0].len());
}

#[test]
fn remedy_chips_of_live_editors_trigger_ghost_previews_and_a_clear_row() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let live = render(&report(), &ChecksViewState { selected: Some(1), ..ChecksViewState::default() }, &ChecksWindowSpec { controller_id: Some("s.norm-eurocode-structural.en1993@1/*#editor"), ..ChecksWindowSpec::default() }, Locale::En);
    assert!(live.contains("previewRemedy") && live.contains("clearPreview") && live.contains("Preview"), "{live}");
    let german = render(&report(), &ChecksViewState { selected: Some(1), ..ChecksViewState::default() }, &ChecksWindowSpec { controller_id: Some("s.norm-eurocode-structural.en1993@1/*#editor"), ..ChecksWindowSpec::default() }, Locale::De);
    assert!(german.contains("Vorschau"), "{german}");
    let other = render(&report(), &ChecksViewState { selected: Some(1), ..ChecksViewState::default() }, &ChecksWindowSpec { controller_id: Some("s.norm.x@1/*#editor"), ..ChecksWindowSpec::default() }, Locale::En);
    assert!(!other.contains("previewRemedy") && other.contains("applyRemedy"), "{other}");
    assert!(controller_is_live("s.norm-eurocode.en1990@1/*#editor") && !controller_is_live("s.norm-energy.din4108@1/*#editor"));
}

#[test]
fn the_checks_window_publishes_a_table_and_one_row_node_per_listed_check_in_both_languages() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    use crate::accessibility::published_nodes::published;
    let report = report();
    let state = ChecksViewState { selected: Some(1), ..ChecksViewState::default() };
    let spec = ChecksWindowSpec { interaction_domain: Some("norm.checks-nodes-test"), ..ChecksWindowSpec::default() };
    for locale in [Locale::En, Locale::De] {
        render_checks_with(&report, &state, &spec, &TreeWindows::unhosted(), locale).expect("checks window");
        let nodes = published("checks", "norm.checks-nodes-test");
        assert_eq!(nodes, check_window_nodes(&report, &state, locale));
        assert_eq!(nodes.len(), 1 + report.checks.len());
        assert_eq!((nodes[0].node.role, nodes[0].node.name.as_str()), ("table", if locale == Locale::De { "Nachweise" } else { "Checks" }));
        let rows: Vec<_> = nodes[1..].iter().collect();
        assert!(rows.iter().all(|n| n.node.role == "row" && n.depth == 1 && n.node.missing_required().is_empty()));
        assert_eq!(rows.iter().map(|n| n.node.position).collect::<Vec<_>>(), (1..=report.checks.len()).map(|p| Some((p, report.checks.len()))).collect::<Vec<_>>());
        for check in &report.checks {
            let node = nodes.iter().find(|n| n.key == format!("check:{}", check.id)).expect("a row per check");
            let title = if locale == Locale::De { &check.title.de } else { &check.title.en };
            assert!(node.node.name.starts_with(title.as_str()), "{}", node.node.name);
            assert_eq!(node.node.description.as_deref(), Some(clause_text(&check.clause, locale).as_str()));
        }
        assert_eq!(nodes.iter().filter(|n| n.node.selected == Some(true)).count(), 1);
        assert_eq!(nodes.iter().find(|n| n.node.selected == Some(true)).map(|n| n.key.as_str()), Some("check:b"));
    }
    let filtered = ChecksViewState { filter: ChecksFilter { fail: false, ..ChecksFilter::default() }, ..ChecksViewState::default() };
    assert_eq!(check_window_nodes(&report, &filtered, Locale::En).len(), 1 + report.checks.len() - 1, "a filtered row is not announced");
}

#[test]
fn expanded_checks_keep_every_requested_slice_within_the_document_node_budget() {
    use semio_plugin::{TreeWindowRequest, ViewModel};
    use semio_ui_contract::UI_DOCUMENT_NODES;
    use semio_ui_locale::Terminology;

    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let mut report = CheckReport::default();
    for index in 0..48 {
        let mut check = check(&format!("test-{index}"), "ULS", "6.2.10", "B1", 1.12, CheckStatus::Fail);
        check.explanation = LocalizedCopy::new("Failure explanation. ".repeat(33), "Begründung. ".repeat(60));
        report.push(check);
    }
    let state = ChecksViewState { sort: ChecksSort::ReportOrder, ..ChecksViewState::default() };
    let spec = ChecksWindowSpec { controller_id: Some("s.norm-eurocode.en1990@1/*#editor"), actions: ChecksActions { view_controls: true, ..ChecksActions::default() }, ..ChecksWindowSpec::default() };
    let expected: Vec<_> = std::iter::once("norm-checks-group-0".to_owned())
        .chain((0..report.checks.len()).map(|index| format!("norm-checks-check-{index}")))
        .collect();

    fn node_count(node: &BuiltNode) -> usize {
        1 + node.children.iter().map(node_count).sum::<usize>()
    }

    let mut offset = 0;
    let mut pages = 0;
    while offset < expected.len() {
        let body = "norm-en1990-checks";
        let view = ViewModel {
            tree_windows: vec![TreeWindowRequest { body_key: body.into(), node_key: NORM_CHECKS_SECTION_ID.into(), open: Some(true), offset: offset as u32, rows: (expected.len() - offset).min(32) as u32 }],
            ..ViewModel::new(Locale::En, Terminology::Native)
        };
        let node = render_checks_with(&report, &state, &spec, &TreeWindows::for_body(&view, body), Locale::En).expect("Checks page");
        assert!(node_count(&node) <= UI_DOCUMENT_NODES);
        let tree = node.children.iter().find(|child| child.key.as_str() == NORM_CHECKS_TREE_ID).expect("Checks tree");
        let listing = tree.children.iter().find(|child| child.key.as_str() == NORM_CHECKS_SECTION_ID).expect("Checks listing");
        assert!(!listing.children.is_empty(), "no page can prevent access to the rest of the report");
        let actual: Vec<_> = listing.children.iter().map(|row| row.key.as_str()).collect();
        assert_eq!(actual, expected[offset..offset + actual.len()]);
        offset += actual.len();
        let serialized: serde_json::Value = serde_json::from_str(&project(node)).expect("valid tree projection");
        let text = serialized.to_string();
        assert!(text.contains("Failure explanation.") && text.contains("Increase thickness"));
        pages += 1;
    }
    assert!(pages > 1);
}

#[test]
fn the_summary_pages_report_parts_after_its_controls() {
    use semio_plugin::{TreeWindowRequest, ViewModel};
    use semio_ui_locale::Terminology;

    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let mut report = CheckReport::default();
    for index in 0..42 {
        report.push(check(&format!("test-{index}"), &format!("Part {index}"), "6.2.10", "B1", 0.9, CheckStatus::Pass));
    }
    let spec = ChecksWindowSpec { controller_id: Some("s.norm-eurocode-structural.en1993@1/*#editor"), actions: ChecksActions { view_controls: true, ..ChecksActions::default() }, ..ChecksWindowSpec::default() };
    let summary_total = 1 + 11 + report.summary.parts.len();
    let mut seen = Vec::new();
    let mut offset = 0;
    while offset < summary_total {
        let body = "norm.en1993.play.checks";
        let view = ViewModel {
            tree_windows: vec![TreeWindowRequest { body_key: body.into(), node_key: NORM_CHECKS_SUMMARY_ID.into(), open: Some(true), offset: offset as u32, rows: (summary_total - offset).min(32) as u32 }],
            ..ViewModel::new(Locale::En, Terminology::Native)
        };
        let node = render_checks_with(&report, &ChecksViewState::default(), &spec, &TreeWindows::for_body(&view, body), Locale::En).expect("Summary page");
        let tree = node.children.iter().find(|child| child.key.as_str() == NORM_CHECKS_TREE_ID).expect("Checks tree");
        let summary = tree.children.iter().find(|child| child.key.as_str() == NORM_CHECKS_SUMMARY_ID).expect("Summary section");
        assert!(!summary.children.is_empty());
        seen.extend(summary.children.iter().map(|row| row.key.as_str().to_owned()));
        offset += summary.children.len();
        project(node);
    }
    assert_eq!(seen[0], "norm-checks.summary.verdict");
    assert!(seen[1..12].iter().all(|id| id.starts_with("norm-checks.control.")));
    assert!(seen[12..].iter().enumerate().all(|(index, id)| id == &format!("norm-checks.summary.part-{index}")));
}

#[test]
fn part_designations_speak_the_language_of_the_window() {
    for (part, en, de) in [("EN 1990 Annex A2", "EN 1990 Annex A2", "EN 1990 Anhang A2"), ("EN 1992 national annex", "EN 1992 national annex", "EN 1992 Nationaler Anhang"), ("GEG § 16 / Annex 1", "GEG § 16 / Annex 1", "GEG § 16 / Anhang 1"), ("VDI 3805 Blatt 1", "VDI 3805 Blatt 1", "VDI 3805 Blatt 1")] {
        assert_eq!((part_text(part, Locale::En), part_text(part, Locale::De)), (en.to_string(), de.to_string()), "{part}");
    }
}

#[test]
fn worst_first_puts_the_status_before_the_ratio() {
    let mut report = CheckReport::default();
    report.push(check("pass", "ULS", "6.2.9", "B1", 0.95, CheckStatus::Pass));
    report.push(check("unverified", "ULS", "6.2.10", "B2", 0.4, CheckStatus::UnverifiedBasis));
    report.push(check("fail", "ULS", "7.2", "B3", 0.2, CheckStatus::Fail));
    let keys: Vec<String> = plan_checks(&report, &ChecksViewState::default(), Locale::En).into_iter().map(|group| group.key).collect();
    assert_eq!(keys, ["B3", "B2", "B1"]);
}

/// ⚖️ A tick needs a check that passed: an empty report, a part with not applicable rows alone and an unfinished evaluation never read as fulfilled.
#[test]
fn a_rollup_without_a_passed_check_never_shows_a_tick() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let spec = ChecksWindowSpec::default();
    let shown = |checks: &[(&str, CheckStatus)], pending: Option<ChecksPending>| {
        let mut report = CheckReport::default();
        checks.iter().enumerate().for_each(|(index, (part, status))| report.push(check(&format!("c{index}"), part, "6.2.9", "B1", 0.0, *status)));
        render(&report, &ChecksViewState { pending, ..ChecksViewState::default() }, &spec, Locale::En)
    };
    let empty = shown(&[], None);
    assert!(empty.contains("∅ Nothing checked") && !empty.contains("✓ Complies"), "{empty}");
    let idle = shown(&[("SLS", CheckStatus::NotApplicable)], None);
    assert!(idle.contains("∅ SLS") && !idle.contains("✓ SLS") && !idle.contains("✓ Member") && !idle.contains("✓ Complies"), "{idle}");
    let mixed = shown(&[("ULS", CheckStatus::Pass), ("SLS", CheckStatus::NotApplicable)], None);
    assert!(mixed.contains("✓ ULS") && mixed.contains("∅ SLS") && mixed.contains("✓ Complies"), "{mixed}");
    let open = shown(&[("ULS", CheckStatus::Pass), ("ULS", CheckStatus::UnverifiedBasis)], None);
    assert!(open.contains("? ULS") && open.contains("? Compliance unverified") && open.contains("✓1 ⚠0 ✗0 ?1 ∅0"), "{open}");
    let running = shown(&[("ULS", CheckStatus::Pass)], Some(ChecksPending { completed: 1, total: 4 }));
    assert!(running.contains("? Not all checks computed yet") && !running.contains("✓ Complies"), "{running}");
}

/// 🏷️ A choice remedy of a live editor names its options and its target in words; the stored keys stay in the action arguments only.
#[test]
fn a_choice_remedy_shows_labels_instead_of_the_stored_keys_and_the_path() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    const SYSTEMS: &[crate::NormFieldChoice] = &[crate::NormFieldChoice { value: "fixed_hvac", label_en: "Fixed system", label_de: "Feste Anlage" }];
    fn meta(path: &str) -> Option<crate::FieldSpec> {
        (path == "zones[].system").then(|| crate::FieldSpec::choice("System", "Anlage", SYSTEMS))
    }
    let target = SubjectRef::new("z1", "zones[id=z1].system".to_string(), LocalizedCopy::new("Ventilation system", "Lüftungsanlage"));
    let check = CheckResult::assess("x.1", "ULS", ClauseId::new("EN 1993", "1-1", "6"), target.clone(), LocalizedCopy::new("System", "Anlage"))
        .status(CheckStatus::Fail)
        .annex(AnnexChoice::De)
        .remedy(Remedy::one_of(target, vec!["fixed_hvac".to_string()], LocalizedCopy::new("Choose a fixed system", "Feste Anlage wählen")))
        .build();
    for (locale, label, subject) in [(Locale::En, "Fixed system", "Ventilation system"), (Locale::De, "Feste Anlage", "Lüftungsanlage")] {
        let rows = crate::remedy_chip_rows("row", &check, locale, None, Some(meta)).expect("chips");
        let shown: String = rows.into_iter().map(|row| semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(row)).expect("project the row")).collect();
        assert!(shown.contains(label) && shown.contains(subject), "{shown}");
        assert!(!shown.contains("fixed_hvac") && !shown.contains("zones["), "{shown}");
        let unnamed = crate::remedy_chip_rows("row", &check, locale, None, None).expect("chips");
        let unnamed: String = unnamed.into_iter().map(|row| semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(row)).expect("project the row")).collect();
        assert!(unnamed.contains(subject) && !unnamed.contains("fixed_hvac") && !unnamed.contains("zones["), "{unnamed}");
    }
}

