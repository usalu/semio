use super::*;
use semio_s_artifact_process_process3d_inferences::{point_in_pose, PlacementContext, ValidationContext};
use semio_s_artifact_process_process3d_model::snapshot::{Pose, Stock, CapabilityDuration, CapabilityParameter, CapabilityRule, CatalogText, MeasureRecipe, PlacementQuantity, StockQuantity};

fn length(id: &str, value: f64, min: f64, max: f64, step: f64) -> CapabilityParameter {
    CapabilityParameter { id: id.into(), label: CatalogText::new(id, id), value, unit: ParameterUnit::Length, min, max, step }
}

fn rule(id: &str, left: RuleOperand, comparison: Comparison, right: RuleOperand, severity: RuleSeverity) -> CapabilityRule {
    CapabilityRule { id: id.into(), left, comparison, right, factor: 1.0, margin: 0.0, severity, message: CatalogText::new(format!("{id} holds"), format!("{id} gilt")) }
}

/// 🪚️ A blade cut of 10 x 300 x `depth` mm with a hard depth limit, a soft slenderness hint and a placement-dependent edge rule.
fn blade(depth: f64) -> Capability {
    Capability {
        id: "cut".into(),
        label: CatalogText::new("Cut", "Schneiden"),
        description: CatalogText::new("Cuts a slot.", "Schneidet einen Schlitz."),
        icon_id: "scissors".into(),
        recipe: MeasureRecipe::BladeCut { kerf: "kerf".into(), length: "length".into(), depth: "depth".into() },
        parameters: vec![length("kerf", 0.01, 0.001, 0.01, 0.001), length("length", 0.3, 0.05, 1.0, 0.01), length("depth", depth, 0.01, 0.2, 0.005)],
        rules: vec![
            rule("depth-limit", RuleOperand::Stock { quantity: StockQuantity::Height }, Comparison::AtLeast, RuleOperand::Parameter { id: "depth".into() }, RuleSeverity::Error),
            rule("slender", RuleOperand::Parameter { id: "depth".into() }, Comparison::AtMost, RuleOperand::Parameter { id: "kerf".into() }, RuleSeverity::Warning),
            rule("edge", RuleOperand::Placement { quantity: PlacementQuantity::EdgeDistance }, Comparison::AtLeast, RuleOperand::Constant { value: 0.02 }, RuleSeverity::Error),
        ],
        duration: CapabilityDuration { setup_seconds: 30.0, seconds_per_cubic_meter: 1000.0 },
    }
}

fn stock_context(height: f64) -> ValidationContext {
    stock(height)
}

fn stock(height: f64) -> ValidationContext {
    ValidationContext { stock_width: 0.5, stock_depth: 0.5, stock_height: height, placement: None }
}

#[test]
fn a_capability_within_every_limit_is_ok_and_a_failed_error_blocks() {
    let ok = assess(&blade(0.01), Some(&stock(0.2)));
    assert_eq!(ok.state, PreviewState::Ok);
    let blocked = assess(&blade(0.15), Some(&stock(0.1)));
    assert_eq!(blocked.state, PreviewState::Blocked);
    assert_eq!(blocked.state.slug(), "blocked");
}

#[test]
fn a_failed_warning_annotates_without_blocking() {
    let warned = assess(&blade(0.05), Some(&stock(0.2)));
    assert_eq!(warned.state, PreviewState::Warning);
    assert_eq!(warned.state.slug(), "warning");
    assert!(!blocks(&warned.outcomes));
}

#[test]
fn an_out_of_range_parameter_blocks_even_without_stock() {
    let blocked = assess(&blade(0.5), None);
    assert_eq!(blocked.state, PreviewState::Blocked);
    assert!(blocked.outcomes.iter().any(|outcome| outcome.rule_id == "depth"));
}

#[test]
fn placement_dependent_rules_read_checked_at_placement_until_a_placement_exists() {
    let capability = blade(0.01);
    let before = assess(&capability, Some(&stock(0.2)));
    let lines = checklist(&capability, &before.outcomes, &Process3dLabels::NATIVE_EN);
    let edge = lines.iter().find(|line| line.rule_id == "edge").expect("edge rule listed");
    assert_eq!(edge.kind, LineKind::Pending);
    assert!(edge.text.contains("Checked at placement"), "{}", edge.text);
    let after = assess(&capability, Some(&stock(0.2).with_placement(PlacementContext { edge_distance: 0.01 })));
    let lines = checklist(&capability, &after.outcomes, &Process3dLabels::NATIVE_EN);
    assert_eq!(lines.iter().find(|line| line.rule_id == "edge").unwrap().kind, LineKind::Error);
    assert_eq!(after.state, PreviewState::Blocked);
}

#[test]
fn checklist_lines_state_required_against_actual_in_the_active_language() {
    let capability = blade(0.15);
    let preview = assess(&capability, Some(&stock(0.1)));
    let english = checklist(&capability, &preview.outcomes, &Process3dLabels::NATIVE_EN);
    let german = checklist(&capability, &preview.outcomes, &Process3dLabels::NATIVE_DE);
    let depth_en = english.iter().find(|line| line.rule_id == "depth-limit").unwrap();
    let depth_de = german.iter().find(|line| line.rule_id == "depth-limit").unwrap();
    assert_eq!(depth_en.kind, LineKind::Error);
    assert_eq!(depth_en.text, "✕ Error: depth-limit holds (needs ≥ 150mm, have 100mm)");
    assert_eq!(depth_de.text, "✕ Fehler: depth-limit gilt (benötigt ≥ 150mm, vorhanden 100mm)");
    assert!(german.iter().find(|line| line.rule_id == "edge").unwrap().text.contains("Wird beim Platzieren geprüft"));
}

#[test]
fn state_reason_is_localized_and_names_only_the_deciding_severity() {
    let capability = blade(0.15);
    let preview = assess(&capability, Some(&stock(0.1)));
    let english = state_reason(preview.state, &preview.outcomes, &Process3dLabels::NATIVE_EN).unwrap();
    let german = state_reason(preview.state, &preview.outcomes, &Process3dLabels::NATIVE_DE).unwrap();
    assert!(english.starts_with("Placement blocked: depth-limit holds"), "{english}");
    assert!(german.starts_with("Platzierung blockiert: depth-limit gilt"), "{german}");
    assert!(!english.contains("slender"));
    assert_eq!(state_reason(PreviewState::Ok, &[], &Process3dLabels::NATIVE_EN), None);
}

#[test]
fn duration_and_tool_texts_use_millimetres_and_readable_times() {
    let capability = blade(0.05);
    let preview = assess(&capability, Some(&stock(0.2)));
    assert_eq!(tool_summary(&preview.measure, &Process3dLabels::NATIVE_EN), "10 × 300 × 50 mm");
    assert_eq!(duration_text(12.4), "≈ 12 s");
    assert_eq!(duration_text(185.0), "≈ 3 min 5 s");
    assert_eq!(duration_text(7800.0), "≈ 2 h 10 min");
    let expected = 30.0 + 1000.0 * 0.01 * 0.3 * 0.05;
    assert!((preview.duration_seconds - expected).abs() < 1e-9);
    let description = description_text(&capability, &preview, &Process3dLabels::NATIVE_DE);
    assert!(description.contains("Schneidet einen Schlitz.") && description.contains("Werkzeug: 10 × 300 × 50 mm") && description.contains("Dauer ≈ 30 s"), "{description}");
    let drill = ProcessMeasure::Drill { radius: 0.006, depth: 0.03, pose: Default::default() };
    assert_eq!(tool_summary(&drill, &Process3dLabels::NATIVE_DE), "Ø 12 mm, Tiefe 30 mm");
    assert_eq!(tool_summary(&ProcessMeasure::Cut { tool: WorkingSolid::Sphere { radius: 0.01 }, pose: Default::default() }, &Process3dLabels::NATIVE_EN), "Ø 20 mm");
}

#[test]
fn units_map_to_display_factors_and_suffixes() {
    assert_eq!(unit_suffix(ParameterUnit::Length, &Process3dLabels::NATIVE_EN), Some("mm"));
    assert_eq!(unit_suffix(ParameterUnit::Angle, &Process3dLabels::NATIVE_EN), Some("°"));
    assert_eq!(unit_suffix(ParameterUnit::Duration, &Process3dLabels::NATIVE_EN), Some("s"));
    assert_eq!(unit_suffix(ParameterUnit::Count, &Process3dLabels::NATIVE_DE), Some("Anzahl"));
    assert_eq!(unit_suffix(ParameterUnit::Ratio, &Process3dLabels::NATIVE_DE), None);
    assert_eq!(display_factor(ParameterUnit::Length), 1000.0);
    assert!((display_factor(ParameterUnit::Angle) * std::f64::consts::PI - 180.0).abs() < 1e-9);
}

#[test]
fn committed_parameter_values_clamp_to_the_range_and_snap_to_the_step() {
    let parameter = length("depth", 0.05, 0.01, 0.2, 0.005);
    assert_eq!(clamp_parameter(&parameter, 5.0), 0.2);
    assert_eq!(clamp_parameter(&parameter, -1.0), 0.01);
    assert!((clamp_parameter(&parameter, 0.0421) - 0.04).abs() < 1e-12);
    assert!((clamp_parameter(&parameter, 0.0461) - 0.045).abs() < 1e-12);
    assert_eq!(clamp_parameter(&parameter, f64::NAN), 0.01);
    assert!(range_text(&parameter, &Process3dLabels::NATIVE_DE).contains("Schrittweite 5mm"));
}

#[test]
fn placement_is_measured_in_stock_local_coordinates_through_the_stock_pose() {
    let pose = Pose { position: [1.0, 2.0, 0.0], axis: [0.0, 0.0, 1.0], angle: std::f64::consts::FRAC_PI_2 };
    let local = point_in_pose([1.0, 2.5, 0.3], &pose);
    assert!((local[0] - 0.5).abs() < 1e-12 && local[1].abs() < 1e-12 && (local[2] - 0.3).abs() < 1e-12, "{local:?}");
    assert_eq!(point_in_pose([1.5, 0.25, 0.1], &Pose { position: [1.0, 0.0, 0.0], ..Pose::default() }), [0.5, 0.25, 0.1]);
    let stock = Stock { material: None, id: "stock".into(), label: "Stock".into(), solid: WorkingSolid::Box { width: 0.5, depth: 0.5, height: 0.2 }, pose: Pose::default() };
    let centre = stock_context(0.2).with_world_placement(&stock.pose, [0.0, 0.0, 0.1]);
    let edge = stock_context(0.2).with_world_placement(&stock.pose, [0.24, 0.0, 0.1]);
    assert!((centre.placement.unwrap().edge_distance - 0.25).abs() < 1e-12);
    assert!((edge.placement.unwrap().edge_distance - 0.01).abs() < 1e-12);
}

#[test]
fn range_lines_flag_each_out_of_range_parameter_in_the_active_language() {
    let mut capability = blade(0.05);
    assert!(range_lines(&capability, &Process3dLabels::NATIVE_EN).is_empty());
    capability.parameters[2].value = 0.25;
    let english = range_lines(&capability, &Process3dLabels::NATIVE_EN);
    let german = range_lines(&capability, &Process3dLabels::NATIVE_DE);
    assert_eq!(english.len(), 1);
    assert_eq!(english[0].kind, LineKind::Error);
    assert_eq!(english[0].text, "✕ Error: depth is out of range (needs ≤ 200mm, have 250mm)");
    assert_eq!(german[0].text, "✕ Fehler: depth liegt außerhalb des Bereichs (benötigt ≤ 200mm, vorhanden 250mm)");
}

#[test]
fn long_texts_are_clipped_to_the_fixed_ui_budget_at_a_character_boundary() {
    let long = "ä".repeat(300);
    let clipped = fit(&long);
    assert!(clipped.len() <= 240 && clipped.ends_with('…'));
    assert_eq!(fit("short"), "short");
}
