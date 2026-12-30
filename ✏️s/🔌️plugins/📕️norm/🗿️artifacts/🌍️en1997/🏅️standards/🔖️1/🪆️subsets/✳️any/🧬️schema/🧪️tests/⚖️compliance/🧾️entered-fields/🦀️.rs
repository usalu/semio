/// 🧾️ The showcase with every optional ground field entered, with values that differ from the stand-ins; the numbers of its main rows stand in the outcome table and come from the independent Python oracle.
fn fields_entered() -> En1997Snapshot {
    serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🚦️check-outcome/ground-fields-entered/🔣️.json")).expect("document with every field")
}

/// 🧾️ One field per case: emptied in the full document, its rows open again and name it; entered, no row of the document asks for it. So every field keeps one document without it. The slope is flattened for its case, because a slope that fails without a crest load stays failed and only states the value it used.
#[test]
fn every_optional_ground_field_is_asked_for_while_it_is_empty() {
    type Empty = fn(&mut En1997Snapshot);
    let cases: [(&str, &str, Empty); 14] = [
        ("slope of the ground behind the wall", "en1997.9.sliding.wall-W1", |doc| doc.retaining_walls[0].backfill_slope_deg = None),
        ("batter of the wall back", "en1997.9.overturning.wall-W1", |doc| doc.retaining_walls[0].back_batter_deg = None),
        ("friction angle of the ground under the base", "en1997.9.sliding.wall-W1", |doc| doc.retaining_walls[0].base_friction_deg = None),
        ("distance of the wall weight from the toe", "en1997.9.overturning.wall-W1", |doc| doc.retaining_walls[0].weight_arm = None),
        ("saturated unit weight of the backfill", "en1997.rw-05.f_water.wall-W2", |doc| doc.retaining_walls[1].backfill_saturated_gamma = None),
        ("load on the crest of the slope", "en1997.11.bishop.slope-S1", |doc| (doc.slopes[0].crest_load, doc.slopes[0].angle_deg) = (None, 12.0)),
        ("Permanent horizontal load along the length", "en1997.6.5.bearing.footing-F1.lc-bsP", |doc| doc.footings[0].load_cases[0].horizontal_permanent_lengthwise = None),
        ("Permanent moment along the length", "en1997.6.5.bearing.footing-F1.lc-bsP", |doc| doc.footings[0].load_cases[0].moment_permanent_lengthwise = None),
        ("Variable horizontal load along the length", "en1997.6.5.bearing.footing-F1.lc-bsP", |doc| doc.footings[0].load_cases[0].variable_actions[0].horizontal_lengthwise = None),
        ("Variable moment along the length", "en1997.6.5.bearing.footing-F1.lc-bsP", |doc| doc.footings[0].load_cases[0].variable_actions[0].moment_lengthwise = None),
        ("bearing factor N_c of the block base", "en1997.pile-06.block.group-G1", |doc| doc.pile_groups[0].block_bearing_factor = None),
        ("settlement that mobilises the shaft resistance", "en1997.pile-09.s_total.pile-P1", |doc| doc.piles[0].shaft_mobilisation_settlement = None),
        ("share of the passive pressure that is mobilised", "en1997.rw-03.e_p_d.ewall-E1", |doc| doc.embedded_walls[0].passive_mobilisation = None),
        ("anchor spacing", "en1997.anc-03.a_d.anchor-A1", |doc| doc.anchors[0].spacing = None),
    ];
    let asks = |check: &semio_s_plugin_norm_compliance::CheckResult, field: &str| check.explanation.en.contains("this entry is missing") && check.explanation.de.contains("diese Eingabe fehlt") && check.explanation.en.contains(field);
    let full = check_project(&fields_entered());
    let row = |report: &semio_s_plugin_norm_compliance::CheckReport, id: &str| report.checks.iter().find(|check| check.id == id).unwrap_or_else(|| panic!("no row {id}")).clone();
    for (field, id, empty) in cases {
        assert!(!full.checks.iter().any(|check| asks(check, field)), "{field} is entered and still asked for");
        let mut doc = fields_entered();
        empty(&mut doc);
        let open = row(&check_project(&doc), id);
        assert!(asks(&open, field) && open.status == CheckStatus::UnverifiedBasis, "{field}: {:?} {:?}", open.status, open.explanation);
    }
    let mut doc = fields_entered();
    doc.slopes[0].crest_load = None;
    let failing = row(&check_project(&doc), "en1997.11.bishop.slope-S1");
    assert!(failing.status == CheckStatus::Fail && failing.explanation.en.contains("load on the crest of the slope") && !asks(&failing, "load on the crest of the slope"), "{failing:?}");
}

/// 0️⃣ Entering exactly the value of a stand-in changes no number, it only closes the question.
#[test]
fn an_entered_stand_in_value_gives_the_same_numbers() {
    let plain = semio_s_artifact_norm_en1997_model::showcase_demo();
    let mut stated = plain.clone();
    for wall in &mut stated.retaining_walls {
        (wall.backfill_slope_deg, wall.back_batter_deg, wall.base_friction_deg, wall.backfill_saturated_gamma, wall.weight_arm) = (Some(0.0), Some(0.0), Some(wall.backfill_phi_deg), Some(wall.backfill_gamma + 2000.0), Some(wall.base_width / 2.0));
    }
    stated.slopes.iter_mut().for_each(|slope| slope.crest_load = Some(0.0));
    for case in stated.footings.iter_mut().flat_map(|footing| footing.load_cases.iter_mut()) {
        (case.horizontal_permanent_lengthwise, case.moment_permanent_lengthwise) = (Some(0.0), Some(0.0));
        case.variable_actions.iter_mut().for_each(|action| (action.horizontal_lengthwise, action.moment_lengthwise) = (Some(0.0), Some(0.0)));
    }
    stated.pile_groups.iter_mut().for_each(|group| group.block_bearing_factor = Some(9.0));
    stated.piles.iter_mut().for_each(|pile| pile.shaft_mobilisation_settlement = Some(0.01 * pile.diameter));
    stated.embedded_walls.iter_mut().for_each(|wall| wall.passive_mobilisation = Some(1.0));
    let (before, after) = (check_project(&plain), check_project(&stated));
    assert_eq!(before.checks.len(), after.checks.len());
    for (a, b) in before.checks.iter().zip(&after.checks) {
        assert_eq!(a.id, b.id);
        assert!((a.utilization - b.utilization).abs() <= 1e-9 * a.utilization.abs().max(1.0) && (a.computed.value - b.computed.value).abs() <= 1e-9 * a.computed.value.abs().max(1.0), "{}: {} {}", a.id, a.utilization, b.utilization);
        assert_eq!(a.status == CheckStatus::Fail, b.status == CheckStatus::Fail, "{}", a.id);
    }
}

/// ⚓️ With the anchor spacing the design force is compared with the support force of the wall and the lower slip plane is calculated; both follow the spacing.
#[test]
fn the_anchor_spacing_brings_the_support_force_and_the_lower_slip_plane() {
    let rows = |spacing: Option<f64>| {
        let mut doc = fields_entered();
        doc.anchors[0].spacing = spacing;
        check_project(&doc).checks.into_iter().filter(|check| check.id.starts_with("en1997.anc-03.")).collect::<Vec<_>>()
    };
    let find = |rows: &[semio_s_plugin_norm_compliance::CheckResult], key: &str| rows.iter().find(|check| check.id == format!("en1997.anc-03.{key}.anchor-A1")).cloned();
    let (near, far) = (rows(Some(1.0)), rows(Some(4.0)));
    let support = |rows: &[semio_s_plugin_norm_compliance::CheckResult]| find(rows, "support_force").expect("support force");
    assert!((support(&far).computed.value / support(&near).computed.value - 4.0).abs() < 1e-9);
    let kranz = find(&near, "kranz").expect("lower slip plane");
    assert!(kranz.status == CheckStatus::Fail || kranz.explanation.en.contains("Kranz") && kranz.status == CheckStatus::UnverifiedBasis, "{kranz:?}");
    assert!(find(&rows(None), "support_force").is_none() && find(&rows(None), "kranz").is_none());
}

/// ⛰️ Ground behind a wall as steep as the design friction angle of its backfill has no active state: the row fails and names the field.
#[test]
fn ground_steeper_than_the_backfill_friction_fails() {
    let mut doc = fields_entered();
    doc.retaining_walls[0].backfill_slope_deg = Some(30.0);
    let check = check_project(&doc).checks.into_iter().find(|check| check.id == "en1997.rw-01.backfill_slope.wall-W1").expect("slope of the ground");
    assert!(check.status == CheckStatus::Fail && check.remedies.iter().any(|remedy| remedy.target.path.ends_with(".backfillSlopeDeg")), "{check:?}");
}

/// 📏️ The optional numbers of the schema are bounded by the evaluation as soon as they are entered.
#[test]
fn the_bounds_of_the_optional_numbers_are_those_of_the_schema() {
    use semio_s_artifact_norm_en1997_checks::input_bounds::{input_bounds, Range};
    use std::collections::BTreeSet;
    let schema: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(family_any_dir().join("🧬️schema/📸️snapshot/🔣️.json")).expect("readable schema")).expect("JSON schema");
    let mut declared = BTreeSet::new();
    for (definition, body) in schema["$defs"].as_object().expect("definitions") {
        for (field, rule) in body["properties"].as_object().into_iter().flatten().filter(|(_, rule)| rule["type"] == serde_json::json!(["number", "null"])) {
            let range = match (rule["exclusiveMinimum"].as_f64(), rule["minimum"].as_f64(), rule["maximum"].as_f64(), rule["exclusiveMaximum"].as_f64()) {
                (Some(_), None, None, None) => Range::Positive,
                (None, Some(_), None, None) => Range::NotNegative,
                (None, Some(_), None, Some(limit)) => Range::Below(limit),
                (Some(_), None, Some(limit), None) => Range::PositiveUpTo(limit),
                _ => continue,
            };
            declared.insert((definition.clone(), field.clone(), format!("{range:?}")));
        }
    }
    let mut doc = fields_entered();
    doc.footings[0].base_interface_friction_deg = Some(20.0);
    let plain: BTreeSet<_> = input_bounds(&semio_s_artifact_norm_en1997_model::showcase_demo()).into_iter().map(|bound| (bound.definition.to_owned(), bound.field.to_owned(), format!("{:?}", bound.range))).collect();
    let entered: BTreeSet<_> = input_bounds(&doc).into_iter().map(|bound| (bound.definition.to_owned(), bound.field.to_owned(), format!("{:?}", bound.range))).filter(|bound| !plain.contains(bound)).collect();
    assert_eq!(entered, declared);
    assert_eq!(declared.len(), 11);
    doc.anchors[0].spacing = Some(-1.0);
    assert!(check_project(&doc).checks.iter().any(|check| check.id == "en1997.input.spacing.anchors.anchor-A1" && check.status == CheckStatus::Fail));
}
