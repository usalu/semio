//! 🧮️ Capability rule laws: the language-agnostic case table, an independent `serde_json` recomputation of it, and direct unit laws of the inference API.

use semio_s_artifact_process_process3d_inferences::*;
use semio_s_artifact_process_process3d_model::snapshot::{Capability, CapabilityDuration, CapabilityParameter, CapabilityRule, CatalogText, Comparison, MeasureRecipe, ParameterUnit, PlacementQuantity, ProcessMeasure, RuleOperand, RuleSeverity, StockQuantity, WorkingSolid};
use semio_ui_locale::Locale;

const CASES: &str = include_str!("../🧫️fixtures/🧮️rule-cases/🔣️.json");

fn cases() -> serde_json::Value {
    serde_json::from_str(CASES).expect("the rule case table is JSON")
}

fn capability_of(value: &serde_json::Value) -> Capability {
    semio_framework_pack_json::from_json_str::<Capability>(&value.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("the case capability decodes")
}

fn number(value: &serde_json::Value, key: &str) -> f64 {
    value[key].as_f64().unwrap_or_else(|| panic!("{key} is a number in {value}"))
}

fn near(left: f64, right: f64, label: &str) {
    assert!((left - right).abs() <= 1e-12 * left.abs().max(right.abs()).max(1.0), "{label}: {left} != {right}");
}

fn comparison_name(comparison: Comparison) -> &'static str {
    match comparison {
        Comparison::AtLeast => "atLeast",
        Comparison::AtMost => "atMost",
    }
}

fn severity_name(severity: RuleSeverity) -> &'static str {
    match severity {
        RuleSeverity::Error => "error",
        RuleSeverity::Warning => "warning",
    }
}

fn unit_name(unit: ParameterUnit) -> &'static str {
    match unit {
        ParameterUnit::Length => "length",
        ParameterUnit::Angle => "angle",
        ParameterUnit::Count => "count",
        ParameterUnit::Ratio => "ratio",
        ParameterUnit::Duration => "duration",
        ParameterUnit::Speed => "speed",
        ParameterUnit::Frequency => "frequency",
        ParameterUnit::Pressure => "pressure",
        ParameterUnit::Force => "force",
        ParameterUnit::Mass => "mass",
        ParameterUnit::VolumeFlow => "volumeFlow",
    }
}

fn context_of(case: &serde_json::Value) -> ValidationContext {
    let stock = &case["stock"];
    let context = ValidationContext { stock_width: number(stock, "width"), stock_depth: number(stock, "depth"), stock_height: number(stock, "height"), placement: None };
    match case["position"].as_array() {
        Some(position) => {
            let local = [position[0].as_f64().unwrap(), position[1].as_f64().unwrap(), position[2].as_f64().unwrap()];
            context.with_placement(PlacementContext::at([context.stock_width, context.stock_depth, context.stock_height], local))
        }
        None => context,
    }
}

#[test]
fn evaluate_capability_matches_the_case_table() {
    let table = cases();
    for case in table["evaluate"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let outcomes = evaluate_capability(&capability_of(&case["capability"]), &context_of(case));
        let expected = case["expected"].as_array().unwrap();
        assert_eq!(outcomes.len(), expected.len(), "{name}: outcome count");
        for (outcome, row) in outcomes.iter().zip(expected) {
            assert_eq!(outcome.rule_id, row["ruleId"].as_str().unwrap(), "{name}");
            assert_eq!(severity_name(outcome.severity), row["severity"].as_str().unwrap(), "{name}");
            assert_eq!(outcome.passed, row["passed"].as_bool().unwrap(), "{name}: {}", outcome.rule_id);
            assert_eq!(comparison_name(outcome.comparison), row["comparison"].as_str().unwrap(), "{name}");
            assert_eq!(unit_name(outcome.unit), row["unit"].as_str().unwrap(), "{name}");
            near(outcome.actual, number(row, "actual"), name);
            near(outcome.required, number(row, "required"), name);
        }
        assert_eq!(blocks(&outcomes), case["blocks"].as_bool().unwrap(), "{name}: blocks");
        assert_eq!(outcome_reason(&outcomes, Locale::En), case["reasonEn"].as_str().unwrap(), "{name}: en reason");
        assert_eq!(outcome_reason(&outcomes, Locale::De), case["reasonDe"].as_str().unwrap(), "{name}: de reason");
    }
}

#[test]
fn parameter_range_outcomes_match_the_case_table() {
    let table = cases();
    for case in table["ranges"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let outcomes = parameter_range_outcomes(&capability_of(&case["capability"]));
        let expected = case["expected"].as_array().unwrap();
        assert_eq!(outcomes.len(), expected.len(), "{name}: out-of-range count");
        for (outcome, row) in outcomes.iter().zip(expected) {
            assert_eq!(outcome.rule_id, row["ruleId"].as_str().unwrap(), "{name}");
            assert!(!outcome.passed && outcome.severity == RuleSeverity::Error, "{name}: range failures are failed errors");
            assert_eq!(comparison_name(outcome.comparison), row["comparison"].as_str().unwrap(), "{name}");
            assert_eq!(unit_name(outcome.unit), row["unit"].as_str().unwrap(), "{name}");
            near(outcome.actual, number(row, "actual"), name);
            near(outcome.required, number(row, "required"), name);
        }
        assert_eq!(blocks(&outcomes), !expected.is_empty(), "{name}: blocks");
    }
}

#[test]
fn edge_distance_matches_the_case_table() {
    let table = cases();
    for row in table["edgeDistance"].as_array().unwrap() {
        let [extent, position] = ["extent", "position"].map(|key| {
            let values = row[key].as_array().unwrap();
            [values[0].as_f64().unwrap(), values[1].as_f64().unwrap(), values[2].as_f64().unwrap()]
        });
        near(edge_distance(extent, position), number(row, "expected"), &format!("{extent:?} {position:?}"));
        near(PlacementContext::at(extent, position).edge_distance, number(row, "expected"), "placement context");
    }
}

#[test]
fn tool_volume_and_duration_match_the_case_table_for_every_recipe() {
    let table = cases();
    let rows = table["toolVolume"].as_array().unwrap();
    assert_eq!(rows.len(), 9, "one row per recipe");
    for row in rows {
        let capability = capability_of(&row["capability"]);
        let measure = measure_for_capability(&capability, None);
        let recipe = row["recipe"].as_str().unwrap();
        near(tool_volume(&measure), number(row, "volume"), recipe);
        near(estimate_duration_seconds(&capability, &measure), number(row, "seconds"), recipe);
    }
}

fn independent_quantity(stock: &serde_json::Value, name: &str) -> f64 {
    let (width, depth, height) = (number(stock, "width"), number(stock, "depth"), number(stock, "height"));
    match name {
        "width" => width,
        "depth" => depth,
        "height" => height,
        "maxDimension" => width.max(depth).max(height),
        "minDimension" => width.min(depth).min(height),
        other => panic!("unknown stock quantity {other}"),
    }
}

fn independent_unit(capability: &serde_json::Value, operand: &serde_json::Value) -> Option<String> {
    match operand["operand"].as_str().unwrap() {
        "stock" | "placement" => Some("length".to_owned()),
        "parameter" => capability["parameters"].as_array().unwrap().iter().find(|parameter| parameter["id"] == operand["id"]).map(|parameter| parameter["unit"].as_str().unwrap().to_owned()),
        _ => None,
    }
}

fn independent_operand(case: &serde_json::Value, operand: &serde_json::Value) -> Option<Option<f64>> {
    match operand["operand"].as_str().unwrap() {
        "stock" => Some(Some(independent_quantity(&case["stock"], operand["quantity"].as_str().unwrap()))),
        "parameter" => Some(case["capability"]["parameters"].as_array().unwrap().iter().find(|parameter| parameter["id"] == operand["id"]).map(|parameter| number(parameter, "value"))),
        "placement" => case["position"].as_array().map(|position| {
            let stock = &case["stock"];
            Some((number(stock, "width") / 2.0 - position[0].as_f64().unwrap().abs()).min(number(stock, "depth") / 2.0 - position[1].as_f64().unwrap().abs()))
        }),
        "constant" => Some(Some(number(operand, "value"))),
        other => panic!("unknown operand {other}"),
    }
}

#[test]
fn the_case_table_is_reproduced_by_an_independent_serde_json_recomputation() {
    let table = cases();
    for case in table["evaluate"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let capability = &case["capability"];
        let mut recomputed = Vec::new();
        for rule in capability["rules"].as_array().unwrap() {
            let (Some(left), Some(right)) = (independent_operand(case, &rule["left"]), independent_operand(case, &rule["right"])) else { continue };
            let unit = independent_unit(capability, &rule["left"]).or_else(|| independent_unit(capability, &rule["right"])).unwrap_or_else(|| "ratio".to_owned());
            let at_least = rule["comparison"] == "atLeast";
            let (passed, actual, required, severity) = match (left, right) {
                (Some(left), Some(right)) => {
                    let required = number(rule, "factor") * right + if at_least { number(rule, "margin") } else { -number(rule, "margin") };
                    (if at_least { left >= required } else { left <= required }, left, required, rule["severity"].as_str().unwrap())
                }
                _ => (false, 0.0, 0.0, "error"),
            };
            recomputed.push((rule["id"].as_str().unwrap().to_owned(), severity.to_owned(), passed, actual, required, unit));
        }
        let expected = case["expected"].as_array().unwrap();
        assert_eq!(recomputed.len(), expected.len(), "{name}");
        for ((id, severity, passed, actual, required, unit), row) in recomputed.iter().zip(expected) {
            assert_eq!((id.as_str(), severity.as_str(), *passed, unit.as_str()), (row["ruleId"].as_str().unwrap(), row["severity"].as_str().unwrap(), row["passed"].as_bool().unwrap(), row["unit"].as_str().unwrap()), "{name}");
            near(*actual, number(row, "actual"), name);
            near(*required, number(row, "required"), name);
        }
        let blocking = recomputed.iter().any(|(_, severity, passed, ..)| !passed && severity == "error");
        assert_eq!(blocking, case["blocks"].as_bool().unwrap(), "{name}");
    }
    for row in table["toolVolume"].as_array().unwrap() {
        let capability = &row["capability"];
        let value = |key: &str| {
            let id = capability["recipe"][key].as_str().unwrap();
            number(capability["parameters"].as_array().unwrap().iter().find(|parameter| parameter["id"] == id).unwrap(), "value")
        };
        let pi = std::f64::consts::PI;
        let volume = match row["recipe"].as_str().unwrap() {
            "discCut" => pi * (value("diameter") / 2.0).powi(2) * value("kerf"),
            "bladeCut" => value("kerf") * value("length") * value("depth"),
            "pocketCut" => pi * (value("diameter") / 2.0).powi(2) * value("depth"),
            "slotCut" => value("width") * value("length") * value("depth"),
            "sphereCut" | "sphereAttach" => 4.0 / 3.0 * pi * value("radius").powi(3),
            "boreDrill" => pi * value("radius").powi(2) * value("depth"),
            "cylinderAttach" => pi * value("radius").powi(2) * value("length"),
            "boxAttach" => value("width") * value("depth") * value("height"),
            other => panic!("unknown recipe {other}"),
        };
        near(volume, number(row, "volume"), row["recipe"].as_str().unwrap());
        let duration = &capability["duration"];
        near(number(duration, "setupSeconds") + number(duration, "secondsPerCubicMeter") * volume, number(row, "seconds"), "duration");
    }
}

fn text(en: &str, de: &str) -> CatalogText {
    CatalogText::new(en, de)
}

fn parameter(id: &str, value: f64) -> CapabilityParameter {
    CapabilityParameter { id: id.into(), label: text(id, id), value, unit: ParameterUnit::Length, min: 0.0, max: 1.0, step: 0.001 }
}

fn rule(id: &str, left: RuleOperand, comparison: Comparison, right: RuleOperand, factor: f64, margin: f64, severity: RuleSeverity) -> CapabilityRule {
    CapabilityRule { id: id.into(), left, comparison, right, factor, margin, severity, message: text("Too much", "Zu viel") }
}

fn capability(parameters: Vec<CapabilityParameter>, rules: Vec<CapabilityRule>) -> Capability {
    Capability {
        id: "cap".into(),
        label: text("Cap", "Fähigkeit"),
        description: text("", ""),
        icon_id: String::new(),
        recipe: MeasureRecipe::SphereCut { radius: "radius".into() },
        parameters,
        rules,
        duration: CapabilityDuration { setup_seconds: 10.0, seconds_per_cubic_meter: 100.0 },
    }
}

fn stock(width: f64, depth: f64, height: f64) -> ValidationContext {
    ValidationContext { stock_width: width, stock_depth: depth, stock_height: height, placement: None }
}

#[test]
fn at_least_and_at_most_hold_on_their_side_of_the_bound() {
    let at_least = capability(vec![parameter("bound", 0.1)], vec![rule("least", RuleOperand::Stock { quantity: StockQuantity::Width }, Comparison::AtLeast, RuleOperand::Parameter { id: "bound".into() }, 1.0, 0.0, RuleSeverity::Error)]);
    assert!(evaluate_capability(&at_least, &stock(0.1, 1.0, 1.0))[0].passed, "the bound itself holds");
    assert!(!evaluate_capability(&at_least, &stock(0.09, 1.0, 1.0))[0].passed);
    let at_most = capability(vec![parameter("bound", 0.1)], vec![rule("most", RuleOperand::Stock { quantity: StockQuantity::Width }, Comparison::AtMost, RuleOperand::Parameter { id: "bound".into() }, 1.0, 0.0, RuleSeverity::Error)]);
    assert!(evaluate_capability(&at_most, &stock(0.1, 1.0, 1.0))[0].passed);
    assert!(!evaluate_capability(&at_most, &stock(0.11, 1.0, 1.0))[0].passed);
}

#[test]
fn factor_scales_the_right_operand_and_margin_tightens_the_bound() {
    let scaled = capability(vec![parameter("bound", 0.1)], vec![rule("scaled", RuleOperand::Stock { quantity: StockQuantity::Depth }, Comparison::AtMost, RuleOperand::Parameter { id: "bound".into() }, 3.0, 0.05, RuleSeverity::Error)]);
    let outcome = &evaluate_capability(&scaled, &stock(1.0, 0.25, 1.0))[0];
    assert!((outcome.required - 0.25).abs() < 1e-12 && outcome.passed, "3 * 0.1 - 0.05 = 0.25 and the depth meets it");
    assert!(!evaluate_capability(&scaled, &stock(1.0, 0.26, 1.0))[0].passed);
    let raised = capability(vec![parameter("bound", 0.1)], vec![rule("raised", RuleOperand::Stock { quantity: StockQuantity::Depth }, Comparison::AtLeast, RuleOperand::Parameter { id: "bound".into() }, 2.0, 0.05, RuleSeverity::Error)]);
    assert!((evaluate_capability(&raised, &stock(1.0, 0.3, 1.0))[0].required - 0.25).abs() < 1e-12, "2 * 0.1 + 0.05");
}

#[test]
fn only_failed_errors_block_while_warnings_annotate() {
    let warning = capability(vec![parameter("bound", 0.1)], vec![rule("soft", RuleOperand::Stock { quantity: StockQuantity::Width }, Comparison::AtMost, RuleOperand::Parameter { id: "bound".into() }, 1.0, 0.0, RuleSeverity::Warning)]);
    let outcomes = evaluate_capability(&warning, &stock(0.5, 1.0, 1.0));
    assert!(!outcomes[0].passed && !blocks(&outcomes), "a failed warning does not block");
    assert!(outcome_reason(&outcomes, Locale::En).starts_with("Too much"), "yet it still explains itself");
    let error = capability(warning.parameters.clone(), vec![CapabilityRule { severity: RuleSeverity::Error, ..warning.rules[0].clone() }]);
    assert!(blocks(&evaluate_capability(&error, &stock(0.5, 1.0, 1.0))));
    assert!(!blocks(&[]));
}

#[test]
fn placement_rules_are_omitted_without_a_placement_and_evaluated_with_one() {
    let edge = capability(vec![], vec![rule("edge", RuleOperand::Placement { quantity: PlacementQuantity::EdgeDistance }, Comparison::AtLeast, RuleOperand::Constant { value: 0.05 }, 1.0, 0.0, RuleSeverity::Error)]);
    let context = stock(0.5, 0.5, 0.1);
    assert!(evaluate_capability(&edge, &context).is_empty());
    let near_edge = evaluate_capability(&edge, &context.with_placement(PlacementContext::at([0.5, 0.5, 0.1], [0.24, 0.0, 0.0])));
    assert_eq!(near_edge.len(), 1);
    assert!(!near_edge[0].passed && (near_edge[0].actual - 0.01).abs() < 1e-12);
    assert!(evaluate_capability(&edge, &context.with_placement(PlacementContext::at([0.5, 0.5, 0.1], [0.0, 0.0, 0.0])))[0].passed);
}

#[test]
fn an_unknown_parameter_fails_as_an_error_even_for_a_warning_rule() {
    let unknown = capability(vec![], vec![rule("ghost", RuleOperand::Stock { quantity: StockQuantity::Width }, Comparison::AtMost, RuleOperand::Parameter { id: "missing".into() }, 1.0, 0.0, RuleSeverity::Warning)]);
    let outcomes = evaluate_capability(&unknown, &stock(0.5, 0.5, 0.5));
    assert_eq!(outcomes.len(), 1);
    assert!(!outcomes[0].passed && outcomes[0].severity == RuleSeverity::Error && blocks(&outcomes));
}

#[test]
fn parameter_range_outcomes_flag_values_outside_min_and_max() {
    let mut low = parameter("low", 0.0);
    low.min = 0.1;
    let mut high = parameter("high", 2.0);
    high.max = 1.0;
    let outcomes = parameter_range_outcomes(&capability(vec![low, high, parameter("fine", 0.5), parameter("radius", 0.1)], vec![]));
    assert_eq!(outcomes.iter().map(|outcome| (outcome.rule_id.as_str(), outcome.comparison)).collect::<Vec<_>>(), [("low", Comparison::AtLeast), ("high", Comparison::AtMost)]);
    assert!(blocks(&outcomes));
}

#[test]
fn edge_distance_is_the_nearest_side_face_and_negative_outside() {
    assert!((edge_distance([1.0, 1.0, 0.1], [0.0, 0.0, 0.0]) - 0.5).abs() < 1e-12);
    assert!((edge_distance([1.0, 0.4, 0.1], [0.2, 0.0, 0.0]) - 0.2).abs() < 1e-12, "the nearer face wins");
    assert!((edge_distance([1.0, 1.0, 0.1], [-0.6, 0.0, 0.0]) + 0.1).abs() < 1e-12, "outside is negative");
    assert!((edge_distance([1.0, 1.0, 0.1], [0.0, 0.0, 9.0]) - 0.5).abs() < 1e-12, "height is ignored");
}

#[test]
fn tool_volume_covers_every_recipe_by_hand() {
    let pi = std::f64::consts::PI;
    let cases: Vec<(MeasureRecipe, Vec<(&str, f64)>, f64)> = vec![
        (MeasureRecipe::DiscCut { diameter: "d".into(), kerf: "k".into(), orientation: Default::default() }, vec![("d", 0.2), ("k", 0.01)], pi * 0.01 * 0.01),
        (MeasureRecipe::BladeCut { kerf: "k".into(), length: "l".into(), depth: "p".into() }, vec![("k", 0.1), ("l", 0.2), ("p", 0.3)], 0.006),
        (MeasureRecipe::PocketCut { diameter: "d".into(), depth: "p".into() }, vec![("d", 0.1), ("p", 0.2)], pi * 0.05_f64.powi(2) * 0.2),
        (MeasureRecipe::SlotCut { width: "w".into(), length: "l".into(), depth: "p".into() }, vec![("w", 0.1), ("l", 0.2), ("p", 0.5)], 0.01),
        (MeasureRecipe::SphereCut { radius: "r".into() }, vec![("r", 0.1)], 4.0 / 3.0 * pi * 0.001),
        (MeasureRecipe::BoreDrill { radius: "r".into(), depth: "p".into() }, vec![("r", 0.1), ("p", 0.5)], pi * 0.01 * 0.5),
        (MeasureRecipe::CylinderAttach { radius: "r".into(), length: "l".into() }, vec![("r", 0.1), ("l", 0.4)], pi * 0.01 * 0.4),
        (MeasureRecipe::BoxAttach { width: "w".into(), depth: "d".into(), height: "h".into() }, vec![("w", 0.1), ("d", 0.2), ("h", 0.5)], 0.01),
        (MeasureRecipe::SphereAttach { radius: "r".into() }, vec![("r", 0.2)], 4.0 / 3.0 * pi * 0.008),
    ];
    for (recipe, parameters, expected) in cases {
        let mut capability = capability(parameters.iter().map(|(id, value)| parameter(id, *value)).collect(), vec![]);
        capability.recipe = recipe.clone();
        let measure = measure_for_capability(&capability, None);
        near(tool_volume(&measure), expected, &format!("{recipe:?}"));
        near(estimate_duration_seconds(&capability, &measure), 10.0 + 100.0 * expected, &format!("{recipe:?} duration"));
    }
}

#[test]
fn tool_volume_reads_cut_drill_and_attach_measures_directly() {
    let pose = semio_s_artifact_process_process3d_model::snapshot::Pose::default();
    assert!((tool_volume(&ProcessMeasure::Cut { tool: WorkingSolid::Box { width: 1.0, depth: 2.0, height: 3.0 }, pose: pose.clone() }) - 6.0).abs() < 1e-12);
    assert!((tool_volume(&ProcessMeasure::Drill { radius: 1.0, depth: 2.0, pose: pose.clone() }) - 2.0 * std::f64::consts::PI).abs() < 1e-12);
    assert!((tool_volume(&ProcessMeasure::Attach { component: WorkingSolid::Sphere { radius: 1.0 }, pose }) - 4.0 / 3.0 * std::f64::consts::PI).abs() < 1e-12);
}

#[test]
fn catalog_text_resolves_per_locale() {
    let label = CatalogText::new("Saw", "Säge");
    assert_eq!(label.resolve(Locale::En), "Saw");
    assert_eq!(label.resolve(Locale::De), "Säge");
}

#[test]
fn unit_values_format_in_display_units() {
    assert_eq!(format_unit_value(0.0184, ParameterUnit::Length), "18mm");
    assert_eq!(format_unit_value(std::f64::consts::FRAC_PI_2, ParameterUnit::Angle), "90°");
    assert_eq!(format_unit_value(1.5, ParameterUnit::Ratio), "1.5");
    assert_eq!(format_unit_value(3.0, ParameterUnit::Count), "3");
    assert_eq!(format_unit_value(2.5, ParameterUnit::Duration), "2.5s");
    assert_eq!(format_unit_value(2.5, ParameterUnit::Speed), "2.5m/s");
    assert_eq!(format_unit_value(2.5, ParameterUnit::Frequency), "2.5Hz");
    assert_eq!(format_unit_value(2.5, ParameterUnit::Pressure), "2.5Pa");
    assert_eq!(format_unit_value(2.5, ParameterUnit::Force), "2.5N");
    assert_eq!(format_unit_value(2.5, ParameterUnit::Mass), "2.5kg");
    assert_eq!(format_unit_value(0.00005, ParameterUnit::VolumeFlow), "50mL/s");
}

#[test]
fn disc_orientation_matches_independent_axis_oracle() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../🧫️cases/disc-orientation.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let recipe = serde_json::json!({"recipe":"discCut","diameter":"d","kerf":"k","orientation":case["orientation"]});
        let mut cap = capability(vec![parameter("d", 0.7), parameter("k", 0.04), parameter("setting", case["angle"].as_f64().unwrap())], vec![]);
        cap.recipe = semio_framework_pack_json::from_json_str(&recipe.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let ProcessMeasure::Cut { pose, .. } = measure_for_capability(&cap, None) else { panic!("expected disc cut") };
        let [x, y, z] = pose.axis;
        let (sin, cos) = pose.angle.sin_cos();
        let normal = [y * sin + x * z * (1.0 - cos), -x * sin + y * z * (1.0 - cos), cos + z * z * (1.0 - cos)];
        for (actual, expected) in normal.into_iter().zip(case["normal"].as_array().unwrap()) { near(actual, expected.as_f64().unwrap(), "disc normal"); }
    }
}

#[test]
fn countersink_cases_define_frustum_and_validation() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../🧫️cases/countersink-geometry.json")).unwrap();
    for case in cases["cases"].as_array().unwrap() {
        let value = |key| case[key].as_f64().unwrap();
        let mut angle = parameter("angle", value("includedAngle"));
        angle.unit = ParameterUnit::Angle;
        angle.max = std::f64::consts::PI;
        let mut cap = capability(vec![parameter("bore", value("holeDiameter")), parameter("cutter", value("cutterDiameter")), parameter("depth", value("depth")), angle], vec![]);
        cap.recipe = MeasureRecipe::CountersinkCut { bore: "bore".into(), cutter: "cutter".into(), depth: "depth".into(), angle: "angle".into() };
        let valid = case["valid"].as_bool().unwrap_or(true);
        let outcomes = parameter_range_outcomes(&cap);
        assert!(blocks(&outcomes), "bore proof is required for every countersink");
        assert_eq!(outcomes.iter().any(|outcome| outcome.rule_id == "countersinkGeometry"), !valid, "{}", case["id"]);
        if valid {
            let measure = measure_for_capability(&cap, None);
            let ProcessMeasure::Countersink { bore_radius, top_radius, depth, .. } = &measure else { panic!("expected a countersink") };
            near(*bore_radius, value("bottomRadius"), "bottom radius");
            near(*top_radius, value("topRadius"), "top radius");
            near(*depth, value("depth"), "height");
            near(tool_volume(&measure), value("removedVolume"), "volume");
        }
    }
}
