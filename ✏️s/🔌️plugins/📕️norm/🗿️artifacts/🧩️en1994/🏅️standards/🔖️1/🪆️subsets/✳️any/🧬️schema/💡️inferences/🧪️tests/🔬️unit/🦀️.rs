use crate::*;
use protocol::Inference;

#[semio_framework_async_macros::async_test]
async fn inference_determinism_law() {
    let snapshot = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    assert_eq!(En1994Inference::infer(&snapshot).expect("valid materialized inference fixture"), En1994Inference::infer(&snapshot).expect("valid materialized inference fixture"));
}

#[semio_framework_async_macros::async_test]
async fn inference_default_law() {
    assert_eq!(En1994Inference::infer(&En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De)).expect("valid materialized inference fixture"), En1994Inference::default());
}

#[semio_framework_async_macros::async_test]
async fn every_spec_id_is_traced_to_a_check_an_example_document_emits() {
    use semio_s_plugin_norm_compliance::spec_trace::{assert_traced, Emitted};
    let mut detailed = En1994Snapshot::bridge_girder();
    {
        let beam = &mut detailed.beams[0];
        beam.stud_transverse_spacing_m = 0.1;
        beam.stud_edge_distance_m = 0.03;
        beam.transverse_as_top_m2_per_m = 0.001;
        beam.end_plate_width_m = 0.3;
        beam.end_plate_height_m = 0.3;
        beam.end_zone_length_m = 0.5;
    }
    let mut punched = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    punched.slabs[0].actions.push(semio_s_artifact_norm_en1994_model::SlabAction::from(&semio_s_artifact_norm_en1994_model::CharacteristicAction::point_force("P-slab", semio_s_artifact_norm_en1994_model::ActionStage::Composite, semio_s_artifact_norm_en1994_model::ActionKind::Imposed, "B", 20e3)));
    let mut uplifted = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    uplifted.beams[0].actions.iter_mut().filter(|a| a.id == "Q-office").for_each(|a| a.q_area_pa = -12e3);
    let documents = [uplifted, En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De), En1994Snapshot::unpropped_building(), En1994Snapshot::custom_plate_building(), En1994Snapshot::bridge_girder(), En1994Snapshot::fire_demanding(), detailed, punched, En1994Snapshot::full_showcase()];
    let emitted = documents.iter().fold(Emitted::default(), |emitted, doc| emitted.with_checks(evaluate(doc).checks.into_iter().map(|c| c.id))).with_case_catalogue::<semio_s_artifact_norm_en1994_checks::case_catalogue::En1994Cases>(semio_s_plugin_norm_compliance::AnnexChoice::De);
    assert_traced(&semio_s_artifact_norm_en1994_checks::spec_trace::TABLE, &emitted);
}

const SHOWCASE_UNREACHED: &[(&str, &str)] = &[("en1994.6.2.1.reversal", "The showcase has no beam under net uplift; an uplifted beam of its own covers the row.")];

#[semio_framework_async_macros::async_test]
async fn the_full_showcase_alone_reaches_every_check_fragment_of_the_trace() {
    use semio_s_plugin_norm_compliance::spec_trace::{assert_reaches_all_but, Emitted};
    let showcase = En1994Snapshot::full_showcase();
    for (collection, rows) in [("beams", showcase.beams.len()), ("columns", showcase.columns.len()), ("slabs", showcase.slabs.len()), ("placements", showcase.placements.len())] {
        assert!(rows > 0, "the showcase leaves {collection} empty");
    }
    let emitted = Emitted::default().with_checks(evaluate(&showcase).checks.into_iter().map(|c| c.id));
    assert_reaches_all_but(&semio_s_artifact_norm_en1994_checks::spec_trace::TABLE, &emitted, SHOWCASE_UNREACHED);
}

/// 🪝️ A cantilever has its largest moment at the support: the bare steel section at the construction stage, lateral-torsional buckling and the fire resistance must see it although the span moment is zero.
#[test]
fn a_cantilever_loads_the_steel_section_at_its_support() {
    use semio_s_artifact_norm_en1994_checks::part_en1990;
    let mut doc = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    doc.beams[0].support = semio_s_artifact_norm_en1994_model::SupportCondition::Cantilever;
    doc.beams[0].construction = semio_s_artifact_norm_en1994_model::ConstructionMethod::Unpropped;
    let (beam, class) = (&doc.beams[0], doc.reliability_class);
    let uls = part_en1990::uls_construction(&beam.actions, beam.span_m, beam.adjacent_span_m, beam.support, beam.spacing_m, doc.annex, class);
    let fire = part_en1990::fire_combination(&beam.actions, beam.span_m, beam.adjacent_span_m, beam.support, beam.spacing_m, doc.annex, class);
    assert!(uls.m_nm == 0.0 && uls.m_hog_nm.abs() > 1e3 && fire.m_nm == 0.0 && fire.m_hog_nm.abs() > 1e3);
    let report = evaluate(&doc);
    for (prefix, demand) in [("en1994.6.2.1.construction.", uls.m_hog_nm.abs()), ("en1994.1-2.4.3.mfi.", fire.m_hog_nm.abs())] {
        let check = report.checks.iter().find(|c| c.id.starts_with(prefix)).expect(prefix);
        assert!((check.computed.value - demand).abs() < 1e-6 * demand, "{prefix} {} {demand}", check.computed.value);
    }
    assert!(report.checks.iter().any(|c| c.id.starts_with("en1994.6.4.ltb.") && c.utilization > 0.0));
}

fn input_status(doc: &En1994Snapshot, id: &str) -> Option<semio_s_plugin_norm_compliance::CheckStatus> {
    evaluate(doc).checks.iter().find(|c| c.id == id).map(|c| c.status)
}

fn refused(doc: &En1994Snapshot) -> Vec<String> {
    evaluate(doc).checks.into_iter().filter(|c| c.id.starts_with("en1994.input.") && c.status == semio_s_plugin_norm_compliance::CheckStatus::Fail).map(|c| c.id).collect()
}

/// 🟢️ The example documents state every input, so no input check fails.
#[test]
fn complete_examples_have_no_input_error() {
    for doc in [En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::En), En1994Snapshot::unpropped_building(), En1994Snapshot::custom_plate_building(), En1994Snapshot::bridge_girder(), En1994Snapshot::full_showcase()] {
        assert_eq!(refused(&doc), Vec::<String>::new());
    }
}

/// 🏋️ Without `G-slab` the composite stage keeps 0.382 + 1.0 kN/m² of 3.150 kN/m²: the check fails and its remedy raises the largest permanent action by the difference, after which it is gone; without any permanent action the remedy inserts one.
#[test]
fn a_permanent_load_below_the_own_weight_fails() {
    use semio_s_artifact_norm_en1994_model::ActionKind;
    let id = "en1994.input.own-weight.composite.beam-B1";
    let mut doc = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    doc.beams[0].actions.retain(|a| a.id != "G-slab");
    let check = evaluate(&doc).checks.into_iter().find(|c| c.id == id).expect(id);
    assert!((check.utilization - 2.27827778).abs() < 1e-6, "{}", check.utilization);
    assert_eq!(check.remedies[0].target.path, "beams[id=beam-B1].actions[id=G-finishes].qAreaPa");
    let required = check.remedies[0].required.value;
    doc.beams[0].actions.iter_mut().filter(|a| a.id == "G-finishes").for_each(|a| a.q_area_pa = required);
    assert_eq!(refused(&doc), Vec::<String>::new());
    doc.beams[0].actions.retain(|a| a.kind != ActionKind::Permanent);
    let check = evaluate(&doc).checks.into_iter().find(|c| c.id == id).expect(id);
    assert_eq!(check.remedies[0].target.path, "beams[id=beam-B1].actions");
    assert!(check.remedies[0].options[0].contains(r#""stage":"composite""#), "{:?}", check.remedies[0].options);
}

/// 🏗️ An unpropped steel section carries the whole fresh slab: 2.125 kN/m² without the concrete in the ribs is too little, without construction actions there is no demand at all; a propped beam without them states that the check does not apply.
#[test]
fn an_unpropped_beam_needs_its_construction_loads() {
    use semio_s_artifact_norm_en1994_model::{ActionStage, ConstructionMethod};
    use semio_s_plugin_norm_compliance::CheckStatus;
    let id = "en1994.input.own-weight.construction.beam-B1";
    let mut doc = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    doc.beams[0].construction = ConstructionMethod::Unpropped;
    assert_eq!(input_status(&doc, id), Some(CheckStatus::Fail));
    doc.beams[0].actions.retain(|a| a.stage != ActionStage::Construction);
    assert_eq!(input_status(&doc, id), Some(CheckStatus::Fail));
    doc.beams[0].construction = ConstructionMethod::Propped;
    assert_eq!(input_status(&doc, id), None);
    assert_eq!(input_status(&doc, "en1994.6.2.1.construction.beam-B1"), Some(CheckStatus::NotApplicable));
}

/// 🧱️ A slab strip without permanent actions fails, one without variable actions stays open.
#[test]
fn a_slab_without_loads_is_not_a_pass() {
    use semio_s_plugin_norm_compliance::CheckStatus;
    let mut doc = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    doc.slabs[0].actions.clear();
    assert_eq!(input_status(&doc, "en1994.input.own-weight.composite.slab-S1"), Some(CheckStatus::Fail));
    assert_eq!(input_status(&doc, "en1994.input.variable.slab-S1"), Some(CheckStatus::UnverifiedBasis));
    assert_eq!(input_status(&doc, "en1994.9.7.6.punching.slab-S1"), Some(CheckStatus::NotApplicable));
}

/// 🏛️ A column without actions, with length 0 or with an action no combination contains is an input error, not a pass.
#[test]
fn a_column_without_demand_or_length_fails() {
    use semio_s_artifact_norm_en1994_model::ActionStage;
    let base = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let mut doc = base.clone();
    doc.columns[0].actions.clear();
    assert_eq!(refused(&doc), ["en1994.input.actions.col-C1"]);
    let mut doc = base.clone();
    doc.columns[0].length_m = 0.0;
    assert_eq!(refused(&doc), ["en1994.input.dimension.lengthM.col-C1"]);
    let mut doc = base;
    doc.columns[0].actions[0].stage = ActionStage::Construction;
    assert_eq!(refused(&doc), ["en1994.input.unused.G-col.col-C1"]);
}

/// 📏️ Dimensions of 0, too little concrete above the sheeting and a force beyond the span each name their field.
#[test]
fn a_beam_dimension_of_zero_fails() {
    use semio_s_artifact_norm_en1994_model::{ActionKind, ActionStage, CharacteristicAction, CompositeBeam};
    let cases: [(&str, fn(&mut CompositeBeam)); 6] = [
        ("dimension.spanM", |b| b.span_m = 0.0),
        ("dimension.spacingM", |b| b.spacing_m = 0.0),
        ("dimension.ltbLengthM", |b| b.ltb_length_m = 0.0),
        ("dimension.barSpacingM", |b| b.bar_spacing_m = 0.0),
        ("dimension.slabThicknessM", |b| b.slab_thickness_m = b.sheeting.height_m + 0.03),
        ("position.P", |b| b.actions.push(CharacteristicAction { x_m: b.span_m + 1.0, ..CharacteristicAction::point_force("P", ActionStage::Composite, ActionKind::Imposed, "B", 5e3) })),
    ];
    for (key, edit) in cases {
        let mut doc = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
        edit(&mut doc.beams[0]);
        let found = refused(&doc);
        assert!(found.contains(&format!("en1994.input.{key}.beam-B1")), "{key}: {found:?}");
    }
}

/// 🔁️ A bridge girder with 0 stress cycles would pass every fatigue check.
#[test]
fn a_bridge_without_stress_cycles_fails() {
    let mut doc = En1994Snapshot::bridge_girder();
    doc.beams[0].n_cycles = 0.0;
    assert_eq!(refused(&doc), ["en1994.input.cycles.beam-B1"]);
}

fn open_fields(doc: &En1994Snapshot, id: &str) -> Vec<String> {
    let check = row(doc, id);
    assert_eq!(check.status, semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis, "{id}");
    assert!(check.remedies.iter().all(|r| r.action.en.contains("may be meant or forgotten") && r.action.de.contains("gemeint oder vergessen")), "{id}");
    check.remedies.into_iter().map(|r| r.target.path).collect()
}

/// 🕳️ An entry of 0 that takes a demand away or leaves a dimension out keeps its row open, and the row names every such field.
#[test]
fn a_forgotten_entry_leaves_its_row_open_and_names_the_field() {
    use semio_s_artifact_norm_en1994_model::{ActionKind, ColumnKind, ConstructionMethod};
    let edits: [(&str, &[&str], fn(&mut En1994Snapshot)); 12] = [
        ("en1994.action.single-source.beam-B1.Q-office", &["beams[id=beam-B1].actions[id=Q-office].qAreaPa", "beams[id=beam-B1].actions[id=Q-office].fKN"], |d| d.beams[0].actions.iter_mut().filter(|a| a.id == "Q-office").for_each(|a| a.q_area_pa = 0.0)),
        ("en1994.input.variable.beam-B1", &["beams[id=beam-B1].actions"], |d| d.beams[0].actions.iter_mut().filter(|a| a.id == "Q-office").for_each(|a| a.q_area_pa = 0.0)),
        ("en1994.input.variable.col-C1", &["columns[id=col-C1].actions"], |d| d.columns[0].actions.retain(|a| a.kind == ActionKind::Permanent)),
        ("en1994.input.variable-construction.beam-B1", &["beams[id=beam-B1].actions"], |d| {
            d.beams[0].construction = ConstructionMethod::Unpropped;
            d.beams[0].actions.retain(|a| a.kind != ActionKind::Construction);
        }),
        ("en1994.input.sheeting.beam-B1", &["beams[id=beam-B1].sheeting.heightM"], |d| d.beams[0].sheeting.height_m = 0.0),
        ("en1994.input.sheeting.slab-S1", &["slabs[id=slab-S1].sheeting.ribWidthM", "slabs[id=slab-S1].sheeting.thicknessM"], |d| (d.slabs[0].sheeting.rib_width_m, d.slabs[0].sheeting.thickness_m) = (0.0, 0.0)),
        ("en1994.input.encased-section.col-C1", &["columns[id=col-C1].sectionTfM"], |d| {
            encase(d);
            d.columns[0].section_tf_m = 0.0;
        }),
        ("en1994.input.rebar-cover.col-C1", &["columns[id=col-C1].rebarCoverM"], |d| {
            encase(d);
            d.columns[0].rebar_cover_m = 0.0;
        }),
        ("en1994.input.action.Q-col.col-C1", &["columns[id=col-C1].actions[id=Q-col].nKN", "columns[id=col-C1].actions[id=Q-col].mKNm"], |d| d.columns[0].actions.iter_mut().filter(|a| a.id == "Q-col").for_each(|a| (a.n_k_n, a.m_k_nm) = (0.0, 0.0))),
        ("en1994.2.6.8.2.delta-sigma.beam-B1", &["beams[id=beam-B1].actions[id=FLM3].deltaSigmaKPa"], |d| bridge_without_ranges(d)),
        ("en1994.2.6.8.3.stud.beam-B1", &["beams[id=beam-B1].actions[id=FLM3].deltaTauKPa"], |d| bridge_without_ranges(d)),
        ("en1994.2.6.6.5.end-plate.beam-B1", &["beams[id=beam-B1].endPlateHeightM", "beams[id=beam-B1].endZoneLengthM"], |d| {
            bridge_without_ranges(d);
            d.beams[0].end_plate_width_m = 0.3;
        }),
    ];
    for (id, fields, edit) in edits {
        let mut doc = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
        edit(&mut doc);
        assert_eq!(open_fields(&doc, id), fields, "{id}");
    }
    fn encase(d: &mut En1994Snapshot) {
        let col = &mut d.columns[0];
        col.kind = ColumnKind::Encased;
        (col.outer_size_m, col.section_height_m, col.section_width_m, col.section_tw_m, col.section_tf_m, col.rebar_cover_m) = (0.45, 0.3, 0.3, 0.011, 0.019, 0.05);
    }
    fn bridge_without_ranges(d: &mut En1994Snapshot) {
        *d = En1994Snapshot::bridge_girder();
        d.beams[0].span_m = 4.0;
        d.beams[0].n_cycles = 100.0;
        d.beams[0].actions.iter_mut().filter(|a| a.kind == ActionKind::Fatigue).for_each(|a| (a.delta_sigma_k_pa, a.delta_tau_k_pa) = (0.0, 0.0));
        d.studs = semio_s_artifact_norm_en1994_model::Stud::typical_row("beam-B1", 2.0, 0.1, 40);
        d.studs.iter_mut().for_each(|s| (s.diameter_m, s.height_m) = (0.025, 0.125));
    }
}

/// 🚚️ Without entered ranges both fatigue rows come from the crossing of fatigue load model 3: they cite the vehicle, say what is assumed, and more lorries, more lanes and a support beside the span count.
#[test]
fn ranges_that_are_not_entered_come_from_the_fatigue_vehicle() {
    use semio_s_artifact_norm_en1994_model::{ActionKind, SupportCondition};
    let rows = |edit: &dyn Fn(&mut En1994Snapshot)| {
        let mut doc = En1994Snapshot::bridge_girder();
        doc.beams[0].actions.iter_mut().filter(|a| a.kind == ActionKind::Fatigue).for_each(|a| (a.delta_sigma_k_pa, a.delta_tau_k_pa) = (0.0, 0.0));
        edit(&mut doc);
        let checks = evaluate(&doc).checks;
        ["en1994.2.6.8.2.delta-sigma.beam-B1", "en1994.2.6.8.3.stud.beam-B1"].map(|id| checks.iter().find(|c| c.id == id).expect(id).clone())
    };
    let base = rows(&|_| {});
    for check in &base {
        assert!(check.explanation.en.contains("fatigue load model 3") && check.explanation.de.contains("Ermüdungslastmodell"), "{}", check.explanation.en);
        assert!(check.ndps().iter().any(|id| id == "ndp.en1991.2.fatigue-flm3-axle"), "{}", check.id);
        assert!(check.utilization.is_finite() && check.utilization > 0.0, "{} {}", check.id, check.utilization);
    }
    for more in [rows(&|d| d.beams[0].n_cycles = 4.0e6), rows(&|d| d.beams[0].bridge_lanes = 2)] {
        assert!(more.iter().zip(&base).all(|(more, base)| more.utilization > base.utilization));
    }
    let continuous = rows(&|d| d.beams[0].support = SupportCondition::EndSpan);
    assert!(continuous.iter().zip(&base).all(|(continuous, base)| continuous.utilization != base.utilization));
    let short = rows(&|d| d.beams[0].span_m = 6.0);
    assert!(short[0].explanation.en.contains("10 to 80 m only") && short[0].explanation.de.contains("10 bis 80 m"), "{}", short[0].explanation.en);
}

/// 🫙️ A 0 in one component of a column action beside the other one is named in the explanation and changes no status.
#[test]
fn a_zero_beside_the_other_component_is_named_and_changes_no_status() {
    let base = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let (axial, bending) = ("en1994.6.7.3.npl.col-C1", "en1994.6.7.3.mn.col-C1");
    let names = |doc: &En1994Snapshot, id: &str, leaf: &str| {
        let text = row(doc, id).explanation;
        assert_eq!(text.en.contains("0 is taken as none"), text.de.contains("0 gilt als keine"), "{id}");
        text.en.contains(&format!("Action Q-col has {} = 0", semio_s_artifact_norm_en1994_checks::names::field(&format!("columns[].actions[].{leaf}")).0))
    };
    let mut centric = base.clone();
    centric.columns[0].actions[1].m_k_nm = 0.0;
    assert_eq!((names(&centric, axial, "mKNm"), names(&centric, bending, "mKNm")), (false, true));
    let mut bent = base.clone();
    bent.columns[0].actions[1].n_k_n = 0.0;
    assert_eq!((names(&bent, axial, "nKN"), names(&bent, bending, "nKN")), (true, true));
    assert_eq!((names(&base, axial, "nKN"), names(&base, bending, "mKNm")), (false, false));
    assert_eq!((row(&centric, bending).status, row(&bent, axial).status), (row(&base, bending).status, row(&base, axial).status));
}

/// 🧾️ Entered values that prove a failure keep it whatever else is forgotten, and a complete or undeclared group has no open row.
#[test]
fn a_forgotten_entry_hides_no_proven_failure_and_complete_groups_stay_silent() {
    use semio_s_plugin_norm_compliance::CheckStatus;
    let mut doc = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    doc.columns[0].actions.iter_mut().for_each(|a| (a.n_k_n, a.m_k_nm) = if a.id == "G-col" { (9.0e6, 0.0) } else { (0.0, 0.0) });
    assert_eq!(input_status(&doc, "en1994.input.action.Q-col.col-C1"), Some(CheckStatus::UnverifiedBasis));
    assert_eq!(input_status(&doc, "en1994.6.7.3.npl.col-C1"), Some(CheckStatus::Fail));
    let mut doc = En1994Snapshot::bridge_girder();
    doc.beams[0].actions.iter_mut().filter(|a| a.id == "FLM3").for_each(|a| (a.delta_sigma_k_pa, a.delta_tau_k_pa) = (5.0e8, 0.0));
    assert_eq!(input_status(&doc, "en1994.2.6.8.2.delta-sigma.beam-B1"), Some(CheckStatus::Fail));
    assert_eq!(input_status(&doc, "en1994.2.6.6.5.end-plate.beam-B1"), Some(CheckStatus::NotApplicable));
    let mut solid = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let sheeting = &mut solid.beams[0].sheeting;
    (sheeting.height_m, sheeting.rib_width_m, sheeting.thickness_m) = (0.0, 0.0, 0.0);
    assert_eq!(input_status(&solid, "en1994.input.sheeting.beam-B1"), None);
    for doc in [En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::En), En1994Snapshot::unpropped_building(), En1994Snapshot::full_showcase()] {
        let open: Vec<String> = evaluate(&doc).checks.into_iter().filter(|c| c.id.starts_with("en1994.input.") && c.status == CheckStatus::UnverifiedBasis).map(|c| c.id).collect();
        assert_eq!(open, Vec::<String>::new());
    }
}

/// 🚧️ A material or a column outside the scope of the standard is unverified, so the overall verdict cannot hide it behind a pass; both languages name the value.
#[test]
fn out_of_scope_members_are_unverified() {
    use semio_s_plugin_norm_compliance::CheckStatus;
    let mut doc = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    doc.beams[0].concrete_f_ck_pa = 90e6;
    doc.columns[0].length_m = 40.0;
    let report = evaluate(&doc);
    for (id, en, de) in [("en1994.3.materials.beam-B1", "f_ck = 90 MPa outside", "f_ck = 90 MPa außerhalb"), ("en1994.6.7.1.scope.col-C1", "above 2.0", "über 2,0")] {
        let check = report.checks.iter().find(|c| c.id == id).expect(id);
        assert_eq!(check.status, CheckStatus::UnverifiedBasis, "{id}");
        assert!(check.explanation.en.contains(en) && check.explanation.de.contains(de), "{id} {} {}", check.explanation.en, check.explanation.de);
    }
}

/// 📍️ A force without a bearing length is compared with an assumed length only, so the row stays unverified and names the field.
#[test]
fn a_force_without_a_bearing_length_is_unverified() {
    use semio_s_artifact_norm_en1994_model::{ActionKind, ActionStage, CharacteristicAction};
    use semio_s_plugin_norm_compliance::CheckStatus;
    let mut doc = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    doc.beams[0].actions.push(CharacteristicAction::point_force("P", ActionStage::Composite, ActionKind::Imposed, "B", 5e3));
    doc.beams[0].patch_bearing_length_m = 0.0;
    let check = evaluate(&doc).checks.into_iter().find(|c| c.id == "en1994.6.4.patch.beam-B1").expect("patch loading");
    assert_eq!((check.status, check.subject.path.as_str()), (CheckStatus::UnverifiedBasis, "beams[id=beam-B1].patchBearingLengthM"));
    assert!(check.explanation.en.contains("own assumption") && check.explanation.de.contains("eigene Annahme"));
}

/// 🔥️ Without a demand at ambient temperature the assumed load ratio 0.65 proves nothing; without a fire requirement every member group says so.
#[test]
fn fire_checks_without_a_basis_are_unverified_or_state_the_missing_requirement() {
    use semio_s_plugin_norm_compliance::CheckStatus;
    let mut doc = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    doc.insulation_thickness_m = 0.1;
    doc.beams[0].actions.clear();
    let check = evaluate(&doc).checks.into_iter().find(|c| c.id == "en1994.1-2.4.3.theta.beam-B1").expect("critical temperature");
    assert_eq!(check.status, CheckStatus::UnverifiedBasis);
    assert!(check.ndps().iter().any(|id| id == "ndp.en1994.1-2.assumed-fire-load-ratio"), "{:?}", check.ndps());
    assert!(check.explanation.en.contains("0.65 is an own assumption") && check.explanation.de.contains("0,65 ist eine eigene Annahme"));
    assert_eq!(input_status(&doc, "en1994.1-2.4.2.table-column.col-C1"), Some(CheckStatus::UnverifiedBasis));
    doc.fire_rating = semio_s_artifact_norm_en1994_model::FireRating::Unrated;
    for group in ["beams", "slabs", "columns"] {
        assert_eq!(input_status(&doc, &format!("en1994.1-2.requirement.{group}")), Some(CheckStatus::NotApplicable), "{group}");
    }
}

/// 🌡️ Steel at 550 °C reads 550 °C in both languages and is stored as 823.15 K; the critical temperature is stored in the same scale.
#[test]
fn a_steel_temperature_of_550_degrees_reads_550_and_is_stored_as_kelvin() {
    use semio_s_artifact_norm_en1994_checks::part_1_2::{section_factor_m_inv, steel_temperature_c};
    use semio_s_plugin_norm_compliance::{QuantityKind, UnitId};
    let mut doc = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let factor = section_factor_m_inv(&semio_s_artifact_norm_en1994_model::SteelSection::resolve(&doc.beams[0].steel));
    let (mut thin, mut thick) = (1e-3, 0.2);
    for _ in 0..60 {
        let board = 0.5 * (thin + thick);
        if steel_temperature_c(doc.fire_rating, factor, board) > 550.0 { thin = board } else { thick = board }
    }
    doc.insulation_thickness_m = thick;
    let check = row(&doc, "en1994.1-2.4.3.theta.beam-B1");
    assert_eq!((check.computed.kind, check.limit.kind), (QuantityKind::Temperature, QuantityKind::Temperature));
    assert!((check.computed.value - 823.15).abs() < 0.01, "{} K", check.computed.value);
    let limit = UnitId::Celsius.from_si(check.limit.value);
    assert!((check.utilization - 550.0 / limit).abs() < 1e-4, "{} of {limit} °C", check.utilization);
    let critical = format!("θ_cr = {limit:.0} °C");
    for text in [&check.explanation.en, &check.explanation.de] {
        assert!(text.contains("θ_a = 550 °C") && text.contains(&critical), "{text}");
    }
}

fn row(doc: &En1994Snapshot, id: &str) -> semio_s_plugin_norm_compliance::CheckResult {
    evaluate(doc).checks.into_iter().find(|c| c.id == id).unwrap_or_else(|| panic!("{id} is missing"))
}

/// 🛣️ A lane number below the lanes on the girder spacing cannot lower the traffic load; a larger one raises it.
#[test]
fn an_entered_lane_number_never_lowers_the_traffic_load() {
    let with = |lanes: u32| {
        let mut doc = En1994Snapshot::bridge_girder();
        doc.beams[0].spacing_m = 6.0;
        doc.beams[0].bridge_lanes = lanes;
        row(&doc, "en1994.2.lm1.beam-B1").utilization
    };
    assert_eq!(with(1), with(0));
    assert_eq!(with(2), with(0));
    assert!(with(3) > with(0));
}

/// 🛣️ More lanes than the model counts leave the traffic row open with the number and the field, whether they are entered or fit on the girder spacing; three lanes give no such reason.
#[test]
fn more_lanes_than_the_model_counts_are_named_and_never_dropped_silently() {
    use semio_s_plugin_norm_compliance::CheckStatus;
    let with = |lanes: u32, spacing: f64| {
        let mut doc = En1994Snapshot::bridge_girder();
        (doc.beams[0].bridge_lanes, doc.beams[0].spacing_m, doc.beams[0].span_m) = (lanes, spacing, 5.0);
        doc.beams[0].steel = semio_s_artifact_norm_en1994_model::SteelSection::from_catalogue("HEB700").expect("catalogue section");
        let check = row(&doc, "en1994.2.lm1.beam-B1");
        (check.status, check.explanation.en.clone(), check.explanation.de.clone())
    };
    for (lanes, spacing, asked) in [(4, 3.0, 4), (u32::MAX, 3.0, 4_294_967_295_u64), (0, 15.0, 5)] {
        let (status, en, de) = with(lanes, spacing);
        assert!(status == CheckStatus::UnverifiedBasis && en.contains(&format!("{asked} lanes are entered")) && de.contains(&format!("{asked} Fahrstreifen sind eingegeben")), "{status:?} {en}");
    }
    let (_, en, _) = with(3, 3.0);
    assert!(!en.contains("lanes are entered"), "{en}");
}

/// 🔗️ An entered introduction force below the force from the actions cannot lower the demand; a larger one raises it.
#[test]
fn an_entered_introduction_force_never_lowers_the_demand() {
    let with = |force: f64| {
        let mut doc = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
        doc.columns[0].introduced_force_n = force;
        row(&doc, "en1994.6.7.4.introduction.col-C1").utilization
    };
    assert_eq!(with(1.0), with(0.0));
    assert!(with(1e8) > with(0.0));
}

/// 📏️ A section value that is more favourable than the outer dimensions allow changes no resistance beyond the value of the dimensions, and both rows name the entry; a less favourable entry counts as entered.
#[test]
fn the_outer_dimensions_overrule_a_more_favourable_section_value() {
    use semio_s_plugin_norm_compliance::CheckStatus;
    let with = |change: fn(&mut semio_s_artifact_norm_en1994_model::CompositeColumn)| {
        let mut doc = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
        doc.columns[0].length_m = 7.0;
        change(&mut doc.columns[0]);
        doc
    };
    let second_moment = |entered: f64| {
        let mut doc = with(|_| {});
        doc.columns[0].i_m4 = entered;
        doc
    };
    let of_dimensions = (0.3_f64.powi(4) - 0.28_f64.powi(4)) / 12.0;
    let demand = |doc: &En1994Snapshot| row(doc, "en1994.6.7.3.npl.col-C1").utilization;
    assert!((demand(&second_moment(2.1e-4)) - demand(&second_moment(of_dimensions))).abs() < 1e-12);
    assert!(demand(&second_moment(1.0e-4)) > demand(&second_moment(of_dimensions)));
    let id = "en1994.input.section.iM4.col-C1";
    assert_eq!(input_status(&second_moment(2.1e-4), id), Some(CheckStatus::Warning));
    assert_eq!(input_status(&second_moment(of_dimensions * 1.009), id), None);
    assert_eq!(input_status(&second_moment(1.0e-4), id), None);
    let explanation = row(&second_moment(2.1e-4), "en1994.6.7.3.npl.col-C1").explanation;
    assert!(explanation.en.contains("Second moment I = 2.100e-4 is entered") && explanation.en.contains("1.628e-4") && explanation.en.contains("assumes a square tube") && explanation.de.contains("setzt ein quadratisches Rohr voraus") && explanation.de.contains("Trägheitsmoment I = 2,100e-4 ist eingegeben"), "{}", explanation.en);
    assert_eq!(input_status(&with(|c| c.steel_a_m2 = 0.0151), "en1994.input.section.steelAM2.col-C1"), Some(CheckStatus::Warning));
    assert_eq!(input_status(&with(|c| c.concrete_a_m2 = 0.09), "en1994.input.section.concreteAM2.col-C1"), Some(CheckStatus::Warning));
}

/// 📏️ A section outside the catalogue cannot be better than its plates: thinner plates with the old section values lower the resistances, warn about every overruled value and lose the class of the old section.
#[test]
fn a_custom_steel_section_is_never_better_than_its_plates() {
    use semio_s_plugin_norm_compliance::CheckStatus;
    use semio_s_artifact_norm_en1994_model::SteelSection;
    let with = |change: fn(&mut SteelSection)| {
        let mut doc = En1994Snapshot::custom_plate_building();
        change(&mut doc.beams[0].steel);
        doc
    };
    let id = |field: &str| format!("en1994.input.section.{field}.beam-B1");
    let entered = with(|_| {});
    assert!(["wPlYM3", "iYM4", "aVM2"].iter().all(|field| input_status(&entered, &id(field)).is_none()));
    assert!(input_status(&entered, &id("aM2")) == Some(CheckStatus::Warning) && (row(&entered, &id("aM2")).utilization - 0.0124 / (2.0 * 0.220 * 0.018 + 0.414 * 0.010)).abs() < 1e-12, "a radius of 0 has no fillets");
    let thin = with(|steel| steel.tf_m = 0.006);
    assert!(["aM2", "wPlYM3", "iYM4"].iter().all(|field| input_status(&thin, &id(field)) == Some(CheckStatus::Warning)));
    assert!((row(&thin, &id("aM2")).utilization - 0.0124 / (2.0 * 0.220 * 0.006 + 0.438 * 0.010)).abs() < 1e-12);
    assert_eq!(row(&thin, "en1994.5.5.class.beam-B1").status, CheckStatus::UnverifiedBasis);
    let strong = with(|steel| steel.w_pl_y_m3 *= 2.0);
    let honest = with(|steel| steel.w_pl_y_m3 = steel.plate_values()[1].2);
    let demand = |doc: &En1994Snapshot| row(doc, "en1994.6.2.1.construction.beam-B1").utilization;
    assert!((demand(&strong) - demand(&honest)).abs() < 1e-12, "the checks use the modulus of the plates");
    assert!(input_status(&strong, &id("wPlYM3")) == Some(CheckStatus::Warning) && input_status(&honest, &id("wPlYM3")).is_none());
    let example = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let mut catalogue = example.clone();
    catalogue.beams[0].steel.w_pl_y_m3 *= 2.0;
    assert_eq!(input_status(&catalogue, &id("wPlYM3")), Some(CheckStatus::Warning));
    assert_eq!(demand(&catalogue), demand(&example), "a larger entry beside a catalogue name changes nothing");
}

/// 📏️ Beside a catalogue name the smaller entry governs. By hand: HEB300 with flanges of 10 mm has 2·300·10 + 280·11 + 0.8584·27² = 9706 mm² instead of 14900 mm², W_pl = 1169 cm³ instead of 1867 cm³, so the steel section alone is used 1867/1169 = 1.597 times as much.
#[test]
fn a_thinner_plate_beside_a_catalogue_name_governs() {
    use semio_s_plugin_norm_compliance::CheckStatus;
    let example = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let mut thin = example.clone();
    thin.beams[0].steel.tf_m = 0.010;
    let steel = semio_s_artifact_norm_en1994_model::SteelSection::resolve(&thin.beams[0].steel);
    assert!((steel.a_m2 - 9.7058e-3).abs() < 1e-6 && (steel.w_pl_y_m3 - 1.1693e-3).abs() < 1e-6, "{steel:?}");
    let demand = |doc: &En1994Snapshot| row(doc, "en1994.6.2.1.construction.beam-B1").utilization;
    assert!((demand(&thin) / demand(&example) - 1.597).abs() < 2e-3, "{}", demand(&thin) / demand(&example));
    let notice = row(&thin, "en1994.input.section.tfM.beam-B1");
    assert!(notice.status == CheckStatus::Warning && (notice.utilization - 1.9).abs() < 1e-12 && notice.explanation.de.contains("kleineren Wert"));
    assert_eq!(semio_s_artifact_norm_en1994_model::SteelSection::resolve(&example.beams[0].steel), example.beams[0].steel);
}

/// 📉️ Above 40 mm the yield strength of S355 is 335 N/mm² (EN 1993-1-1, Table 3.1): the resistances fall by 335/355, a warning names both numbers, 335 entered raises none, 40 mm keep the entry, and above 80 mm no row of the section holds.
#[test]
fn the_yield_strength_follows_the_plate_thickness() {
    use semio_s_artifact_norm_en1994_model::SteelSection;
    use semio_s_plugin_norm_compliance::CheckStatus;
    let with = |tf_m: f64, f_y_pa: f64| {
        let mut doc = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
        let mut steel = SteelSection { designation: "PLATE-400".into(), height_m: 0.4, width_m: 0.3, tw_m: 0.012, tf_m, r_m: 0.0, ..SteelSection::custom_plate() };
        let [area, modulus, second, shear] = steel.plate_values().map(|(_, _, value)| value);
        (steel.a_m2, steel.w_pl_y_m3, steel.i_y_m4, steel.a_v_m2) = (area, modulus, second, shear);
        (doc.beams[0].steel, doc.steel_f_y_pa) = (steel, f_y_pa);
        doc
    };
    let demand = |doc: &En1994Snapshot| row(doc, "en1994.6.2.1.construction.beam-B1").utilization;
    let id = "en1994.input.strength.beam-B1";
    assert!((demand(&with(0.045, 355e6)) - demand(&with(0.045, 335e6))).abs() < 1e-12);
    assert!((row(&with(0.045, 355e6), id).utilization - 355.0 / 335.0).abs() < 1e-12 && row(&with(0.045, 355e6), id).status == CheckStatus::Warning);
    assert!(input_status(&with(0.045, 335e6), id).is_none() && input_status(&with(0.040, 355e6), id).is_none());
    assert_eq!(row(&with(0.045, 355e6), "en1994.6.2.2.vpl.beam-B1").utilization, row(&with(0.045, 335e6), "en1994.6.2.2.vpl.beam-B1").utilization, "the thin web keeps the strength of its grade");
    let beyond = with(0.090, 355e6);
    assert_eq!(input_status(&beyond, id), Some(CheckStatus::UnverifiedBasis));
    for family in ["6.2.1.3.mrd", "6.2.1.construction", "7.2.2.stress"] {
        let check = row(&beyond, &format!("en1994.{family}.beam-B1"));
        assert!(check.status == CheckStatus::UnverifiedBasis && check.explanation.en.contains("90 mm thick") && check.explanation.de.contains("90 mm dick"), "{family}: {}", check.explanation.en);
    }
    let mut column = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    (column.columns[0].outer_size_m, column.columns[0].wall_thickness_m) = (0.4, 0.045);
    let mut lower = column.clone();
    lower.columns[0].steel_f_y_pa = 335e6;
    let axial = |doc: &En1994Snapshot| row(doc, "en1994.6.7.3.npl.col-C1").utilization;
    assert_eq!(axial(&column), axial(&lower));
    assert_eq!(input_status(&column, "en1994.input.strength.col-C1"), Some(CheckStatus::Warning));
}

/// 🚫️ Flanges that leave no web are an input error, not a resistance, and stop nothing.
#[test]
fn flanges_without_a_web_are_an_input_error() {
    let mut doc = En1994Snapshot::custom_plate_building();
    doc.beams[0].steel.tf_m = 0.3;
    assert_eq!(input_status(&doc, "en1994.input.plates.beam-B1"), Some(semio_s_plugin_norm_compliance::CheckStatus::Fail));
    assert_eq!(input_status(&En1994Snapshot::custom_plate_building(), "en1994.input.plates.beam-B1"), None);
}

/// 🧾️ The columns of the example documents carry section values their outer dimensions allow.
#[test]
fn the_example_columns_agree_with_their_outer_dimensions() {
    for doc in [En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De), En1994Snapshot::unpropped_building(), En1994Snapshot::full_showcase()] {
        for column in &doc.columns {
            let overruled: Vec<_> = semio_s_artifact_norm_en1994_checks::part_column::section_values(column).into_iter().filter(|v| v.is_overruled()).collect();
            assert!(overruled.is_empty(), "{}: {overruled:?}", column.id);
        }
    }
}

/// 🔬️ A crack width limit below the strictest tabulated one is compared with the computed crack width instead of being read as 0.2 mm.
#[test]
fn a_crack_width_limit_below_the_table_is_not_relaxed() {
    let with = |limit: f64| {
        let mut doc = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
        doc.beams[0].support = semio_s_artifact_norm_en1994_model::SupportCondition::Continuous2Span;
        doc.beams[0].wk_limit_m = limit;
        row(&doc, "en1994.7.4.crack.beam-B1")
    };
    let strict = with(1e-6);
    assert!(strict.utilization > with(0.0002).utilization);
    assert_eq!(strict.status, semio_s_plugin_norm_compliance::CheckStatus::Fail);
}

/// 🧯️ The insulation thicknesses have no known source, so enough insulation is no verified pass.
#[test]
fn tabulated_insulation_without_a_source_is_unverified() {
    let mut doc = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    doc.insulation_thickness_m = 0.1;
    let check = row(&doc, "en1994.1-2.4.2.insulation.beam-B1");
    assert_eq!(check.status, semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis);
    assert!(check.ndps().iter().any(|id| id == "ndp.en1994.1-2.tables"), "{:?}", check.ndps());
}

/// 🗂️ The table pointer of a column names the table and clause of its own kind.
#[test]
fn the_fire_table_of_a_column_follows_its_kind() {
    use semio_s_artifact_norm_en1994_model::ColumnKind;
    for (kind, clause, table) in [(ColumnKind::ConcreteFilled, "4.2.3.4", "Table 4.7"), (ColumnKind::Encased, "4.2.3.2", "Table 4.4"), (ColumnKind::PartiallyEncased, "4.2.3.3", "Table 4.6")] {
        let mut doc = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
        doc.columns[0].kind = kind;
        let check = row(&doc, "en1994.1-2.4.2.table-column.col-C1");
        assert!(check.explanation.en.contains(table), "{}", check.explanation.en);
        assert!(format!("{:?}", check.clause).contains(clause), "{:?}", check.clause);
    }
}

/// ℹ️ A value the program derives itself has no limit in the standard: the effective width, the equivalent span, the section class and the stud count inform without a verdict.
#[test]
fn derived_values_inform_without_a_limit() {
    use semio_s_plugin_norm_compliance::CheckStatus;
    let mut doc = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let studs = doc.studs.len() as f64;
    doc.studs.extend(semio_s_artifact_norm_en1994_model::Stud::typical_row("beam-B1", 9.0, 0.15, 1).into_iter().map(|stud| semio_s_artifact_norm_en1994_model::Stud { id: "beyond".into(), ..stud }));
    for (id, value) in [("en1994.5.4.1.2.beff.beam-B1", 2.0), ("en1994.5.4.1.2.le.beam-B1", 8.0), ("en1994.5.5.class.beam-B1", 1.0), ("en1994.6.6.1.1.layout.beam-B1", studs)] {
        let check = row(&doc, id);
        assert_eq!((check.status, check.utilization, check.remedies.len()), (CheckStatus::Info, 0.0, 0), "{id}");
        assert!((check.computed.value - value).abs() < 1e-9, "{id}: {}", check.computed.value);
    }
    assert!(row(&doc, "en1994.6.6.1.1.layout.beam-B1").explanation.en.contains("1 outside (first: beyond)"));
}

/// 🔩️ A diameter whose smallest spacing 5d exceeds the largest one leaves no gap to move a stud to: the spacing fails and offers no move.
#[test]
fn a_stud_too_thick_for_any_spacing_fails_without_a_move() {
    let mut doc = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    doc.studs.iter_mut().for_each(|stud| stud.diameter_m = 1.019);
    let check = row(&doc, "en1994.6.6.5.5.spacing.beam-B1");
    assert_eq!((check.status, check.remedies.len()), (semio_s_plugin_norm_compliance::CheckStatus::Fail, 0), "{}", check.explanation.en);
}

/// 🚧️ Beyond the model of a resistance the rows that rest on it stay open with the reason in both languages, and the same rows of the example carry no such reason.
#[test]
fn rows_beyond_the_model_stay_open_with_the_reason() {
    use semio_s_artifact_norm_en1994_model::{SteelSection, Stud, SupportCondition};
    use semio_s_plugin_norm_compliance::CheckStatus;
    fn plate(d: &mut En1994Snapshot, tw_m: f64, tf_m: f64) {
        d.beams[0].steel = SteelSection { tw_m, tf_m, ..SteelSection::custom_plate() };
    }
    let edits: [(&str, &str, &[&str], fn(&mut En1994Snapshot)); 8] = [
        ("Not covered: f_ck = 90 MPa", "Nicht gedeckt: f_ck = 90 MPa", &["6.2.1.3.mrd", "6.2.2.vpl", "7.3.1.deflection"], |d| d.beams[0].concrete_f_ck_pa = 90e6),
        ("Not covered: f_u,stud = 550 MPa", "Nicht gedeckt: f_u,Bolzen = 550 MPa", &["6.2.1.3.mrd", "6.6.1.2.etamin"], |d| d.studs[0].f_u_pa = 550e6),
        ("is of class 4", "hat Klasse 4", &["6.2.1.3.mrd", "7.2.2.stress", "7.3.1.deflection"], |d| plate(d, 0.010, 0.006)),
        ("is of class 3", "hat Klasse 3", &["6.2.1.4.mkappa", "6.6.1.2.etamin"], |d| plate(d, 0.010, 0.010)),
        ("can buckle in shear", "unter Schub beulen kann", &["6.2.2.vpl", "6.2.2.4.vm-sagging"], |d| plate(d, 0.008, 0.018)),
        ("the slip in the joint is not in this model", "der Schlupf in der Verbundfuge ist in diesem Modell nicht enthalten", &["7.2.2.stress", "7.3.1.deflection", "7.3.1.deflection-variable"], |d| d.studs = Stud::typical_row("beam-B1", 4.0, 0.15, 30)),
        ("is not that of the 15 % rule", "ist nicht die der 15-%-Regel", &["5.4.2.analysis", "7.3.1.deflection-variable"], |d| (d.beams[0].support, d.beams[0].cracked_length_fraction) = (SupportCondition::Continuous2Span, 0.1)),
        ("The cracked length is 0", "Die gerissene Länge ist 0", &["7.3.1.deflection-variable"], |d| (d.beams[0].support, d.beams[0].cracked_length_fraction) = (SupportCondition::Continuous2Span, 0.0)),
    ];
    let example = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    for (en, de, families, edit) in edits {
        let mut doc = example.clone();
        edit(&mut doc);
        for family in families {
            let id = format!("en1994.{family}.beam-B1");
            let check = row(&doc, &id);
            assert_eq!(check.status, CheckStatus::UnverifiedBasis, "{id} with {en}");
            assert!(check.explanation.en.contains(en) && check.explanation.de.contains(de), "{id}: {} | {}", check.explanation.en, check.explanation.de);
            assert!(!evaluate(&example).checks.iter().any(|c| c.id == id && c.explanation.en.contains(en)), "{id}: the example already says {en}");
        }
    }
}

/// 🔗️ The rows that assume full shear connection say so as long as the studs do not provide it.
#[test]
fn full_connection_rows_stay_open_under_partial_connection() {
    let reason = "assumes full shear connection";
    let mut doc = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    for id in ["en1994.6.2.1.4.mkappa.beam-B1", "en1994.6.2.2.4.vm-sagging.beam-B1"] {
        let check = row(&doc, id);
        assert_eq!(check.status, semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis, "{id}");
        assert!(check.explanation.en.contains(reason), "{id}: {}", check.explanation.en);
    }
    doc.studs = semio_s_artifact_norm_en1994_model::Stud::typical_row("beam-B1", 4.0, 0.079, 100);
    for id in ["en1994.6.2.1.4.mkappa.beam-B1", "en1994.6.2.2.4.vm-sagging.beam-B1"] {
        assert!(!row(&doc, id).explanation.en.contains(reason), "{id}");
    }
}

/// 🛑️ A limit of the model never hides a failure, and a column beyond the simplified method keeps both resistance rows open.
#[test]
fn a_limit_of_the_model_hides_no_failure() {
    use semio_s_plugin_norm_compliance::CheckStatus;
    let mut doc = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    doc.beams[0].concrete_f_ck_pa = 90e6;
    doc.beams[0].actions.iter_mut().filter(|a| a.id == "Q-office").for_each(|a| a.q_area_pa = 300e3);
    assert_eq!(row(&doc, "en1994.6.2.1.3.mrd.beam-B1").status, CheckStatus::Fail);
    let mut doc = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    doc.columns[0].steel_f_y_pa = 500e6;
    for id in ["en1994.6.7.3.npl.col-C1", "en1994.6.7.3.mn.col-C1"] {
        let check = row(&doc, id);
        assert_eq!(check.status, CheckStatus::UnverifiedBasis, "{id}");
        assert!(check.explanation.en.contains("f_y above 460 MPa") && check.explanation.de.contains("f_y über 460 MPa"), "{id}: {}", check.explanation.en);
    }
}

/// 🕳️ A value the checks put in place of a missing entry never proves anything: the row stays open and names the field in both languages, and a complete entry removes the reason.
#[test]
fn a_stand_in_for_a_missing_entry_leaves_the_row_open_and_names_the_field() {
    use semio_s_artifact_norm_en1994_model::{ActionKind, ActionStage, CharacteristicAction, ColumnKind, SlabAction, SteelSection, SupportCondition};
    use semio_s_plugin_norm_compliance::CheckStatus;
    fn force(x_m: f64) -> CharacteristicAction {
        CharacteristicAction { x_m, ..CharacteristicAction::point_force("P", ActionStage::Composite, ActionKind::Imposed, "B", 5e3) }
    }
    fn plate(d: &mut En1994Snapshot, r_m: f64) {
        let steel = SteelSection { tw_m: 0.010, tf_m: 0.010, r_m, ..SteelSection::custom_plate() };
        d.beams[0].steel = SteelSection { a_m2: 1.09 * steel.plate_values()[0].2, ..steel };
    }
    fn encase(d: &mut En1994Snapshot, axis_m: f64) {
        let col = &mut d.columns[0];
        col.kind = ColumnKind::Encased;
        (col.outer_size_m, col.section_height_m, col.section_width_m, col.section_tw_m, col.section_tf_m, col.rebar_cover_m) = (0.45, 0.3, 0.3, 0.011, 0.019, axis_m);
    }
    type Edit = fn(&mut En1994Snapshot);
    let cases: [(&str, &str, &[&str], Edit, Edit); 8] = [
        ("concentrated force P is not entered", "Einzellast P ist nicht eingegeben", &["6.2.2.vpl.beam-B1", "6.2.2.4.vm-sagging.beam-B1"], |d| d.beams[0].actions.push(force(0.0)), |d| d.beams[0].actions.push(force(1.0))),
        ("concentrated force P is not entered", "Einzellast P ist nicht eingegeben", &["6.2.1.2.hogging.beam-B1", "7.4.crack.beam-B1"], |d| {
            (d.beams[0].support, d.beams[0].as_hogging_m2_per_m) = (SupportCondition::EndSpan, 1.0e-3);
            d.beams[0].actions.push(force(0.0));
        }, |d| {
            (d.beams[0].support, d.beams[0].as_hogging_m2_per_m) = (SupportCondition::EndSpan, 1.0e-3);
            d.beams[0].actions.push(force(1.0));
        }),
        ("concentrated force P is not entered", "Einzellast P ist nicht eingegeben", &["9.7.3.mk.slab-S1", "9.7.5.vrd.slab-S1"], |d| d.slabs[0].actions.push(SlabAction::from(&force(0.0))), |d| d.slabs[0].actions.push(SlabAction::from(&force(1.0)))),
        ("The axis distance of the longitudinal bars is not entered", "Der Achsabstand der Längsbewehrung ist nicht eingegeben", &["6.7.1.scope.col-C1", "6.7.3.npl.col-C1", "6.7.3.mn.col-C1"], |d| d.columns[0].rebar_cover_m = 0.0, |d| d.columns[0].rebar_cover_m = 0.05),
        ("(height, flange width, web and flange thickness)", "(Höhe, Flanschbreite, Steg- und Flanschdicke)", &["6.7.1.scope.col-C1", "6.7.3.npl.col-C1", "6.7.3.mn.col-C1"], |d| d.columns[0].kind = ColumnKind::Encased, |_| {}),
        ("No construction load is entered; 0.75 kN/m² are an own assumption", "Keine Einwirkung im Bauzustand eingegeben; 0,75 kN/m² sind eine eigene Annahme", &["9.3.sheeting.slab-S1"], |d| {
            d.slabs[0].span_m = 2.0;
            d.slabs[0].actions.retain(|a| a.kind != ActionKind::Construction);
        }, |d| d.slabs[0].span_m = 2.0),
        ("The axis distance of the longitudinal bars is not entered", "Der Achsabstand der Längsbewehrung ist nicht eingegeben", &["1-2.4.3.5.column.col-C1"], |d| encase(d, 0.0), |d| encase(d, 0.05)),
        ("The root radius is not entered", "Der Ausrundungsradius ist nicht eingegeben", &["6.2.1.4.mkappa.beam-B1"], |d| plate(d, 0.0), |d| plate(d, 0.001)),
    ];
    let example = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    for (en, de, rows, missing, complete) in cases {
        let (mut without, mut with) = (example.clone(), example.clone());
        missing(&mut without);
        complete(&mut with);
        for family in rows {
            let id = format!("en1994.{family}");
            let (open, entered) = (row(&without, &id), row(&with, &id));
            assert_eq!(open.status, CheckStatus::UnverifiedBasis, "{id} {}", open.utilization);
            assert!(open.explanation.en.contains(en) && open.explanation.de.contains(de), "{id}: {} | {}", open.explanation.en, open.explanation.de);
            assert!(!entered.explanation.en.contains(en) && !entered.explanation.de.contains(de), "{id}: {}", entered.explanation.en);
        }
    }
}

/// 📍️ A failure with an unplaced force at mid-span counts only where it occurs at every other place too: the minimum reinforcement over a support does not depend on the force, the bond of a slab strip does.
#[test]
fn an_unplaced_force_fails_only_what_fails_wherever_it_stands() {
    use semio_s_artifact_norm_en1994_model::{ActionKind, ActionStage, CharacteristicAction, SlabAction, SupportCondition};
    use semio_s_plugin_norm_compliance::CheckStatus;
    let force = |x_m: f64, f_k_n: f64| CharacteristicAction { x_m, ..CharacteristicAction::point_force("P", ActionStage::Composite, ActionKind::Imposed, "B", f_k_n) };
    let mut beam = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    (beam.beams[0].support, beam.beams[0].as_hogging_m2_per_m) = (SupportCondition::EndSpan, 0.2e-3);
    beam.beams[0].actions.push(force(0.0, 5e3));
    assert_eq!(row(&beam, "en1994.7.4.crack.beam-B1").status, CheckStatus::Fail);
    let slab = |x_m: f64, f_k_n: f64| {
        let mut document = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
        document.slabs[0].actions.push(SlabAction::from(&force(x_m, f_k_n)));
        row(&document, "en1994.9.7.3.mk.slab-S1")
    };
    let span_m = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De).slabs[0].span_m;
    let f_k_n = (1..200).map(|step| f64::from(step) * 1e3).find(|f_k_n| slab(0.5 * span_m, *f_k_n).status == CheckStatus::Fail).expect("a force the strip does not carry at mid-span");
    assert_ne!(slab(0.25 * span_m, f_k_n).status, CheckStatus::Fail);
    let open = slab(0.0, f_k_n);
    assert!(open.status == CheckStatus::UnverifiedBasis && open.utilization > 1.0, "{:?} {}", open.status, open.utilization);
    assert!(open.explanation.en.contains("not entered") && open.explanation.de.contains("nicht eingegeben"), "{:?}", open.explanation);
    assert_eq!(slab(0.0, 1e6).status, CheckStatus::Fail);
}

/// 📏️ The entered axis distance of the bars counts for every kind of column, and an own weight that acts in another stage does not relieve the sheeting.
#[test]
fn entered_bars_and_weights_count_where_they_act() {
    use semio_s_artifact_norm_en1994_model::{ActionStage, SlabAction};
    let example = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let axis = |axis_m: f64| {
        let mut doc = example.clone();
        (doc.columns[0].reinforcement_as_m2, doc.columns[0].rebar_cover_m) = (0.004, axis_m);
        row(&doc, "en1994.6.7.3.mn.col-C1").utilization
    };
    assert_eq!(axis(0.0), axis(0.05));
    assert!(axis(0.105) > 1.1 * axis(0.05), "{} {}", axis(0.105), axis(0.05));
    let sheeting = |category: &str, stage: ActionStage, q_area_pa: f64| {
        let mut doc = example.clone();
        doc.slabs[0].actions.push(SlabAction::permanent_area("G-extra", stage, category, q_area_pa));
        row(&doc, "en1994.9.3.sheeting.slab-S1").utilization
    };
    let plain = row(&example, "en1994.9.3.sheeting.slab-S1").utilization;
    assert_eq!(sheeting("self_sheeting", ActionStage::Composite, 110.0), plain);
    assert!(sheeting("self_sheeting", ActionStage::Construction, 200.0) > plain);
    assert_eq!(sheeting("wet_concrete", ActionStage::Construction, 100.0), plain);
    assert!(sheeting("wet_concrete", ActionStage::Construction, 6.0e3) > plain);
}

/// 🧭️ An encased I-section buckles about its weak axis with curve c at best, cold and in fire: a narrower flange or a worse curve raises the utilisation, a more favourable entry does not lower it, and a hollow section has no weak axis.
#[test]
fn an_encased_column_is_checked_about_its_weak_axis() {
    use semio_s_artifact_norm_en1994_model::{BucklingCurve, ColumnKind};
    let hollow = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let (axial, fire) = ("en1994.6.7.3.npl.col-C1", "en1994.1-2.4.3.5.column.col-C1");
    let encased = |width_m: f64, curve: BucklingCurve| {
        let mut doc = hollow.clone();
        let col = &mut doc.columns[0];
        (col.kind, col.buckling_curve, col.length_m) = (ColumnKind::Encased, curve, 6.0);
        (col.outer_size_m, col.section_height_m, col.section_width_m, col.section_tw_m, col.section_tf_m, col.rebar_cover_m) = (0.45, 0.3, width_m, 0.011, 0.019, 0.05);
        (col.steel_a_m2, col.concrete_a_m2, col.i_m4) = (0.0095, 0.19, 1.2e-4);
        doc
    };
    let of = |width_m: f64, curve: BucklingCurve| [axial, fire].map(|id| row(&encased(width_m, curve), id));
    let [cold, hot] = of(0.3, BucklingCurve::A);
    assert!(cold.explanation.en.contains("buckling about the weak axis governs, curve c") && cold.explanation.de.contains("Knicken um die schwache Achse maßgebend, Linie c"), "{} | {}", cold.explanation.en, cold.explanation.de);
    assert!(hot.explanation.en.contains("Buckling about the weak axis governs") && hot.explanation.de.contains("Knicken um die schwache Achse maßgebend"), "{} | {}", hot.explanation.en, hot.explanation.de);
    let [narrow, narrow_hot] = of(0.15, BucklingCurve::A);
    assert!(narrow.utilization > cold.utilization && narrow_hot.utilization > hot.utilization, "{} {} | {} {}", narrow.utilization, cold.utilization, narrow_hot.utilization, hot.utilization);
    assert_eq!(of(0.3, BucklingCurve::C)[0].utilization, cold.utilization);
    assert!(of(0.3, BucklingCurve::D)[0].utilization > cold.utilization);
    assert!(row(&hollow, axial).explanation.en.contains("same section about both axes, curve a"), "{}", row(&hollow, axial).explanation.en);
}

/// 🧱️ Local buckling looks at the plate that can buckle: the flange of a partially encased section, nothing where the concrete covers the flanges, the flange again where the cover is too thin, and the wall of a tube. The concrete width and the unused tube wall change nothing.
#[test]
fn local_buckling_takes_the_flange_of_an_encased_section() {
    use semio_s_artifact_norm_en1994_checks::part_column::{local_buckling_util, slender_plate};
    use semio_s_artifact_norm_en1994_model::ColumnKind;
    let mut col = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De).columns[0].clone();
    let eps = (235e6 / col.steel_f_y_pa).sqrt();
    assert!((local_buckling_util(&col) - col.outer_size_m / col.wall_thickness_m / (52.0 * eps)).abs() < 1e-12);
    (col.section_height_m, col.section_width_m, col.section_tw_m, col.section_tf_m) = (0.3, 0.3, 0.011, 0.01);
    (col.kind, col.outer_size_m, col.wall_thickness_m) = (ColumnKind::PartiallyEncased, 0.3, 0.001);
    assert!((local_buckling_util(&col) - 30.0 / (44.0 * eps)).abs() < 1e-12);
    (col.kind, col.outer_size_m) = (ColumnKind::Encased, 0.45);
    assert_eq!((slender_plate(&col), local_buckling_util(&col)), (None, 0.0));
    col.outer_size_m = 0.36;
    assert_eq!(slender_plate(&col).map(|plate| plate.field), Some("sectionTfM"));
    assert!((local_buckling_util(&col) - 30.0 / (40.0 * eps)).abs() < 1e-12);
}

/// 🧰️ Every remedy of a failing column row clears that row when it is applied alone, and a row no single value clears says so.
#[test]
fn column_remedies_clear_their_row() {
    use semio_s_plugin_norm_compliance::{AnnexChoice, CheckStatus};
    let example = En1994Snapshot::example(AnnexChoice::De);
    let (axial, bending) = ("en1994.6.7.3.npl.col-C1", "en1994.6.7.3.mn.col-C1");
    let changed = |edit: &dyn Fn(&mut En1994Snapshot)| {
        let mut doc = example.clone();
        edit(&mut doc);
        doc
    };
    let grown = |id: &str, by: &dyn Fn(&mut En1994Snapshot, f64)| (1..200).map(|step| changed(&|d| by(d, 1.0 + 0.1 * f64::from(step)))).find(|doc| row(doc, id).status == CheckStatus::Fail).expect("a failing column");
    let cases = [
        (axial, changed(&|d| d.columns[0].wall_thickness_m = 0.004)),
        (axial, grown(axial, &|d, factor| d.columns[0].actions.iter_mut().for_each(|a| a.n_k_n *= factor))),
        (bending, grown(bending, &|d, factor| d.columns[0].actions.iter_mut().for_each(|a| a.m_k_nm *= factor))),
    ];
    for (id, doc) in &cases {
        let failed = row(doc, id);
        assert!(failed.status == CheckStatus::Fail && !failed.remedies.is_empty(), "{id}: {:?} {}", failed.status, failed.explanation.en);
        for remedy in &failed.remedies {
            let mut fixed = doc.clone();
            let col = &mut fixed.columns[0];
            let value = remedy.required.value;
            let path = remedy.target.path.as_str();
            match path.rsplit('.').next().expect("leaf") {
                "wallThicknessM" => col.wall_thickness_m = value,
                "concreteFCkPa" => col.concrete_f_ck_pa = value,
                "nKN" => col.actions.iter_mut().filter(|a| path.contains(&format!("[id={}]", a.id))).for_each(|a| a.n_k_n = value),
                "mKNm" => col.actions.iter_mut().filter(|a| path.contains(&format!("[id={}]", a.id))).for_each(|a| a.m_k_nm = value),
                other => panic!("{id}: {other}"),
            }
            let after = row(&fixed, id);
            assert!(after.status != CheckStatus::Fail && after.utilization <= 1.0, "{id} {path} = {value}: {}", after.utilization);
        }
    }
    let hopeless = row(&changed(&|d| d.columns[0].actions.iter_mut().for_each(|a| a.n_k_n = 1.0e9)), axial);
    assert!(hopeless.remedies.is_empty() && hopeless.explanation.en.contains("choose a larger section") && hopeless.explanation.de.contains("einen größeren Querschnitt wählen"), "{:?} {}", hopeless.remedies, hopeless.explanation.en);
}

/// 📖️ Every check unit declares the document-wide choices and values it reads, so an edit of one of them never leaves an old row behind.
#[test]
fn every_unit_declares_the_document_choices_it_reads() {
    use semio_s_artifact_norm_en1994_model::{FatigueDetail, FireRating, StructureKind};
    use semio_s_plugin_norm_compliance::{incremental_evaluation::UnitSource, AnnexChoice, ReliabilityClass};
    type Edits = Vec<fn(&mut En1994Snapshot)>;
    let changes: [(&str, Edits); 7] = [
        ("annex", vec![|d| d.annex = AnnexChoice::En, |d| d.annex = AnnexChoice::De]),
        ("reliabilityClass", vec![|d| d.reliability_class = ReliabilityClass::RC1, |d| d.reliability_class = ReliabilityClass::RC3]),
        ("structureKind", vec![|d| d.structure_kind = StructureKind::Building, |d| d.structure_kind = StructureKind::Bridge]),
        ("steelFYPa", vec![|d| d.steel_f_y_pa = 235e6, |d| d.steel_f_y_pa = 460e6]),
        ("fireRating", vec![|d| d.fire_rating = FireRating::Unrated, |d| d.fire_rating = FireRating::R120]),
        ("insulationThicknessM", vec![|d| d.insulation_thickness_m = 0.005, |d| d.insulation_thickness_m = 0.06]),
        ("fatigueDetail", vec![|d| d.fatigue_detail = FatigueDetail::Reinforcement, |d| d.fatigue_detail = FatigueDetail::StudWelded]),
    ];
    let (mut undeclared, mut moved) = (std::collections::BTreeSet::new(), std::collections::BTreeSet::new());
    for document in [En1994Snapshot::example(AnnexChoice::De), En1994Snapshot::bridge_girder(), En1994Snapshot::full_showcase()] {
        for unit in crate::En1994Units::units(&document) {
            let rows = unit.execute(&document);
            for (path, edits) in &changes {
                for edit in edits {
                    let mut changed = document.clone();
                    edit(&mut changed);
                    if unit.execute(&changed) != rows {
                        moved.insert(*path);
                        if !unit.reads.covers(path) {
                            undeclared.insert(format!("{:?} reads {path}", unit.id));
                        }
                    }
                }
            }
        }
    }
    assert!(undeclared.is_empty(), "{undeclared:#?}");
    assert_eq!(moved.len(), changes.len(), "{moved:?}");
}

/// 🏹️ The initial bow bends a column that carries an axial force: with a small entered moment it governs the M–N row, grows with the length and the force, and leaves a column without axial force alone.
#[test]
fn the_initial_bow_governs_a_column_with_a_small_moment() {
    use semio_s_plugin_norm_compliance::{AnnexChoice, CheckStatus};
    let id = "en1994.6.7.3.mn.col-C1";
    let with = |length_m: f64, axial_n: f64, moment_nm: f64| {
        let mut doc = En1994Snapshot::example(AnnexChoice::De);
        doc.columns[0].length_m = length_m;
        doc.columns[0].actions.truncate(1);
        (doc.columns[0].actions[0].n_k_n, doc.columns[0].actions[0].m_k_nm) = (axial_n, moment_nm);
        row(&doc, id)
    };
    let (small, none, bent) = (with(3.0, 1.0e6, 1.0e3), with(3.0, 0.0, 1.0e3), with(3.0, 0.0, 1.0e6 * 3.0 / 300.0 + 1.0e3));
    assert!(small.utilization > 5.0 * none.utilization && small.utilization >= 0.7 * bent.utilization, "{} {} {}", small.utilization, none.utilization, bent.utilization);
    assert!(with(4.5, 1.0e6, 1.0e3).utilization > small.utilization && with(3.0, 1.5e6, 1.0e3).utilization > small.utilization);
    for (en, de) in [("with the initial bow e₀ = L/300", "mit der Vorkrümmung e₀ = L/300"), ("are not compared with the printed standard", "sind nicht mit der gedruckten Norm verglichen")] {
        assert!(small.explanation.en.contains(en) && small.explanation.de.contains(de), "{} | {}", small.explanation.en, small.explanation.de);
    }
    assert_eq!(small.status, CheckStatus::UnverifiedBasis);
    assert_eq!(with(3.0, 1.0e8, 0.0).status, CheckStatus::Fail);
}

/// 🧯️ A fire row offers a board only where that board clears it, in whole millimetres; a beam overloaded even when cold gets no thickness but the hint to change the section or the actions.
#[test]
fn fire_rows_offer_only_a_board_that_clears_them() {
    use semio_s_plugin_norm_compliance::{AnnexChoice, CheckStatus};
    let (theta, bending) = ("en1994.1-2.4.3.theta.beam-B1", "en1994.1-2.4.3.mfi.beam-B1");
    let mut bare = En1994Snapshot::example(AnnexChoice::De);
    bare.insulation_thickness_m = 0.001;
    let mut offered = 0;
    for id in [theta, bending] {
        let check = row(&bare, id);
        if check.status != CheckStatus::Fail {
            continue;
        }
        let remedy = check.remedies.iter().find(|r| r.target.path == "insulationThicknessM").unwrap_or_else(|| panic!("{id}: {:?}", check.remedies));
        let need = remedy.required.value;
        assert!((need * 1e3 - (need * 1e3).round()).abs() < 1e-9 && remedy.action.en.contains(&format!("≥ {:.0} mm", need * 1e3)), "{id}: {need} {}", remedy.action.en);
        let status = |thickness_m: f64| {
            let mut doc = bare.clone();
            doc.insulation_thickness_m = thickness_m;
            row(&doc, id).status
        };
        assert!(status(need) != CheckStatus::Fail && status(need - 1e-3) == CheckStatus::Fail, "{id}: {need}");
        offered += 1;
    }
    assert!(offered > 0);
    let mut overloaded = bare.clone();
    overloaded.beams[0].actions.iter_mut().filter(|a| a.id == "Q-office").for_each(|a| a.q_area_pa = 1e6);
    for thickness_m in [0.001, 0.2, 0.25] {
        overloaded.insulation_thickness_m = thickness_m;
        let check = row(&overloaded, bending);
        assert_eq!(check.status, CheckStatus::Fail, "{thickness_m}");
        assert!(check.remedies.len() == 1 && !check.remedies[0].applicable && check.remedies[0].target.path == "beams[id=beam-B1].steel.designation", "{thickness_m}: {:?}", check.remedies);
        assert!(check.remedies[0].action.en.contains("Insulation alone is not enough") && check.remedies[0].action.de.contains("Dämmung allein genügt nicht"), "{:?}", check.remedies[0].action);
    }
}

/// 📏️ Every column row that rests on buckling names the entered length as buckling length in both languages and never holds without it being confirmed; a failure stays a failure, the load introduction uses the real length, and a longer entry raises the utilisation.
#[test]
fn the_entered_column_length_is_named_as_unconfirmed_buckling_length() {
    use semio_s_plugin_norm_compliance::{AnnexChoice, CheckStatus};
    let families = ["6.7.1.scope", "6.7.3.npl", "6.7.3.mn", "1-2.4.3.5.column"];
    let (en, de) = ("m is used as buckling length: both ends held against sway, factor 1.0", "m wird als Knicklänge verwendet: beide Enden gegen seitliches Verschieben gehalten, Beiwert 1,0");
    let names = |check: &semio_s_plugin_norm_compliance::CheckResult| check.explanation.en.contains(en) && check.explanation.de.contains(de);
    let mut open = std::collections::BTreeSet::new();
    let mut example = En1994Snapshot::example(AnnexChoice::De);
    for doc in [example.clone(), En1994Snapshot::full_showcase(), En1994Snapshot::fire_demanding()] {
        let checks = evaluate(&doc).checks;
        for (family, col) in families.iter().flat_map(|family| doc.columns.iter().map(move |col| (family, col))) {
            let Some(check) = checks.iter().find(|c| c.id == format!("en1994.{family}.{}", col.id)) else { continue };
            if *family == "1-2.4.3.5.column" && !check.explanation.en.contains("N_fi,cr") {
                continue;
            }
            assert!(names(check) && matches!(check.status, CheckStatus::UnverifiedBasis | CheckStatus::Fail), "{}: {:?} {}", check.id, check.status, check.explanation.en);
            if check.status == CheckStatus::UnverifiedBasis {
                open.insert(*family);
            }
        }
        assert!(checks.iter().filter(|c| c.id.starts_with("en1994.6.7.4.")).all(|c| !names(c)));
    }
    assert!(open.is_superset(&["6.7.1.scope", "6.7.3.npl", "6.7.3.mn"].into()), "{open:?}");
    let id = "en1994.6.7.3.npl.col-C1";
    let short = row(&example, id).utilization;
    example.columns[0].length_m *= 2.0;
    assert!(row(&example, id).utilization > short);
    example.columns[0].actions.iter_mut().for_each(|a| a.n_k_n *= 100.0);
    let failed = row(&example, id);
    assert!(failed.status == CheckStatus::Fail && names(&failed), "{:?} {}", failed.status, failed.explanation.en);
}

/// 🇩🇪️ Every German text of the calculated examples reads as German: no English sentence, no English word of an entered choice, the decimal comma in every number outside clause, table, figure and equation numbers and registry ids, and in neither language the stored key of a choice. The names the document gives its parts and actions are the words of the user and stay out.
#[test]
fn every_calculated_example_reads_as_german() {
    use semio_s_plugin_norm_compliance::{german_leaks, AnnexChoice};
    let words = ["supported", "span ", "propped", "trapezoidal", "composite", "construction", "filled", "encased", "welded", "slab)", "web)", "n/a", "leading", " vs ", "Table ", " with ", " bars", "strength"];
    let keys = ["simply_supported", "continuous_2_span", "end_span", "interior_span", "concrete_filled", "partially_encased", "re_entrant", "stud_welded", "shear_connector", "flange_butt_weld", "hot_rolled", "cold_worked"];
    let reference = |word: &str| ["EN", "Gl.", "Abs.", "Abschnitt", "Tabelle", "Tabellen", "Bild", "GZT", "-1", "-2", "-5"].iter().any(|end| word.trim_end_matches([',', ';', ')']).ends_with(end));
    let written = |text: &str| text.split_whitespace().filter(|word| !["ndp.", "en1994."].iter().any(|id| word.trim_start_matches('(').starts_with(id))).collect::<Vec<_>>().join(" ");
    let point = |text: &str| {
        let words: Vec<&str> = std::iter::once("").chain(text.split_whitespace()).collect();
        words.windows(2).any(|pair| {
            let number = pair[1].trim_matches(|c: char| !c.is_ascii_digit());
            number.contains('.') && number.parse::<f64>().is_ok() && !pair[1].contains(['§', ':']) && !reference(pair[0])
        })
    };
    let mut found = Vec::new();
    for doc in [En1994Snapshot::example(AnnexChoice::En), En1994Snapshot::example(AnnexChoice::De), En1994Snapshot::full_showcase(), En1994Snapshot::unpropped_building(), En1994Snapshot::custom_plate_building(), En1994Snapshot::bridge_girder(), En1994Snapshot::fire_demanding()] {
        let report = evaluate(&doc);
        let actions = doc.beams.iter().flat_map(|b| b.actions.iter().map(|a| &a.id)).chain(doc.columns.iter().flat_map(|c| c.actions.iter().map(|a| &a.id))).chain(doc.slabs.iter().flat_map(|s| s.actions.iter().map(|a| &a.id)));
        let members = doc.beams.iter().map(|b| &b.id).chain(doc.columns.iter().map(|c| &c.id)).chain(doc.slabs.iter().map(|s| &s.id));
        let shown = members.clone().map(|id| semio_s_artifact_norm_en1994_checks::names::short(id).to_owned());
        let mut names: Vec<String> = members.chain(doc.cases.iter().map(|c| &c.id)).chain(actions).cloned().chain(shown).filter(|name| !name.is_empty()).collect();
        names.sort_by_key(|name| std::cmp::Reverse(name.len()));
        found.extend(german_leaks(&report));
        for check in &report.checks {
            if keys.iter().any(|key| check.explanation.en.contains(key)) {
                found.push(format!("{}: {}", check.id, check.explanation.en));
            }
            let texts = [&check.title.de, &check.explanation.de].into_iter().chain(check.remedies.iter().map(|remedy| &remedy.action.de));
            for text in texts.map(|text| names.iter().fold(written(text), |text, name| text.replace(name.as_str(), "…"))) {
                if keys.iter().any(|key| text.contains(key)) || point(&text) || words.iter().any(|word| text.contains(word)) {
                    found.push(format!("{}: {text}", check.id));
                }
            }
        }
    }
    found.sort();
    found.dedup();
    assert!(found.is_empty(), "{found:#?}");
}

/// 🚨️ No number of a member or of a design case, zero, negative or made up to ten thousand times larger or smaller, gives a row a negative or endless utilisation: such a row would count as met. Only the units that declare a read of the number run; `every_unit_declares_the_document_choices_it_reads` and the incremental laws hold those declarations.
#[test]
fn no_extreme_number_makes_a_utilisation_negative_or_endless() {
    use semio_framework_value::{DslValue, FromValue, Number, ToValue};
    use semio_s_artifact_norm_en1994_model::{ColumnKind, SupportCondition};
    use semio_s_plugin_norm_compliance::{incremental_evaluation::UnitSource, AnnexChoice};
    fn numbers(value: &DslValue, path: &mut Vec<usize>, name: &str, out: &mut Vec<(Vec<usize>, String)>) {
        let mut inside = |index: usize, child: &DslValue, name: String| {
            path.push(index);
            numbers(child, path, &name, out);
            path.pop();
        };
        match value {
            DslValue::Object(entries) => entries.iter().enumerate().for_each(|(index, (key, child))| inside(index, child, format!("{name}.{key}"))),
            DslValue::Array(items) => items.iter().enumerate().for_each(|(index, child)| inside(index, child, format!("{name}.{index}"))),
            DslValue::Number(_) => out.push((path.clone(), name.trim_start_matches('.').to_owned())),
            _ => {}
        }
    }
    fn scaled(value: &DslValue, path: &[usize], factor: f64) -> DslValue {
        match (value, path) {
            (DslValue::Object(entries), [head, rest @ ..]) => DslValue::Object(entries.iter().enumerate().map(|(index, (key, child))| (key.clone(), if index == *head { scaled(child, rest, factor) } else { child.clone() })).collect()),
            (DslValue::Array(items), [head, rest @ ..]) => DslValue::Array(items.iter().enumerate().map(|(index, child)| if index == *head { scaled(child, rest, factor) } else { child.clone() }).collect()),
            (DslValue::Number(Number::Float(number)), []) => DslValue::Number(Number::Float(number * factor)),
            (DslValue::Number(Number::UInt(number)), []) => DslValue::Number(Number::UInt((*number as f64 * factor).round() as u64)),
            (other, _) => other.clone(),
        }
    }
    let mut beam = En1994Snapshot::example(AnnexChoice::De);
    beam.studs = beam.studs.into_iter().step_by(12).collect();
    let (mut column, mut slab) = (beam.clone(), beam.clone());
    (beam.columns, beam.slabs) = (vec![], vec![]);
    (column.beams, column.slabs, column.studs) = (vec![], vec![], vec![]);
    (slab.beams, slab.columns, slab.studs) = (vec![], vec![], vec![]);
    let mut continuous = beam.clone();
    continuous.beams[0].support = SupportCondition::Continuous2Span;
    let mut girder = En1994Snapshot { columns: vec![], slabs: vec![], ..En1994Snapshot::bridge_girder() };
    girder.studs = girder.studs.into_iter().step_by(40).collect();
    let encased = |kind: ColumnKind| {
        let mut document = column.clone();
        let col = &mut document.columns[0];
        col.kind = kind;
        (col.section_height_m, col.section_width_m, col.section_tw_m, col.section_tf_m) = (0.2, 0.2, 0.009, 0.015);
        document
    };
    let (cased, partly) = (encased(ColumnKind::Encased), encased(ColumnKind::PartiallyEncased));
    let cases = En1994Snapshot { beams: vec![], columns: vec![], slabs: vec![], studs: vec![], cases: semio_s_artifact_norm_en1994_checks::case_catalogue::catalogue_demo_cases(), ..beam.clone() };
    let broken = |document: En1994Snapshot| {
        let value = document.to_value();
        let units = crate::En1994Units::units(&document);
        let (mut leaves, mut tried, mut found) = (Vec::new(), 0, Vec::new());
        numbers(&value, &mut Vec::new(), "", &mut leaves);
        for (path, name) in leaves {
            let readers: Vec<_> = units.iter().filter(|unit| unit.reads.covers(&name)).collect();
            for factor in [0.0, -1.0, 1e-4, 1e-3, 0.1, 0.5, 3.0, 1e3, 1e4] {
                let changed = En1994Snapshot::from_value(scaled(&value, &path, factor)).expect("a changed number is a document");
                tried += 1;
                let rows = readers.iter().flat_map(|unit| unit.execute(&changed));
                found.extend(rows.filter(|check| !check.utilization.is_finite() || check.utilization < 0.0).map(|check| format!("{name} × {factor}: {} {:?} {}", check.id, check.status, check.utilization)));
            }
        }
        (tried, found)
    };
    let results: Vec<(usize, Vec<String>)> = std::thread::scope(|scope| {
        let runs: Vec<_> = [beam, continuous, girder, column, cased, partly, slab, cases].into_iter().map(|document| scope.spawn(|| broken(document))).collect();
        runs.into_iter().map(|run| run.join().expect("a document")).collect()
    });
    assert!(results.iter().all(|(tried, _)| *tried > 100), "{:?}", results.iter().map(|(tried, _)| tried).collect::<Vec<_>>());
    let found: Vec<&String> = results.iter().flat_map(|(_, found)| found).collect();
    assert!(found.is_empty(), "{}: {:#?}", found.len(), found.iter().take(60).collect::<Vec<_>>());
}

/// ⬆️ Lifting loads count in the serviceability rows with their own size, on the steel or the cracked section, and are never dropped as relief; the rows say so in both languages.
#[test]
fn uplift_counts_in_the_stress_and_deflection_rows() {
    let lifted = |area_pa: f64| {
        let mut document = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
        document.beams[0].actions.iter_mut().find(|action| action.id == "Q-office").expect("the imposed load").q_area_pa = area_pa;
        ["7.2.2.stress", "7.3.1.deflection", "7.3.1.deflection-variable"].map(|family| row(&document, &format!("en1994.{family}.beam-B1")))
    };
    let (once, twice) = (lifted(-40e3), lifted(-80e3));
    for (one, two) in once.iter().zip(&twice) {
        assert!(one.utilization > 0.0 && two.utilization > 1.5 * one.utilization, "{}: {} {}", one.id, one.utilization, two.utilization);
        assert!(one.explanation.en.contains("uplift") && one.explanation.de.to_lowercase().contains("abhebende"), "{:?}", one.explanation);
    }
    assert!((twice[2].utilization - 2.0 * once[2].utilization).abs() < 1e-6 * twice[2].utilization);
    assert!(lifted(3e3).iter().all(|check| !check.explanation.en.contains("uplift")));
}

/// 🧯️ A board thicker than the model calculates, such as 25 m typed for 25 mm, leaves every fire row of the beam open and names the field in both languages.
#[test]
fn a_board_beyond_the_model_leaves_the_fire_rows_open() {
    use semio_s_plugin_norm_compliance::CheckStatus;
    let rows = |thickness_m: f64| {
        let mut document = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
        document.insulation_thickness_m = thickness_m;
        ["1-2.4.2.insulation", "1-2.4.3.theta", "1-2.4.3.mfi"].map(|family| row(&document, &format!("en1994.{family}.beam-B1")))
    };
    for check in rows(25.0) {
        assert!(check.status == CheckStatus::UnverifiedBasis && check.utilization >= 0.0, "{}: {:?} {}", check.id, check.status, check.utilization);
        assert!(check.explanation.en.contains("Outside the range of our model: 25 m") && check.explanation.de.contains("Außerhalb des Bereichs unseres Modells"), "{:?}", check.explanation);
        assert!([&check.explanation.en, &check.explanation.de].iter().all(|text| !text.contains("insulationThicknessM")));
    }
    assert!(rows(0.2).iter().all(|check| !check.explanation.en.contains("Outside the range of our model")));
}

/// 🔗️ By hand: a tube of 400 × 20 mm carries 1.35 · 1050 + 1.5 · 350 = 1942.5 kN, of which 1 − 10792 / 13905.7 goes into the concrete and the bars: 434.96 kN over 4 · 0.36 · 0.8 m² give 0.3776 MPa against 0.40 MPa. The outside of the tube would give 0.85. A smaller entered force changes nothing and is named, a larger one counts.
#[test]
fn a_filled_column_transfers_its_load_on_the_inside_of_the_tube() {
    let with = |entered: f64| {
        let mut document = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
        let column = &mut document.columns[0];
        (column.outer_size_m, column.wall_thickness_m, column.steel_a_m2, column.concrete_a_m2, column.i_m4) = (0.4, 0.02, 0.0304, 0.1296, 7.34e-4);
        (column.actions[0].n_k_n, column.actions[1].n_k_n, column.introduced_force_n) = (1050e3, 350e3, entered);
        row(&document, "en1994.6.7.4.introduction.col-C1")
    };
    let hand = 1942.5e3 * (1.0 - 10_792e3 / (10_792e3 + 0.1296 * 20e6 + 0.0012 * 500e6 / 1.15)) / (4.0 * 0.36 * 0.8) / 0.4e6;
    let (none, small, large) = (with(0.0), with(3.0e5), with(1.0e6));
    assert!((none.utilization - hand).abs() < 1e-3 * hand, "{} {hand}", none.utilization);
    assert_eq!(small.utilization, none.utilization);
    assert!(small.explanation.en.contains("kN is smaller") && small.explanation.de.contains("kN ist kleiner"), "{:?}", small.explanation);
    assert!((large.utilization - 1.0e6 / (4.0 * 0.36 * 0.8) / 0.4e6).abs() < 1e-3 * large.utilization);
    assert!(!none.explanation.en.contains("The entered force") && !large.explanation.en.contains("is smaller"));
}

/// 🧵️ The bars over a support pull on the studs: a cantilever, which has no span moment, still needs them, and a span beside a support needs more than a simple one.
#[test]
fn the_studs_carry_the_bars_over_a_support() {
    use semio_s_artifact_norm_en1994_model::SupportCondition;
    use semio_s_plugin_norm_compliance::CheckStatus;
    let with = |support: SupportCondition, studs: usize| {
        let mut document = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
        document.beams[0].support = support;
        document.beams[0].as_hogging_m2_per_m = 2.0e-3;
        let start = if support == SupportCondition::Cantilever { document.beams[0].span_m } else { 0.0 };
        document.studs = semio_s_artifact_norm_en1994_model::Stud::typical_row("beam-B1", start + 4.0, 0.15, studs as u32);
        row(&document, "en1994.6.6.3.1.prd.beam-B1")
    };
    let (few, many) = (with(SupportCondition::Cantilever, 2), with(SupportCondition::Cantilever, 50));
    assert_eq!(few.status, CheckStatus::Fail, "{} {}", few.utilization, few.explanation.en);
    assert!(many.utilization > 0.0 && (few.utilization / many.utilization - 25.0).abs() < 1e-6 * few.utilization, "{} {}", few.utilization, many.utilization);
    let by_hand = 2.0e-3 * 1.0 * 500e6 / 1.15 / (2.0 * 0.85 * 0.8 * 450e6 * std::f64::consts::PI * 0.019_f64.powi(2) / 4.0 / 1.25);
    assert!((few.utilization - by_hand).abs() < 1e-3 * by_hand, "{} {by_hand}", few.utilization);
    assert!(few.explanation.en.contains("also carry the slab bars") && few.explanation.de.contains("tragen zusätzlich die Plattenbewehrung"), "{:?}", few.explanation);
    let (simple, end) = (with(SupportCondition::SimplySupported, 50), with(SupportCondition::EndSpan, 50));
    assert!(end.utilization > simple.utilization && !simple.explanation.en.contains("slab bars"), "{} {}", end.utilization, simple.utilization);
}

/// 🧷️ A concentrated force and the bending moment act on the web together: more floor load raises the patch loading row although the force stays.
#[test]
fn patch_loading_counts_the_bending_moment() {
    use semio_s_artifact_norm_en1994_model::{ActionKind, ActionStage, CharacteristicAction};
    let with = |area_pa: f64| {
        let mut document = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
        document.beams[0].actions.iter_mut().find(|action| action.id == "Q-office").expect("the imposed load").q_area_pa = area_pa;
        document.beams[0].actions.push(CharacteristicAction::point_force("P", ActionStage::Composite, ActionKind::Imposed, "B", 5e3));
        row(&document, "en1994.6.4.patch.beam-B1")
    };
    let (light, heavy) = (with(2e3), with(60e3));
    assert!(heavy.utilization > 1.5 * light.utilization, "{} {}", light.utilization, heavy.utilization);
    assert!(heavy.explanation.en.contains("With the bending moment") && heavy.explanation.de.contains("Mit dem Biegemoment"), "{:?}", heavy.explanation);
}

/// 🔁️ By hand for the German annex: with ranges of 40 MPa in the flange and in the studs the weld over a support carries the sum of both utilisations against 1.3, in a simple span the studs alone count.
#[test]
fn a_stud_weld_over_a_support_carries_both_ranges() {
    use semio_s_artifact_norm_en1994_model::{ActionKind, SupportCondition};
    let with = |support: SupportCondition| {
        let mut document = En1994Snapshot::bridge_girder();
        document.beams[0].support = support;
        document.beams[0].actions.iter_mut().filter(|action| action.kind == ActionKind::Fatigue).for_each(|action| (action.delta_sigma_k_pa, action.delta_tau_k_pa) = (40e6, 40e6));
        ["en1994.2.6.8.2.delta-sigma.beam-B1", "en1994.2.6.8.3.stud.beam-B1"].map(|id| row(&document, id).utilization)
    };
    let ([flange, alone], [same, together]) = (with(SupportCondition::SimplySupported), with(SupportCondition::EndSpan));
    assert_eq!(flange, same);
    assert!((together - (flange + alone) / 1.3).abs() < 1e-9 && together > alone, "{flange} {alone} {together}");
}

/// 🕳️ No entered bars over the support of a continuous beam or a cantilever leave the rows of the studs open and name the field; they never mean that nothing pulls.
#[test]
fn missing_bars_over_a_support_leave_the_stud_rows_open() {
    use semio_s_artifact_norm_en1994_model::SupportCondition;
    use semio_s_plugin_norm_compliance::CheckStatus;
    for support in [SupportCondition::EndSpan, SupportCondition::Cantilever] {
        let mut document = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
        (document.beams[0].support, document.beams[0].as_hogging_m2_per_m) = (support, 0.0);
        if support == SupportCondition::Cantilever {
            document.studs.iter_mut().for_each(|stud| stud.x_m += 8.0);
        }
        let check = row(&document, "en1994.6.6.3.1.prd.beam-B1");
        assert_eq!(check.status, CheckStatus::UnverifiedBasis, "{support:?} {}", check.utilization);
        assert!(check.explanation.en.contains("No slab bars are entered over the support") && check.explanation.de.contains("keine Plattenbewehrung eingegeben"), "{:?}", check.explanation);
        assert!(check.remedies.iter().any(|remedy| remedy.target.path == "beams[id=beam-B1].asHoggingM2PerM"), "{:?}", check.remedies);
    }
}

/// 🧵️ The studs of the neighbouring span anchor the same bars: none entered leaves the row open, too few fail it, enough close the question. By hand: A_s·f_sd = 1000 mm² · 500/1.15 MPa = 435 kN against the studs of the weaker side with 0.85 · 81.7 kN each; the steel section alone carries the span moment.
#[test]
fn both_sides_of_a_support_need_studs_for_the_bars() {
    use semio_s_artifact_norm_en1994_model::{Stud, SupportCondition};
    use semio_s_plugin_norm_compliance::CheckStatus;
    let with = |beyond: u32| {
        let mut document = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
        (document.beams[0].support, document.beams[0].as_hogging_m2_per_m) = (SupportCondition::EndSpan, 1.0e-3);
        document.studs.extend((0..beyond).map(|n| Stud::typical(&format!("next-{n}"), "beam-B1", 8.2 + 0.09 * f64::from(n))));
        row(&document, "en1994.6.6.3.1.prd.beam-B1")
    };
    let (bars, stud) = (1.0e-3 * 1.0 * 500e6 / 1.15, 0.85 * 0.8 * 450e6 * std::f64::consts::PI * 0.019_f64.powi(2) / 4.0 / 1.25);
    let (none, few, short, enough) = (with(0), with(1), with(20), with(40));
    assert!(none.status == CheckStatus::UnverifiedBasis && none.explanation.en.contains("none are entered there") && none.explanation.de.contains("dort sind keine eingegeben"), "{:?}", none.explanation);
    assert!(few.status == CheckStatus::Fail && few.explanation.en.contains("beyond the right support governs"), "{} {:?}", few.utilization, few.explanation);
    assert!(few.remedies.iter().any(|remedy| remedy.target.path == "studs" && remedy.required.value > 8.0), "{:?}", few.remedies);
    assert!(short.utilization <= 1.0 && short.explanation.en.contains("beyond the right support governs"), "{} {:?}", short.utilization, short.explanation);
    assert!(enough.explanation.en.contains("carry the same force"), "{:?}", enough.explanation);
    for (check, studs) in [(&few, 1.0), (&short, 20.0), (&enough, 26.0)] {
        let by_hand = bars / (studs * stud);
        assert!((check.utilization - by_hand).abs() < 1e-3 * by_hand, "{studs} {} {by_hand}", check.utilization);
    }
}

/// 🔥️ In fire the moment over a support meets the steel section and the bars, not the composite section of the span: with the same loads the row of a continuous beam says that the slab is in tension.
#[test]
fn the_fire_moment_over_a_support_meets_the_section_in_tension() {
    use semio_s_artifact_norm_en1994_checks::{catalogue, part_1_1, part_en1990};
    let mut document = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    document.beams[0].support = semio_s_artifact_norm_en1994_model::SupportCondition::Continuous2Span;
    let check = row(&document, "en1994.1-2.4.3.mfi.beam-B1");
    let beam = &document.beams[0];
    let effects = part_en1990::fire_combination(&beam.actions, beam.span_m, beam.adjacent_span_m, beam.support, beam.spacing_m, document.annex, document.reliability_class);
    let section = part_1_1::isection(&beam.steel);
    let bars = beam.as_hogging_m2_per_m * catalogue::effective_width_m(0.5 * beam.span_m, 0.0, 0.5 * beam.spacing_m, 0.5 * beam.spacing_m, false);
    let cold = catalogue::plastic_hogging(&section, document.steel_f_y_pa, beam.slab_thickness_m, bars, 500e6, 0.04).0;
    assert!(check.utilization >= effects.m_hog_nm / cold * (1.0 - 1e-9), "{} {}", check.utilization, effects.m_hog_nm / cold);
    assert!(check.explanation.en.contains("The slab is in tension here") && check.explanation.de.contains("Die Platte wird hier gezogen"), "{:?}", check.explanation);
}

/// 🚧️ Entries outside the range of a formula leave the rows that use it open and name themselves: ribs that are too high or too narrow, and column concrete above C50/60.
#[test]
fn entries_outside_the_range_of_a_formula_leave_its_rows_open() {
    use semio_s_plugin_norm_compliance::CheckStatus;
    let base = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    for (height_m, width_m) in [(0.09, 0.12), (0.055, 0.05)] {
        let mut document = base.clone();
        (document.beams[0].sheeting.height_m, document.beams[0].sheeting.rib_width_m) = (height_m, width_m);
        document.beams[0].slab_thickness_m = 0.18;
        document.studs.iter_mut().for_each(|stud| stud.height_m = 0.15);
        let check = row(&document, "en1994.6.6.3.1.prd.beam-B1");
        assert!(check.status != CheckStatus::Pass, "{height_m} {width_m}");
        assert!(check.status == CheckStatus::Fail || check.explanation.en.contains("holds for ribs up to 85 mm high") && check.explanation.de.contains("gilt für Rippen bis 85 mm"), "{:?}", check.explanation);
    }
    let mut column = base;
    column.columns[0].concrete_f_ck_pa = 60e6;
    let check = row(&column, "en1994.6.7.3.npl.col-C1");
    assert!(check.status == CheckStatus::UnverifiedBasis && check.explanation.en.contains("outside C20/25 to C50/60") && check.explanation.de.contains("außerhalb C20/25 bis C50/60"), "{:?}", check.explanation);
}

/// 🧰️ Each remedy of a slab that fails in bending clears the row on its own, also where the concrete and not the bars limits the moment.
#[test]
fn slab_bending_remedies_clear_the_row() {
    use semio_s_plugin_norm_compliance::CheckStatus;
    for (bars, load) in [(2.5e-4, 40e3), (3.0e-3, 60e3)] {
        let mut document = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
        document.slabs[0].as_m2_per_m = bars;
        document.slabs[0].actions.iter_mut().filter(|action| action.id == "Q-slab").for_each(|action| action.q_area_pa = load);
        let check = row(&document, "en1994.9.7.2.mrd.slab-S1");
        assert!(check.status == CheckStatus::Fail && !check.remedies.is_empty(), "{bars} {}", check.utilization);
        for remedy in &check.remedies {
            let mut cured = document.clone();
            match remedy.target.path.rsplit('.').next() {
                Some("asM2PerM") => cured.slabs[0].as_m2_per_m = remedy.required.value,
                Some("concreteThicknessM") => cured.slabs[0].concrete_thickness_m = remedy.required.value,
                other => panic!("{other:?}"),
            }
            assert!(row(&cured, "en1994.9.7.2.mrd.slab-S1").utilization <= 1.0, "{} {}", remedy.target.path, remedy.required.value);
        }
    }
}

/// 🧱️ A board that stores too much heat for the formula leaves both rows of the steel temperature open and names its field, although it is thinner than the thickest board.
#[test]
fn a_heavy_board_on_a_slender_section_leaves_the_temperature_rows_open() {
    use semio_s_plugin_norm_compliance::CheckStatus;
    let mut document = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let steel = &mut document.beams[0].steel;
    (steel.designation, steel.a_m2) = ("PLATE-300".into(), 0.0045);
    for (board, open) in [(0.05, false), (0.1, true)] {
        document.insulation_thickness_m = board;
        for id in ["en1994.1-2.4.3.theta.beam-B1", "en1994.1-2.4.3.mfi.beam-B1"] {
            let check = row(&document, id);
            assert_eq!(check.explanation.en.contains("stores so much heat"), open && check.status != CheckStatus::Fail, "{id} {board} {:?}", check.explanation);
            assert_eq!(check.explanation.de.contains("speichert so viel Wärme"), check.explanation.en.contains("stores so much heat"));
            assert!(check.utilization >= 0.0 && check.status != CheckStatus::Pass);
        }
    }
}

/// 📏️ A span that is not above 0 has no ratio of spans: the row of the global analysis is open and names the field, with either sign of the neighbour.
#[test]
fn a_negative_span_gives_no_ratio_of_spans() {
    use semio_s_plugin_norm_compliance::CheckStatus;
    for adjacent in [0.0, 8.0] {
        let mut document = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
        let beam = &mut document.beams[0];
        (beam.support, beam.span_m, beam.adjacent_span_m) = (semio_s_artifact_norm_en1994_model::SupportCondition::Continuous2Span, -8.0, adjacent);
        let check = row(&document, "en1994.5.4.2.analysis.beam-B1");
        assert!(check.status == CheckStatus::UnverifiedBasis && check.utilization == 0.0, "{:?} {}", check.status, check.utilization);
        assert!(check.explanation.en.contains("The span is not above 0") && check.explanation.de.contains("Die Stützweite ist nicht größer als 0"), "{:?}", check.explanation);
    }
}

/// 🔥️ A concrete-filled hollow section is calculated by Table 4.7. By hand for R60 and the lowest load level: 200/300 for the size, 30/40 for the bars behind a 10 mm wall, 1.5 % against 12 cm² beside 720 cm² of concrete, which governs.
#[test]
fn a_filled_column_is_checked_by_table_4_7() {
    use semio_s_plugin_norm_compliance::CheckStatus;
    let example = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let id = "en1994.1-2.4.2.table-column.col-C1";
    let check = row(&example, id);
    assert!(check.status == CheckStatus::UnverifiedBasis && check.rated_utilisation().is_some(), "{:?} {}", check.status, check.explanation.en);
    assert!((check.utilization - 0.015 * (0.0012 + 0.072) / 0.0012).abs() < 1e-3, "{}", check.utilization);
    assert!(check.explanation.en.contains("ends are fixed in fire") && check.explanation.de.contains("im Brandfall eingespannt"), "{:?}", check.explanation);
    let model = row(&example, "en1994.1-2.4.3.5.column.col-C1");
    assert!(model.status == CheckStatus::NotApplicable && model.explanation.en.contains("Table 4.7") && model.explanation.de.contains("Tabelle 4.7"), "{:?}", model.explanation);

    let mut bare = example.clone();
    bare.columns[0].reinforcement_as_m2 = 0.0006;
    let failed = row(&bare, id);
    assert!(failed.status == CheckStatus::Fail && failed.remedies.len() == 1, "{} {:?}", failed.utilization, failed.remedies);
    bare.columns[0].reinforcement_as_m2 = failed.remedies[0].required.value;
    assert!(row(&bare, id).utilization <= 1.0);
}

/// 🚧️ A hollow section outside Table 4.7 is not calculated, and the row says in both languages why and names the entry.
#[test]
fn a_filled_column_outside_table_4_7_names_the_entry() {
    use semio_s_plugin_norm_compliance::CheckStatus;
    let cases: [(&str, &str, &str, fn(&mut En1994Snapshot)); 5] = [
        ("wallThicknessM", "300 mm / 20.0 mm is 15.0", "300 mm / 20,0 mm ergibt 15,0", |d| d.columns[0].wall_thickness_m = 0.02),
        ("wallThicknessM", "Wall thickness t is 0", "Wanddicke t ist 0", |d| d.columns[0].wall_thickness_m = 0.0),
        ("reinforcementFYkPa", "entered are 550 MPa", "eingegeben sind 550 MPa", |d| d.columns[0].reinforcement_f_yk_pa = 550e6),
        ("actions", "axial compression force", "Druckkraft", |d| d.columns[0].actions.clear()),
        ("actions", "no row for so high a load", "keine Zeile für eine so hohe Last", |d| d.columns[0].actions.iter_mut().for_each(|action| action.n_k_n *= 20.0)),
    ];
    for (field, en, de, change) in cases {
        let mut document = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
        change(&mut document);
        let check = row(&document, "en1994.1-2.4.2.table-column.col-C1");
        assert!(check.status == CheckStatus::UnverifiedBasis && check.rated_utilisation().is_none(), "{field} {:?}", check.status);
        assert!(check.explanation.en.contains(en) && check.explanation.de.contains(de), "{:?}", check.explanation);
        assert!(check.remedies.iter().any(|remedy| remedy.target.path.ends_with(field)), "{:?}", check.remedies);
    }
}

/// 🌊️ Wet concrete ponds on sheeting that sags more than a tenth of the slab depth: 1.0 mm sag 15.3 mm on 3 m under a 140 mm slab, so 10.7 mm more concrete counts and L/180 is exceeded; 1.2 mm stay below 14 mm.
#[test]
fn ponding_counts_from_a_tenth_of_the_slab_depth() {
    use semio_s_plugin_norm_compliance::CheckStatus;
    for (thickness, ponds) in [(0.001, true), (0.0012, false)] {
        let mut document = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
        document.slabs[0].sheeting.thickness_m = thickness;
        let check = row(&document, "en1994.9.3.sheeting.slab-S1");
        assert_eq!((check.status == CheckStatus::Fail, check.explanation.en.contains("mm more concrete counts"), check.explanation.de.contains("mm Beton zusätzlich")), (ponds, ponds, ponds), "{thickness} {} {:?}", check.utilization, check.explanation);
    }
}

/// 🔨️ A point force near a support stands on a strip narrower than 1 m. By hand for 0.2 m from the support of a 3 m span: 0.2 + 2 · 0.085 + 2 · 0.2 · (1 − 0.2/3) = 0.743 m, for vertical shear 0.557 m; at mid-span more than 1 m, which counts as 1 m.
#[test]
fn a_point_force_near_a_support_stands_on_a_narrow_strip() {
    use semio_s_artifact_norm_en1994_checks::part_slab::{actions_per_metre, strip_width_m};
    use semio_s_artifact_norm_en1994_model::{ActionKind, ActionStage, CharacteristicAction, SlabAction};
    let mut slab = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De).slabs[0].clone();
    let close = |a: f64, b: f64| (a - b).abs() < 1e-9;
    assert!(close(strip_width_m(&slab, 0.2 / 3.0, false), 0.37 + 0.4 * (1.0 - 0.2 / 3.0)) && close(strip_width_m(&slab, 0.2 / 3.0, true), 0.37 + 0.2 * (1.0 - 0.2 / 3.0)));
    assert!(close(strip_width_m(&slab, 2.8 / 3.0, true), strip_width_m(&slab, 0.2 / 3.0, true)) && strip_width_m(&slab, 0.5, true) > 1.0);
    slab.actions = [0.2, 1.5].map(|x_m| SlabAction::from(&CharacteristicAction { x_m, ..CharacteristicAction::point_force("P", ActionStage::Composite, ActionKind::Imposed, "B", 14e3) })).into();
    let forces: Vec<f64> = actions_per_metre(&slab, true).iter().map(|action| action.f_k_n).collect();
    assert!(close(forces[0], 14e3 / strip_width_m(&slab, 0.2 / 3.0, true)) && forces[1] == 14e3, "{forces:?}");
}

/// 🪝️ The slab bars push the plastic axis of the steel section up, so more of the web is in compression over a support than in plain bending. By hand for a 9.4 mm web 420.8 mm deep and 815 kN of bars: α = 0.79, c/t = 44.8 above the limit 40.0 of class 2.
#[test]
fn the_web_over_a_support_is_classified_with_the_pull_of_the_bars() {
    use semio_s_artifact_norm_en1994_checks::part_1_1::{section_class, web_class_over_support};
    let mut document = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let beam = &mut document.beams[0];
    beam.support = semio_s_artifact_norm_en1994_model::SupportCondition::Continuous2Span;
    let steel = &mut beam.steel;
    (steel.designation, steel.height_m, steel.width_m, steel.tw_m, steel.tf_m, steel.r_m) = ("PLATE-450".into(), 0.45, 0.19, 0.0094, 0.0146, 0.0);
    steel.a_m2 = 2.0 * 0.19 * 0.0146 + 0.4208 * 0.0094;
    assert_eq!((section_class(&beam.steel, 355e6), web_class_over_support(beam, 355e6, 0.0).0), (1, 1));
    let (class, share) = web_class_over_support(beam, 355e6, 815e3);
    assert!(class == 3 && (share - 0.7902).abs() < 1e-3, "{class} {share}");
    (beam.span_m, beam.as_hogging_m2_per_m) = (10.0, 0.0015);
    let check = row(&document, "en1994.6.2.1.2.hogging.beam-B1");
    assert!(check.explanation.en.contains("of the web into compression") && check.explanation.de.contains("des Stegs"), "{:?}", check.explanation);
}

/// 🧵️ Over a support the least reinforcement uses the bar stress the crack width allows, not the yield strength: thicker bars and narrower cracks need more. A simply supported beam keeps the yield strength.
#[test]
fn the_least_bars_over_a_support_follow_the_crack_width() {
    use semio_s_artifact_norm_en1994_checks::catalogue::crack_width::cracking_stress_pa;
    for (phi, width, expected) in [(0.012, 3e-4, 280e6), (0.014, 3e-4, 260e6), (0.016, 4e-4, 280e6), (0.004, 3e-4, 450e6), (0.128, 3e-4, 80e6), (0.012, 5e-5, 120e6)] {
        assert!((cracking_stress_pa(phi, width, 2.9e6) - expected).abs() < 1.0, "{phi} {width} {}", cracking_stress_pa(phi, width, 2.9e6));
    }
    let mut document = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let stated = |document: &En1994Snapshot| row(document, "en1994.7.4.crack.beam-B1").explanation.en;
    assert!(stated(&document).contains("at 500 MPa"), "{}", stated(&document));
    document.beams[0].support = semio_s_artifact_norm_en1994_model::SupportCondition::Continuous2Span;
    assert!(!stated(&document).contains("at 500 MPa"), "{}", stated(&document));
}

/// 🔩️ Studs counted as welded through the sheeting say so where holes would give less; without sheeting nothing is said.
#[test]
fn the_assumed_fixing_of_the_studs_is_named() {
    let mut document = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let named = |document: &En1994Snapshot| {
        let check = row(document, "en1994.6.6.1.2.etamin.beam-B1");
        (check.explanation.en.contains("welded through the sheeting"), check.explanation.de.contains("durch das Blech geschweißt"))
    };
    assert_eq!(named(&document), (true, true));
    document.beams[0].sheeting.height_m = 0.0;
    assert_eq!(named(&document), (false, false));
}

/// 🏗️ Without props the shear force of casting counts where it is larger than that of the finished floor.
#[test]
fn the_shear_check_sees_the_casting_stage() {
    let mut document = En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    document.beams[0].construction = semio_s_artifact_norm_en1994_model::ConstructionMethod::Unpropped;
    document.beams[0].actions.iter_mut().filter(|action| action.id == "Q-constr").for_each(|action| action.q_area_pa = 60e3);
    let check = row(&document, "en1994.6.2.2.vpl.beam-B1");
    assert!(check.explanation.en.contains("construction") && check.utilization > 0.3, "{} {}", check.utilization, check.explanation.en);
}

/// 🔩️ A flange that carries studs has at best the fatigue detail of a welded stud, whatever detail is chosen; a worse choice stays.
#[test]
fn studs_cap_the_fatigue_detail_of_the_flange() {
    use semio_s_artifact_norm_en1994_checks::part_2::detail_beside_studs;
    use semio_s_artifact_norm_en1994_model::FatigueDetail;
    assert_eq!(detail_beside_studs(FatigueDetail::Reinforcement, true), FatigueDetail::StudWelded);
    assert_eq!(detail_beside_studs(FatigueDetail::Reinforcement, false), FatigueDetail::Reinforcement);
    assert_eq!(detail_beside_studs(FatigueDetail::FlangeButtWeld, true), FatigueDetail::FlangeButtWeld);
    let mut girder = En1994Snapshot::bridge_girder();
    let of = |girder: &En1994Snapshot| row(girder, "en1994.2.6.8.2.delta-sigma.beam-B1").utilization;
    let welded = of(&girder);
    girder.fatigue_detail = FatigueDetail::Reinforcement;
    assert_eq!(of(&girder), welded);
}
