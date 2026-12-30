/// 🕳️ Missing-input laws: a verification whose demand is entered never disappears; it names the fields to enter in English and German, and a zero that means "none" says so.

fn verdict_of(doc: &En1997Snapshot, id: &str) -> semio_s_plugin_norm_compliance::CheckResult {
    check_project(doc).checks.into_iter().find(|c| c.id == id).unwrap_or_else(|| panic!("{id} disappeared"))
}

/// 🏷️ The explanation names the entry's row by its id in both languages and never by a document path.
fn names_the_row(check: &semio_s_plugin_norm_compliance::CheckResult, path: &str) -> bool {
    let id = path.rsplit_once("[id=").map_or("", |(_, rest)| rest.split(']').next().unwrap_or(rest));
    [&check.explanation.en, &check.explanation.de].iter().all(|text| text.contains(id) && !text.contains("[id="))
}

fn assert_open(doc: &En1997Snapshot, id: &str, status: CheckStatus, fields: &[&str]) {
    let check = verdict_of(doc, id);
    assert_eq!(check.status, status, "{id}: {}", check.explanation.en);
    let paths: Vec<&str> = check.remedies.iter().map(|r| r.target.path.as_str()).collect();
    assert_eq!(paths, fields, "{id} names exactly the open fields");
    for field in fields {
        assert!(names_the_row(&check, field), "{id}: {field} is missing in {:?}", check.explanation);
    }
    assert!(check.remedies.iter().all(|r| r.action.en.starts_with("Enter") && !r.action.de.is_empty() && r.action.en != r.action.de), "{id} remedies in both languages");
    assert!(!check_project(doc).complies());
}

fn assert_none(doc: &En1997Snapshot, id: &str) {
    let check = verdict_of(doc, id);
    assert_eq!(check.status, CheckStatus::NotApplicable, "{id}");
    assert!(!check.explanation.en.is_empty() && check.explanation.en != check.explanation.de, "{id} says why in both languages");
}

fn oedometer_demo() -> En1997Snapshot {
    let mut doc = compliant_demo();
    let test = &mut doc.lab_tests[0];
    test.kind = semio_s_artifact_norm_en1997_model::LabTestKind::Oedometer;
    (test.void_ratio, test.compression_index, test.stress_increment) = (0.9, 0.25, 100_000.0);
    (test.secondary_compression_index, test.consolidation_time, test.design_life) = (0.01, 180.0, 1.0e9);
    test.swelling_index = 0.025;
    doc
}

fn placed_demo(offsets: [f64; 3]) -> En1997Snapshot {
    let mut doc = compliant_demo();
    let footing = doc.footings[0].clone();
    doc.footings = ["a", "b", "c"].iter().map(|id| semio_s_artifact_norm_en1997_model::SpreadFoundation { id: (*id).into(), ..footing.clone() }).collect();
    doc.placements = ["a", "b", "c"].iter().zip(offsets).map(|(id, x)| semio_s_artifact_norm_en1997_model::Placement { id: (*id).into(), x, y: 0.0, z: 0.0, yaw: 0.0 }).collect();
    doc
}

#[test]
fn a_head_load_without_stiffness_or_subgrade_fails_the_deflection_and_no_head_load_does_not_apply() {
    let id = "en1997.pile-04.deflection.pile-P1";
    let mut doc = compliant_demo();
    doc.piles[0].horizontal_subgrade_modulus = 0.0;
    assert_open(&doc, id, CheckStatus::Fail, &["piles[id=pile-P1].horizontalSubgradeModulus"]);
    doc.piles[0].bending_stiffness_ei = 0.0;
    assert_open(&doc, id, CheckStatus::Fail, &["piles[id=pile-P1].bendingStiffnessEi", "piles[id=pile-P1].horizontalSubgradeModulus"]);
    doc.piles[0].lateral_head_load = 0.0;
    assert_none(&doc, id);
}

#[test]
fn a_compressed_pile_without_stiffness_leaves_the_buckling_unverified() {
    let id = "en1997.pile-07.buckling.pile-P1";
    let mut doc = compliant_demo();
    doc.piles[0].bending_stiffness_ei = 0.0;
    assert_open(&doc, id, CheckStatus::UnverifiedBasis, &["piles[id=pile-P1].bendingStiffnessEi"]);
    doc.piles[0].compression_permanent = 0.0;
    doc.piles[0].variable_actions.clear();
    assert_open(&doc, id, CheckStatus::UnverifiedBasis, &["piles[id=pile-P1].compressionPermanent"]);
    doc.piles[0].tension_permanent = 50_000.0;
    assert_none(&doc, id);
}

#[test]
fn an_oedometer_series_without_void_ratio_leaves_both_settlements_unverified() {
    let mut doc = oedometer_demo();
    assert!(verdict_of(&doc, "en1997.sls-02.s_c.lab-T1").remedies.is_empty());
    assert!(verdict_of(&doc, "en1997.sls-03.s_sec.lab-T1").remedies.is_empty());
    doc.lab_tests[0].void_ratio = 0.0;
    for id in ["en1997.sls-02.s_c.lab-T1", "en1997.sls-03.s_sec.lab-T1"] {
        assert_open(&doc, id, CheckStatus::UnverifiedBasis, &["labTests[id=lab-T1].voidRatio"]);
    }
    let mut doc = oedometer_demo();
    doc.lab_tests[0].stress_increment = 0.0;
    assert_open(&doc, "en1997.sls-02.s_c.lab-T1", CheckStatus::UnverifiedBasis, &["labTests[id=lab-T1].stressIncrement"]);
    doc.lab_tests[0].compression_index = 0.0;
    doc.lab_tests[0].design_life = 60.0;
    assert_none(&doc, "en1997.sls-02.s_c.lab-T1");
    assert_none(&doc, "en1997.sls-03.s_sec.lab-T1");
}

#[test]
fn dynamic_tests_without_a_usable_series_leave_the_pile_resistance_unverified() {
    let id = "en1997.pile-08.compression.pile-P1";
    let mut doc = compliant_demo();
    assert_none(&doc, id);
    let pile = &mut doc.piles[0];
    (pile.dynamic_test_count, pile.dynamic_resistance_mean, pile.dynamic_resistance_min) = (3.0, 2.0e6, 2.5e6);
    assert_open(&doc, id, CheckStatus::UnverifiedBasis, &["piles[id=pile-P1].dynamicResistanceMin"]);
    doc.piles[0].dynamic_resistance_min = 1.8e6;
    assert!(verdict_of(&doc, id).remedies.is_empty());
    doc.piles[0].hammer_weight = 100_000.0;
    assert_open(&doc, "en1997.pile-08.r_driving.pile-P1", CheckStatus::UnverifiedBasis, &["piles[id=pile-P1].hammerEfficiency", "piles[id=pile-P1].dropHeight", "piles[id=pile-P1].setPerBlow", "piles[id=pile-P1].elasticCompression"]);
}

#[test]
fn a_well_without_permeability_or_water_depth_leaves_the_discharge_unverified() {
    let id = "en1997.dew-01.q.water-gravel";
    let mut doc = compliant_demo();
    assert_none(&doc, id);
    doc.layer_waters[0].well_radius = 0.3;
    doc.layer_waters[0].permeability = 0.0;
    assert_open(&doc, id, CheckStatus::UnverifiedBasis, &["layerWaters[id=water-gravel].wellWaterDepth", "layerWaters[id=water-gravel].permeability"]);
}

#[test]
fn a_partly_entered_reinforcement_is_unverified_and_its_width_is_never_assumed() {
    let id = "en1997.rw-09.t_max.wall-W1";
    let mut doc = compliant_demo();
    assert_none(&doc, id);
    doc.retaining_walls[0].reinforcement_spacing = 0.6;
    doc.retaining_walls[0].reinforcement_friction = 0.8;
    assert_open(&doc, id, CheckStatus::UnverifiedBasis, &["retainingWalls[id=wall-W1].reinforcementWidth"]);
}

#[test]
fn a_pile_without_a_material_modulus_leaves_the_settlement_unverified() {
    let mut doc = compliant_demo();
    doc.piles[0].concrete_class = semio_s_artifact_norm_en1997_model::PileConcreteClass::NotGiven;
    assert_open(&doc, "en1997.pile-09.s_total.pile-P1", CheckStatus::UnverifiedBasis, &["piles[id=pile-P1].concreteClass"]);
}

#[test]
fn settling_ground_without_soil_layers_leaves_the_downdrag_unverified() {
    let id = "en1997.pile-05.downdrag.pile-P1";
    let mut doc = compliant_demo();
    assert_none(&doc, id);
    doc.piles[0].settling_thickness = 3.0;
    doc.layers.clear();
    assert_open(&doc, id, CheckStatus::UnverifiedBasis, &["layers"]);
}

#[test]
fn a_vertical_seismic_coefficient_alone_fails_the_seismic_sliding() {
    let mut doc = compliant_demo();
    doc.retaining_walls[0].seismic_kv = 0.05;
    assert_open(&doc, "en1998.5.7.3.seismic-sliding.wall-W1", CheckStatus::Fail, &["retainingWalls[id=wall-W1].seismicKh"]);
}

#[test]
fn a_wall_without_height_or_backfill_weight_fails_its_inputs() {
    let id = "en1997.input.retainingWalls.wall-W1";
    let mut doc = compliant_demo();
    assert!(!check_project(&doc).checks.iter().any(|c| c.id == id));
    doc.retaining_walls[0].backfill_gamma = 0.0;
    assert_open(&doc, id, CheckStatus::Fail, &["retainingWalls[id=wall-W1].backfillGamma"]);
    doc.retaining_walls[0].height = 0.0;
    assert_open(&doc, id, CheckStatus::Fail, &["retainingWalls[id=wall-W1].height", "retainingWalls[id=wall-W1].backfillGamma"]);
}

#[test]
fn a_depth_outside_the_soil_layers_fails_and_no_ground_is_ever_assumed() {
    let mut doc = compliant_demo();
    assert!(!check_project(&doc).checks.iter().any(|c| c.id.starts_with("en1997.input.")));
    let bottom = doc.layers.iter().map(|l| l.depth_bottom).fold(0.0, f64::max);
    doc.footings[0].embedment = bottom + 1.0;
    doc.embedded_walls[0].embedment = 2.0 * (bottom + 1.0);
    for id in ["en1997.input.footings.footing-F1", "en1997.input.embeddedWalls.ewall-E1"] {
        let check = verdict_of(&doc, id);
        assert!(check.status == CheckStatus::Fail && check.remedies.iter().all(|r| r.target.path == "layers"), "{id}");
    }
    doc.layers.clear();
    let report = check_project(&doc);
    assert!(report.checks.iter().any(|c| c.id == "en1997.input.footings.footing-F1" && c.status == CheckStatus::Fail));
    assert!(!report.checks.iter().any(|c| c.id.starts_with("en1997.6.5.bearing.")), "no bearing resistance on assumed ground");
}

#[test]
fn an_unplaced_footing_is_unverified_and_two_footings_at_one_position_fail() {
    let mut doc = placed_demo([0.0, 6.0, 6.0]);
    assert_open(&doc, "en1997.6.6.coincident.b.c", CheckStatus::Fail, &["placements[id=c].x"]);
    doc.placements.pop();
    assert_open(&doc, "en1997.6.6.placement.c", CheckStatus::UnverifiedBasis, &["placements"]);
}

fn assert_refused(doc: &En1997Snapshot, id: &str) {
    let check = verdict_of(doc, id);
    assert_eq!(check.status, CheckStatus::UnverifiedBasis, "{id}: {}", check.explanation.en);
    assert!(!check.remedies.is_empty() && check.explanation.en != check.explanation.de, "{id} says what to enter in both languages");
    assert!(!check_project(doc).complies(), "{id} counts in the overall verdict");
}

#[test]
fn an_anchor_force_without_tests_or_bond_stress_counts_in_the_verdict() {
    let mut doc = compliant_demo();
    doc.anchors[0].bond_stress = 0.0;
    assert_none(&doc, "en1997.anc-02.pullout.anchor-A1");
    doc.anchors[0].tests.clear();
    assert_refused(&doc, "en1997.anc-01.input.anchor-A1");
    assert_open(&doc, "en1997.anc-02.pullout.anchor-A1", CheckStatus::UnverifiedBasis, &["anchors[id=anchor-A1].bondStress"]);
    doc.anchors[0].design_force = 0.0;
    for id in ["en1997.anc-01.pullout.anchor-A1", "en1997.anc-02.pullout.anchor-A1", "en1997.anc-03.a_d.anchor-A1", "en1997.anc-04.tendon.anchor-A1"] {
        assert_open(&doc, id, CheckStatus::UnverifiedBasis, &["anchors[id=anchor-A1].designForce"]);
    }
}

#[test]
fn a_horizontal_anchor_is_evaluated() {
    let mut doc = compliant_demo();
    doc.anchors[0].inclination_deg = 0.0;
    let report = check_project(&doc);
    assert!(report.checks.iter().any(|c| c.id == "en1997.anc-03.a_d.anchor-A1") && !report.checks.iter().any(|c| c.id.starts_with("en1997.anc-03.input.")));
}

#[test]
fn refused_catalogue_inputs_of_an_entity_count_in_the_verdict() {
    let mut doc = compliant_demo();
    doc.embedded_walls[0].phi_deg = 0.0;
    assert_refused(&doc, "en1997.rw-07.input.ewall-E1");
    let mut doc = compliant_demo();
    doc.pile_groups[0].spacing = 0.0;
    assert_refused(&doc, "en1997.pile-06.input.group-G1");
    let mut doc = compliant_demo();
    doc.lab_tests[0].points.pop();
    assert_refused(&doc, "en1997.gi-12.input.lab-T1");
    assert_refused(&doc, "en1997.gi-17.input.lab-T1");
    let mut doc = compliant_demo();
    doc.layer_waters[0].flow_length = 0.0;
    assert_refused(&doc, "en1997.hyd-01.input.water-gravel");
}

#[test]
fn an_effect_the_document_shows_as_absent_does_not_apply() {
    let mut doc = compliant_demo();
    doc.retaining_walls[0].surcharge = 0.0;
    (doc.piles[0].compression_permanent, doc.piles[0].tension_permanent) = (0.0, 50_000.0);
    doc.piles[0].variable_actions.clear();
    for id in ["en1997.rw-10.q_z.wall-W1", "en1998.5.7.3.seismic-sliding.wall-W1", "en1997.pile-09.s_total.pile-P1"] {
        assert_none(&doc, id);
    }
}

#[test]
fn a_total_stress_without_pore_pressure_leaves_the_heave_unverified() {
    let id = "en1997.10.hyd.upl-U1";
    let mut doc = compliant_demo();
    doc.uplift_cases[0].pore_pressure = 0.0;
    assert_open(&doc, id, CheckStatus::UnverifiedBasis, &["upliftCases[id=upl-U1].porePressure"]);
    doc.uplift_cases[0].total_stress = 0.0;
    assert_open(&doc, id, CheckStatus::UnverifiedBasis, &["upliftCases[id=upl-U1].totalStress", "upliftCases[id=upl-U1].porePressure"]);
}

#[test]
fn a_slip_circle_outside_the_slope_leaves_the_stability_unverified() {
    let mut doc = compliant_demo();
    (doc.slopes[0].circle_centre_x, doc.slopes[0].circle_centre_z, doc.slopes[0].circle_radius) = (0.0, 100.0, 1.0);
    doc.slopes[0].width = 10.0;
    assert_refused(&doc, "en1997.11.bishop-entered.slope-S1");
    assert_refused(&doc, "en1997.11.bishop3d-entered.slope-S1");
    assert!(verdict_of(&doc, "en1997.11.bishop.slope-S1").utilization > 0.0, "the search does not depend on the entered circle");
}

/// 🌀️ The layers end 0.15 m below the crest and the search takes no body thinner than 0.20 m, so no searched circle has a factor, while a skin entered at the edge of the crest stays inside them. Its utilisations 0.56 and 1.65 are those of the Python oracle.
#[test]
fn an_entered_circle_never_verifies_a_slope_without_a_searched_one_and_its_failure_stays() {
    let mut doc = compliant_demo();
    doc.layers.truncate(1);
    doc.layers[0].depth_bottom = 0.15;
    let slope = &mut doc.slopes[0];
    (slope.circle_centre_x, slope.circle_centre_z, slope.circle_radius, slope.width) = (0.35, 5.0016, 1.1427, 10.0);
    for (phi, own, utilisation) in [(32.0, CheckStatus::UnverifiedBasis, 0.562_592), (12.0, CheckStatus::Fail, 1.653_897)] {
        doc.layers[0].phi_prime_deg = phi;
        for family in ["bishop", "bishop3d"] {
            assert_refused(&doc, &format!("en1997.11.{family}.slope-S1"));
            assert_eq!(verdict_of(&doc, &format!("en1997.11.{family}.slope-S1")).utilization, 0.0);
            let entered = verdict_of(&doc, &format!("en1997.11.{family}-entered.slope-S1"));
            assert!(entered.status == own && (entered.utilization / utilisation - 1.0_f64).abs() < 1e-2, "{family} {phi}: {:?} {}", entered.status, entered.utilization);
        }
    }
}

#[test]
fn a_cancelled_search_leaves_the_slope_unverified_although_a_circle_is_entered() {
    use semio_s_artifact_norm_en1997_checks::check_project_scoped;
    use semio_s_plugin_norm_compliance::incremental_evaluation::Scope;
    let mut doc = compliant_demo();
    let slope = &mut doc.slopes[0];
    (slope.circle_centre_x, slope.circle_centre_z, slope.circle_radius, slope.width) = (4.0, 9.0, 10.0, 10.0);
    let report = check_project_scoped(&doc, Scope::All, &mut |_| false);
    for id in ["en1997.11.bishop.slope-S1", "en1997.11.bishop3d.slope-S1"] {
        let check = report.checks.iter().find(|c| c.id == id).unwrap_or_else(|| panic!("{id}"));
        assert!(check.status == CheckStatus::UnverifiedBasis && check.utilization == 0.0 && !check.remedies.is_empty(), "{id}: {:?}", check.status);
    }
    assert!(report.checks.iter().any(|c| c.id == "en1997.11.bishop-entered.slope-S1" && c.utilization > 0.0));
    assert!(!report.complies());
}

#[test]
fn a_settlement_sum_that_ends_in_stressed_ground_is_unverified_and_states_the_ratio() {
    let id = "en1997.6.6.settlement.footing-F1";
    let mut doc = compliant_demo();
    assert!(!verdict_of(&doc, id).explanation.en.contains("still above"));
    doc.layers.truncate(1);
    doc.layers[0].depth_bottom = 2.5;
    let check = verdict_of(&doc, id);
    assert_eq!(check.status, CheckStatus::UnverifiedBasis, "{}", check.explanation.en);
    let ratio = part_1::remaining_stress_ratio(&doc.layers, 2.5, 2.5, 1.5, 100_000.0, 4.0).expect("stress remains");
    assert!(ratio > 0.2 && check.utilization > 0.0 && check.explanation.en.contains("σ_z/σ′_v0=") && check.explanation.de.contains("σ_z/σ′_v0="));
    assert!(check.remedies.iter().all(|r| r.target.path == "layers"));
}

#[test]
fn slip_circles_below_the_entered_layers_have_no_factor() {
    let id = "en1997.11.bishop.slope-S1";
    let mut doc = compliant_demo();
    assert!(!verdict_of(&doc, id).explanation.en.contains("no soil layer is entered"));
    doc.layers[0].depth_bottom = 6.0;
    doc.layers.truncate(1);
    let check = verdict_of(&doc, id);
    assert!(check.status == CheckStatus::UnverifiedBasis && check.utilization > 0.0 && check.explanation.en.contains("no soil layer is entered"), "{:?}", check.explanation);
    (doc.slopes[0].circle_centre_x, doc.slopes[0].circle_centre_z, doc.slopes[0].circle_radius) = (3.0, 6.0, 9.5);
    let chosen = verdict_of(&doc, "en1997.11.bishop-entered.slope-S1");
    assert!(chosen.status == CheckStatus::UnverifiedBasis && chosen.utilization == 0.0, "{:?}", chosen.explanation);
    assert!(chosen.remedies.iter().all(|r| r.target.path == "layers"));
}

#[test]
fn a_weak_layer_cut_only_by_the_slice_bases_lowers_the_slope_factor() {
    let layers = compliant_demo().layers;
    let mut weak = layers.clone();
    weak[0].depth_bottom = 4.5;
    weak[1].depth_top = 4.5;
    weak[1].phi_prime_deg = 10.0;
    let mut strong = weak.clone();
    strong[1].phi_prime_deg = 32.0;
    let factor = |layers: &[semio_s_artifact_norm_en1997_model::SoilLayer]| part_1::bishop_circle(layers, "layer-sand", 4.0, 25.0, 14.0, 0.0, 100.0, 1.25, 1.25, 3.0, 8.0, 9.0).expect("known layer").factor;
    assert!(factor(&weak) < factor(&strong), "{} against {}", factor(&weak), factor(&strong));
}

#[test]
fn an_immediate_settlement_over_ground_that_ends_above_twice_the_width_is_unverified() {
    let id = "en1997.6.6.elastic.footing-F1";
    let mut doc = compliant_demo();
    doc.layers.truncate(1);
    doc.layers[0].depth_bottom = 6.5;
    assert!(!verdict_of(&doc, id).remedies.iter().any(|r| r.target.path == "layers"), "1.5 m + 2 x 2.5 m is covered");
    doc.layers[0].depth_bottom = 6.0;
    let check = verdict_of(&doc, id);
    assert!(check.status == CheckStatus::UnverifiedBasis && check.utilization > 0.0 && check.explanation.en.contains("6.50 m"), "{}", check.explanation.en);
    assert!(check.remedies.iter().all(|r| r.target.path == "layers"));
}

#[test]
fn settlement_differences_that_rest_on_an_unverified_settlement_are_unverified() {
    let ids = ["en1997.6.6.angular.el.a.b", "en1997.6.6.angular.oed.a.b", "en1997.6.6.tilt.el", "en1997.6.6.tilt.oed"];
    let mut doc = placed_demo([0.0, 6.0, 12.0]);
    for id in ids {
        assert!(!verdict_of(&doc, id).explanation.en.contains("itself unverified"), "{id}");
    }
    doc.layers.truncate(1);
    doc.layers[0].depth_bottom = 2.5;
    for id in ids {
        let check = verdict_of(&doc, id);
        assert!(check.status == CheckStatus::Fail || (check.status == CheckStatus::UnverifiedBasis && check.explanation.en.contains("itself unverified") && check.explanation.de.contains("nicht nachgewiesen")), "{id}: {:?}", check.explanation);
    }
    assert!(ids.iter().any(|id| verdict_of(&doc, id).explanation.en.contains("itself unverified")));
}

/// 📏️ The bounds the evaluation enforces are the bounds the snapshot schema declares; the count is fixed, so neither list can lose a field unnoticed.
#[test]
fn the_input_bounds_are_the_105_bounds_of_the_snapshot_schema() {
    use semio_s_artifact_norm_en1997_checks::input_bounds::{input_bounds, Range};
    use std::collections::BTreeSet;
    let schema: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(family_any_dir().join("🧬️schema/📸️snapshot/🔣️.json")).expect("readable schema")).expect("JSON schema");
    let mut declared = BTreeSet::new();
    let definitions = schema["$defs"].as_object().expect("definitions").iter().map(|(name, body)| (name.as_str(), body)).chain([("", &schema)]);
    for (definition, body) in definitions {
        for (field, rule) in body["properties"].as_object().into_iter().flatten().filter(|(_, rule)| rule["type"] == "number") {
            let range = match (rule["exclusiveMinimum"].as_f64(), rule["minimum"].as_f64(), rule["maximum"].as_f64()) {
                (Some(_), None, None) => Range::Positive,
                (None, Some(_), None) if rule.get("exclusiveMaximum").is_none() => Range::NotNegative,
                (None, Some(_), Some(limit)) => Range::UpTo(limit),
                _ => continue,
            };
            declared.insert((definition.to_owned(), field.clone(), format!("{range:?}")));
        }
    }
    let documents = [compliant_demo(), noncompliant_demo(), semio_s_artifact_norm_en1997_model::showcase_demo()];
    let enforced: BTreeSet<_> = documents.iter().flat_map(input_bounds).map(|bound| (bound.definition.to_owned(), bound.field.to_owned(), format!("{:?}", bound.range))).collect();
    assert_eq!(enforced, declared);
    assert_eq!(declared.len(), 105);
}

#[test]
fn a_number_outside_its_schema_bounds_fails_under_the_label_of_its_field() {
    let changed = |change: fn(&mut En1997Snapshot)| {
        let mut doc = compliant_demo();
        change(&mut doc);
        doc
    };
    let clean = check_project(&compliant_demo());
    type Case = (fn(&mut En1997Snapshot), &'static str, &'static str, &'static str, &'static str);
    let cases: [Case; 4] = [
        (|d| d.layers[0].poisson_ratio = 0.6, "poissonRatio.layers.layer-sand", "layers[id=layer-sand].poissonRatio", "Poisson ratio ν (layer-sand) = 0.6 is", "Querdehnzahl ν (layer-sand) = 0,6 ist"),
        (|d| d.anchors[0].design_force = -1.0, "designForce.anchors.", ".designForce", " (anchor-A1) = -1 is", " (anchor-A1) = -1 ist"),
        (|d| d.footings[0].width = 0.0, "width.footings.footing-F1", "footings[id=footing-F1].width", "Width B (footing-F1) = 0 is", "Breite B (footing-F1) = 0 ist"),
        (|d| d.investigation_depth = -1.0, "investigationDepth.project", "investigationDepth", "Investigation depth = -1 is", "Aufschlusstiefe = -1 ist"),
    ];
    for (change, key, path, en, de) in cases {
        let prefix = format!("en1997.input.{key}");
        assert!(!clean.checks.iter().any(|c| c.id.starts_with(&prefix)), "{key} fails in the clean document");
        let report = check_project(&changed(change));
        let check = report.checks.iter().find(|c| c.id.starts_with(&prefix)).unwrap_or_else(|| panic!("{key} is missing"));
        assert_eq!(check.status, CheckStatus::Fail, "{key}");
        assert!(check.explanation.en.contains(en) && check.explanation.de.contains(de) && check.remedies.iter().any(|r| r.target.path.ends_with(path)), "{key}: {:?}", check.explanation);
        assert!(!report.complies());
    }
}

#[test]
fn a_slice_weighs_every_layer_it_cuts_so_splitting_a_layer_changes_nothing_and_a_gap_leaves_no_factor() {
    let id = "en1997.11.bishop-entered.slope-S1";
    let mut whole = compliant_demo();
    (whole.slopes[0].circle_centre_x, whole.slopes[0].circle_centre_z, whole.slopes[0].circle_radius) = (4.0, 9.0, 10.0);
    let mut split = whole.clone();
    let mut lower = split.layers[0].clone();
    (lower.id, lower.depth_top) = ("layer-sand-lower".into(), 1.0);
    split.layers[0].depth_bottom = 1.0;
    split.layers.insert(1, lower);
    assert!((verdict_of(&whole, id).utilization - verdict_of(&split, id).utilization).abs() < 1e-9);
    let mut heavy = split.clone();
    heavy.layers[0].gamma *= 1.5;
    assert!((verdict_of(&heavy, id).utilization - verdict_of(&split, id).utilization).abs() > 1e-6, "a thin upper layer carries weight");
    split.layers[1].depth_top = 1.5;
    assert_eq!(verdict_of(&split, id).status, CheckStatus::UnverifiedBasis);
    assert_eq!(verdict_of(&split, id).utilization, 0.0);
}

/// 0️⃣ A document in which numbers were left at 0: no such entry makes a check pass, every row names the field, and a failure that the other entries prove stays a failure.
#[test]
fn a_forgotten_entry_never_makes_a_check_pass_and_a_proven_failure_stays() {
    use semio_s_artifact_norm_en1997_io::text::snapshot::decode_en1997_snapshot_json;
    let doc = decode_en1997_snapshot_json(include_str!("../../../../🧪️tests/🧫️fixtures/🚦️check-outcome/forgotten-entries/🔣️.json")).expect("decode");
    let report = check_project(&doc);
    let open = [
        ("en1997.11.bishop.slope-S1", "layers[id=layer-clay].phiPrimeDeg"),
        ("en1997.11.bishop.slope-S2", "slopes[id=slope-S2].angleDeg"),
        ("en1997.slope-03.infinite_slope.slope-S2", "layers[id=layer-clay].phiPrimeDeg"),
        ("en1997.6.5.bearing.footing-F2.lc-bsP", "footings[id=footing-F2].loadCases[id=lc-bsP].verticalPermanent"),
        ("en1997.6.5.4.eccentricity.footing-F2.lc-bsP", "footings[id=footing-F2].loadCases[id=lc-bsP].verticalPermanent"),
        ("en1997.a6.6.5.kern.footing-F2.lc-bsP", "footings[id=footing-F2].loadCases[id=lc-bsP].verticalPermanent"),
        ("en1997.6.5.4.eccentricity.footing-F1.lc-bsP", "footings[id=footing-F1].loadCases[id=lc-bsP].variableActions[id=snow-load].vertical"),
        ("en1997.6.6.settlement.footing-F1", "footings[id=footing-F1].loadCases[id=lc-bsP].variableActions[id=snow-load].vertical"),
        ("en1997.6.6.settlement.footing-F2", "footings[id=footing-F2].loadCases[id=lc-bsP].verticalPermanent"),
        ("en1997.6.6.elastic.footing-F2", "footings[id=footing-F2].loadCases[id=lc-bsP].verticalPermanent"),
        ("en1997.footing.footing-F3.loads", "footings[id=footing-F3].loadCases"),
        ("en1997.6.6.settlement.footing-F3", "footings[id=footing-F3].loadCases"),
        ("en1997.7.6.2.compression.pile-P1", "piles[id=pile-P1].compressionPermanent"),
        ("en1997.pile-07.buckling.pile-P1", "piles[id=pile-P1].compressionPermanent"),
        ("en1997.pile-09.s_total.pile-P2", "piles[id=pile-P2].compressionPermanent"),
        ("en1997.9.earthPressure.wall-W1", "retainingWalls[id=wall-W1].ocr"),
        ("en1997.9.sliding.wall-W1", "retainingWalls[id=wall-W1].ocr"),
        ("en1997.10.upl.upl-U1", "upliftCases[id=upl-U1].permanentDestabilizing"),
        ("en1997.10.hyd.upl-U1", "upliftCases[id=upl-U1].totalStress"),
        ("en1997.pile-06.max_pile.group-G1", "pileGroups[id=group-G1].capVertical"),
        ("en1997.pile-06.block.group-G1", "pileGroups[id=group-G1].capVertical"),
        ("en1997.hyd-01.heave.water-gravel", "layerWaters[id=water-gravel].headDifference"),
        ("en1997.2.declared.phi.layer-gravel", "investigations[id=cpt-2].readings[id=c2-10].measurement"),
        ("en1997.2.phi.derived.layer-lower-gravel", "layers[id=layer-lower-gravel].cptQc"),
        ("en1997.layer.model.layer-lower-gravel", "layers[id=layer-lower-gravel].gammaPrime"),
    ];
    for (id, field) in open {
        let check = report.checks.iter().find(|c| c.id == id).unwrap_or_else(|| panic!("{id} disappeared"));
        assert_eq!(check.status, CheckStatus::UnverifiedBasis, "{id}: {}", check.explanation.en);
        assert!(check.remedies.iter().any(|r| r.target.path == field), "{id} names {field}: {:?}", check.remedies.iter().map(|r| &r.target.path).collect::<Vec<_>>());
        assert_ne!(check.explanation.en, check.explanation.de, "{id} explains itself in both languages");
    }
    for id in ["en1997.gi-12.phi_layer.lab-T1", "en1997.gi-17.phi_assumed.lab-T1"] {
        let check = report.checks.iter().find(|c| c.id == id).unwrap_or_else(|| panic!("{id} disappeared"));
        assert!(check.status == CheckStatus::UnverifiedBasis && check.explanation.en.contains("pt-1") && check.explanation.de.contains("pt-1"), "{id}: {:?} {}", check.status, check.explanation.en);
    }
    let compression = report.checks.iter().find(|c| c.id == "en1997.7.6.2.compression.pile-P3").expect("compression");
    assert!(compression.status == CheckStatus::Fail && compression.utilization > 1.0, "the entered variable load alone proves the failure: {}", compression.utilization);
    assert!(!report.complies());
}

/// 🧪️ A laboratory series is compared with the strength of its layer. A layer without φ′, c′ and c_u has none, so the comparison is open and names the layer; the same series on a layer with a strength is unaffected.
#[test]
fn a_laboratory_series_on_a_layer_without_strength_is_open_and_names_the_layer() {
    use semio_s_artifact_norm_en1997_io::text::snapshot::decode_en1997_snapshot_json;
    let mut doc = decode_en1997_snapshot_json(include_str!("../../../../🧪️tests/🧫️fixtures/🚦️check-outcome/ground-without-strength/🔣️.json")).expect("decode");
    let (en, de) = ("strength of the soil layer, φ′, c′ or c_u (layer-lower-gravel)", "Festigkeit der Bodenschicht, φ′, c′ oder c_u (layer-lower-gravel)");
    let compared = ["en1997.gi-12.phi_layer.lab-T2", "en1997.gi-12.c_layer.lab-T2", "en1997.gi-17.phi_assumed.lab-T2", "en1997.gi-17.c_assumed.lab-T2", "en1997.gi-11.phi_layer.lab-T3", "en1997.gi-11.c_layer.lab-T3"];
    for id in compared {
        let check = verdict_of(&doc, id);
        assert!(check.status == CheckStatus::UnverifiedBasis && check.explanation.en.contains(en) && check.explanation.de.contains(de), "{id}: {:?} {}", check.status, check.explanation.en);
    }
    assert!(!verdict_of(&doc, "en1997.gi-12.phi_layer.lab-T1").explanation.en.contains("rests on an entry of 0"));
    let slope = verdict_of(&doc, "en1997.11.bishop.slope-S2");
    assert!(slope.status == CheckStatus::UnverifiedBasis && slope.remedies.iter().any(|r| r.target.path == "slopes[id=slope-S2].length"), "{}", slope.explanation.en);
    let layer = doc.layers.iter_mut().find(|l| l.id == "layer-lower-gravel").expect("layer");
    layer.phi_prime_deg = 60.0;
    for id in ["en1997.gi-12.phi_layer.lab-T2", "en1997.gi-11.phi_layer.lab-T3"] {
        let check = verdict_of(&doc, id);
        assert!(check.status == CheckStatus::Fail && !check.explanation.en.contains(en), "{id}: {:?} {}", check.status, check.explanation.en);
    }
}

/// ⛰️ A layer without φ′ and c′ that the searched circles reach leaves the slope open; a cohesion alone is a strength, so the slope is verified again.
#[test]
fn a_slope_through_ground_without_strength_is_open_until_the_strength_is_entered() {
    let id = "en1997.11.bishop.slope-S1";
    let mut doc = compliant_demo();
    doc.slopes[0].height = 2.6;
    let entered = verdict_of(&doc, id);
    let cohesion = doc.layers[1].cohesion_effective;
    (doc.layers[1].phi_prime_deg, doc.layers[1].cohesion_effective) = (0.0, 0.0);
    let forgotten = verdict_of(&doc, id);
    assert!(forgotten.status == CheckStatus::UnverifiedBasis && forgotten.remedies.iter().any(|r| r.target.path == format!("layers[id={}].phiPrimeDeg", doc.layers[1].id)), "{}", forgotten.explanation.en);
    doc.layers[1].cohesion_undrained = 0.0;
    for family in ["layer.model", "2.phi.cpt", "2.phi.derived"] {
        let check = verdict_of(&doc, &format!("en1997.{family}.{}", doc.layers[1].id));
        assert!(check.status == CheckStatus::UnverifiedBasis && check.remedies.iter().any(|r| r.target.path.ends_with(".phiPrimeDeg")), "{family}: {}", check.explanation.en);
    }
    doc.layers[1].cohesion_effective = cohesion.max(5_000.0);
    assert!(!verdict_of(&doc, id).remedies.iter().any(|r| r.target.path.ends_with(".phiPrimeDeg")), "a cohesion alone is a strength");
    assert!(entered.remedies.iter().all(|r| !r.target.path.ends_with(".phiPrimeDeg")));
    doc.slopes[0].length = 0.0;
    let unbounded = verdict_of(&doc, id);
    assert!(unbounded.status == CheckStatus::UnverifiedBasis && unbounded.remedies.iter().any(|r| r.target.path == "slopes[id=slope-S1].length"), "{}", unbounded.explanation.en);
}

/// 🔢️ A test count that is no whole number leaves the dynamic tests open; beyond the length of a series the result no longer depends on the count, since ξ5 and ξ6 are constant from 20 tests on.
#[test]
fn a_fractional_test_count_is_refused_and_a_huge_one_gives_the_result_of_a_full_series() {
    let id = "en1997.pile-08.compression.pile-P1";
    let counted = |count: f64| {
        let mut doc = compliant_demo();
        let pile = &mut doc.piles[0];
        (pile.dynamic_test_count, pile.dynamic_resistance_mean, pile.dynamic_resistance_min) = (count, 2.0e6, 1.8e6);
        doc
    };
    for count in [2.5, 1.0e9 + 0.5] {
        assert_open(&counted(count), id, CheckStatus::UnverifiedBasis, &["piles[id=pile-P1].dynamicTestCount"]);
    }
    let full = verdict_of(&counted(64.0), id);
    assert!(full.remedies.is_empty());
    for count in [65.0, 1.0e9, f64::MAX] {
        assert_eq!(verdict_of(&counted(count), id).explanation, full.explanation, "{count}");
    }
}

/// 📏️ Wall heights an edit can leave behind: 0 and a negative one fail under their field and never reverse the range of the water level.
#[test]
fn a_wall_height_of_zero_or_less_fails_and_the_evaluation_ends() {
    for (height, water) in [(0.0, 2.0), (-3.0, 2.0), (-3.0, -1.0), (-1.0e9, 1.0e9)] {
        let mut doc = compliant_demo();
        doc.groundwater_level = water;
        doc.retaining_walls.iter_mut().for_each(|wall| wall.height = height);
        doc.embedded_walls.iter_mut().for_each(|wall| wall.retained_height = height);
        let report = check_project(&doc);
        for field in ["height.retainingWalls.", "retainedHeight.embeddedWalls."] {
            assert!(report.failing().any(|check| check.id.starts_with(&format!("en1997.input.{field}"))), "{field} at {height}");
        }
    }
}

/// 🏔️ Ground without buoyant weight never reaches the stress limit 0.2 σ′_v0: the sum ends at the depth of our model instead of the 10⁹ m layer, and the row stays open with that reason.
#[test]
fn a_settlement_sum_without_a_stress_limit_ends_at_the_depth_of_the_model() {
    let mut doc = compliant_demo();
    doc.groundwater_level = 0.0;
    doc.layers.iter_mut().for_each(|layer| layer.gamma_prime = 0.0);
    let last = doc.layers.len() - 1;
    doc.layers[last].depth_bottom = 1.0e9;
    let mut cut = doc.layers.clone();
    cut[last].depth_bottom = 1.5 + part_1::DEEPEST_SUM_M;
    let settlement = |layers: &[semio_s_artifact_norm_en1997_model::SoilLayer]| part_1::settlement_oedometric_with_gwl(layers, 2.5, 2.5, 1.5, 1.0e7, 0.0).0;
    assert!(settlement(&doc.layers) > 0.0 && settlement(&doc.layers) == settlement(&cut));
    assert_eq!(part_1::summed_depth(&doc.layers, 1.5), 1.5 + part_1::DEEPEST_SUM_M);
    let footing = &mut doc.footings[0];
    footing.settlement_limit = 1.0e9;
    footing.load_cases.iter_mut().for_each(|case| case.vertical_permanent = 1.0e9);
    let check = verdict_of(&doc, "en1997.6.6.settlement.footing-F1");
    assert_eq!(check.status, CheckStatus::UnverifiedBasis);
    assert!(check.explanation.en.contains("outside the range of our model") && check.explanation.de.contains("außerhalb des Bereichs unseres Modells"), "{:?}", check.explanation);
}

/// 🗨️ No text of a check shows a reader the internal name of a field or a document path: titles, explanations, remedies and subjects use the labels of the editor, in English and German, in complete, empty, wrong and unlinked documents.
#[test]
fn no_text_of_a_check_names_an_internal_field() {
    use semio_s_artifact_norm_en1997_io::text::snapshot::decode_en1997_snapshot_json;
    let full = decode_en1997_snapshot_json(include_str!("../../../../🧪️tests/🧫️fixtures/🎪️showcase/🔣️.json")).expect("the full showcase");
    let bare = decode_en1997_snapshot_json(include_str!("../../../../🧪️tests/🧫️fixtures/🚦️check-outcome/ground-without-strength/🔣️.json")).expect("ground without strength");
    let internal: std::collections::BTreeSet<&str> = semio_s_artifact_norm_en1997_checks::field_table().iter().flat_map(|(path, _)| path.split('.')).map(|name| name.trim_end_matches("[]")).filter(|name| name.contains(char::is_uppercase)).collect();
    assert!(internal.len() > 100, "{}", internal.len());
    type Change = fn(&mut En1997Snapshot);
    let changes: [Change; 5] = [
        |_| {},
        |doc| {
            doc.layers[0].poisson_ratio = 0.6;
            doc.layers.iter_mut().for_each(|layer| layer.gamma_prime = 0.0);
            doc.anchors[0].design_force = -1.0;
            doc.anchors[0].test_factor = 0.0;
            doc.footings[0].width = 0.0;
        },
        |doc| {
            doc.anchors[0].wall_id = "gone".into();
            doc.pile_groups[0].pile_id = "gone".into();
            doc.lab_tests[0].layer_id = "gone".into();
            doc.layer_waters[0].layer_id = "gone".into();
            doc.slopes[0].governing_layer_id = "gone".into();
        },
        |doc| {
            doc.lab_tests.iter_mut().flat_map(|test| test.points.iter_mut()).for_each(|point| point.shear_stress = 0.0);
            doc.layer_waters.iter_mut().for_each(|water| water.influence_radius = 0.0);
            doc.footings.iter_mut().flat_map(|footing| footing.load_cases.iter_mut()).for_each(|case| case.vertical_permanent = 0.0);
        },
        |doc| doc.layers.clear(),
    ];
    let word = |text: &str, name: &str| text.split(|letter: char| !letter.is_alphanumeric()).any(|part| part == name);
    let mut found = std::collections::BTreeSet::new();
    let changed = changes.map(|change| {
        let mut doc = full.clone();
        change(&mut doc);
        doc
    });
    for doc in changed.into_iter().chain([bare, compliant_demo(), semio_s_artifact_norm_en1997_model::noncompliant_demo()]) {
        for check in check_project(&doc).checks {
            let copies = [&check.title, &check.explanation, &check.subject.label].into_iter().chain(check.remedies.iter().flat_map(|remedy| [&remedy.action, &remedy.target.label]));
            for text in copies.flat_map(|copy| [copy.en.as_str(), copy.de.as_str()]) {
                if text.contains("[id=") || text.contains("[].") || internal.iter().any(|name| word(text, name)) {
                    found.insert(format!("{}: {text}", check.id));
                }
            }
        }
    }
    assert!(found.is_empty(), "{} texts:\n{}", found.len(), found.into_iter().take(40).collect::<Vec<_>>().join("\n"));
}
