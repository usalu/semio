use super::*;
use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::patch_mesh_size::PatchMeshSize;
use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::set_analysis_settings::SetAnalysisSettings;
use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::set_mesh_settings::SetMeshSettings;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::defaults;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemMeshSize;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemSolver;
use semio_s_fem_app_surface::fem_mesh_labels;
use semio_s_fem_app_surface::mesh_panel_spec as spec;
use semio_s_fem_app_surface::SingularityKindView;
use semio_s_fem_app_surface::SingularityView;
use semio_ui_locale::Locale;

/// 🌲️ A snapshot holding the UI value arena its panel tree is built in, retiring itself when the law ends.
struct Boot(Option<Fem3dSnapshot>, semio_plugin::artifact_app_laws::FixtureUiArena);

impl Boot {
    fn new(snapshot: Fem3dSnapshot) -> Self {
        Self(Some(snapshot), semio_plugin::artifact_app_laws::FixtureUiArena::admit())
    }
}

impl std::ops::Deref for Boot {
    type Target = Fem3dSnapshot;
    fn deref(&self) -> &Self::Target { self.0.as_ref().expect("snapshot is live") }
}

impl Drop for Boot {
    fn drop(&mut self) {
        let Some(value) = self.0.take() else { return };
        if std::thread::panicking() { std::mem::forget(value); return; }
        let mut fixture = semio_plugin::artifact_app_laws::OriginalWorkFixture::new();
        fixture.retire_owned(value, semio_plugin::artifact_app_laws::OriginalWorkFixture::stock());
        fixture.finish();
    }
}

fn labels() -> &'static FemMeshLabels {
    fem_mesh_labels(Locale::En)
}

fn base() -> Fem3dSnapshot {
    semio_s_artifact_fem_3d_model::standards::v1::subsets::any::io::text::snapshot::fem3d_demo_snapshot().expect("demo snapshot")
}

fn with_mesh(edit: impl FnOnce(&mut FemMeshSettings)) -> Fem3dSnapshot {
    let mut snapshot = base();
    let mut mesh = snapshot.mesh.clone().unwrap_or_default();
    edit(&mut mesh);
    snapshot.mesh = Some(mesh);
    snapshot
}

fn json_of(snapshot: Fem3dSnapshot, reports: Vec<MeshReportView>, labels: &FemMeshLabels) -> String {
    let doc = Boot::new(snapshot);
    let node = render(&doc, reports, labels, &semio_plugin::TreeWindows::for_body(&semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native), BODY_KEY)).expect("mesh panel admission");
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("fixture projection")
}

fn json(snapshot: Fem3dSnapshot) -> String {
    json_of(snapshot, Vec::new(), labels())
}

fn size(id: &str, target: FemMeshTarget) -> FemMeshSize {
    FemMeshSize { id: id.into(), target: Box::new(target), size: 0.2, radius: Some(1.0) }
}

fn sized() -> Fem3dSnapshot {
    with_mesh(|mesh| {
        mesh.sizes = vec![
            size("n1", FemMeshTarget::Node { id: "a".into() }),
            size("e1", FemMeshTarget::Element { id: "b".into() }),
            size("r1", FemMeshTarget::Solid { id: "c".into() }),
            size("p1", FemMeshTarget::Point { at: [1.5, 2.5, 0.5] }),
        ];
    })
}

fn report(owner: &str, truncated: bool) -> MeshReportView {
    let mut histogram = vec![0; 18];
    histogram[5] = 31;
    histogram[6] = 12;
    MeshReportView {
        owner_id: owner.into(),
        elements: 43,
        nodes: 30,
        min_angle_deg: 27.5,
        max_angle_deg: 110.0,
        max_aspect_ratio: 1.75,
        min_edge: 0.05,
        max_edge: 0.4,
        angle_histogram: histogram,
        bucket_deg: 10.0,
        singularities: vec![SingularityView { at: [1.0, 2.0], kind: SingularityKindView::ReentrantCorner { angle_deg: 270.0 }, size: 0.04 }, SingularityView { at: [0.0, 0.0], kind: SingularityKindView::PointLoad, size: 0.05 }, SingularityView { at: [3.0, 0.0], kind: SingularityKindView::PointSupport, size: 0.05 }],
        truncated,
        error_estimate: Some(4.5),
    }
}

/// 🔗️ The bindings of the control `id` name: the segment of the projected tree from the `bindings` list that precedes the id.
fn binding_of<'a>(json: &'a str, id: &str) -> &'a str {
    let at = json.find(&format!("\"{id}\"")).unwrap_or_else(|| panic!("missing control {id}: {json}"));
    let before = &json[..at];
    &before[before.rfind("\"bindings\":[").unwrap_or_else(|| panic!("{id} has no bindings: {before}"))..]
}

fn assert_bound(json: &str, id: &str, action: &str, field: &str) {
    let node = binding_of(json, id);
    assert!(node.contains(&format!("\"{action}\"")), "{id} does not dispatch {action}: {node}");
    assert!(node.contains(&format!("\"{field}\"")), "{id} does not name the field {field}: {node}");
}

const SETTING_ROWS: [(&str, &str); 19] = [
    ("order", "order"),
    ("size", "size"),
    ("min-size", "minSize"),
    ("max-size", "maxSize"),
    ("growth-rate", "growthRate"),
    ("min-angle", "minAngle"),
    ("max-elements", "maxElements"),
    ("smoothing", "smoothingIterations"),
    ("singularity-mode", "singularities.mode"),
    ("corner-angle", "singularities.cornerAngle"),
    ("size-ratio", "singularities.sizeRatio"),
    ("singularity-radius", "singularities.radius"),
    ("point-loads", "singularities.pointLoads"),
    ("point-supports", "singularities.pointSupports"),
    ("adaptive-enabled", "adaptive.enabled"),
    ("target-error", "adaptive.targetError"),
    ("adaptive-iterations", "adaptive.maxIterations"),
    ("singular-reach", "adaptive.singularReach"),
    ("pass-growth", "adaptive.passGrowth"),
];

/// 🕸️ LAW: every meshing, singularity and adaptive setting has a panel row bound to `setMeshSettings` with the field it owns.
#[semio_framework_async_macros::async_test]
async fn the_mesh_panel_binds_every_setting_to_set_mesh_settings() {
    let json = json(base());
    for (row, field) in SETTING_ROWS {
        assert_bound(&json, &format!("{ROOT}.{row}.control"), MESH_ACTION, field);
    }
    for section in ["settings", "singularities", "adaptive", "sizes", "quality"] {
        assert!(json.contains(&format!("{ROOT}.{section}")), "missing section {section}: {json}");
    }
}

/// 📐️ LAW: a number row shows its schema range and default, and a text input commits on blur, so the typed value is never dropped.
#[semio_framework_async_macros::async_test]
async fn every_number_row_shows_its_schema_range_and_default() {
    let json = json(base());
    for (text, why) in [("Range [0, 33]. Default 25.", "min angle"), ("Range (180, 360). Default 200.", "corner angle"), ("Range (0, 1]. Default 0.2.", "size ratio"), ("Range [1, \u{221e}). Default 1.3.", "growth rate"), ("Range [1, \u{221e}). Default 50000.", "element budget"), ("Range [1, 10]. Default 3.", "adaptive iterations"), ("Range (0, 100). Default 5.", "target error"), ("Range (0, \u{221e}). Default Automatic.", "global size"), ("Range [0.5, 10]. Default 2.", "singularity reach"), ("Range [1, 64]. Default 4.", "pass growth")] {
        assert!(json.contains(text), "{why}: {text} missing: {json}");
    }
    for (row, _) in SETTING_ROWS.iter().filter(|(row, _)| !["order", "singularity-mode", "point-loads", "point-supports", "adaptive-enabled"].contains(row)) {
        let node = binding_of(&json, &format!("{ROOT}.{row}.control"));
        assert!(node.contains("\"trigger\":\"commit\""), "{row} is not bound on commit: {node}");
    }
}

/// 🧊️ LAW: the 3D order row offers both orders, the linear Tet4 and the quadratic Tet10.
#[semio_framework_async_macros::async_test]
async fn the_order_row_offers_linear_and_quadratic() {
    let json = json(base());
    assert!(json.contains(labels().order_linear.as_str()) && json.contains(labels().order_quadratic.as_str()), "{json}");
}

/// 🛡️ LAW: a stored value outside its range is flagged on its own row, and a settings record the schema refuses is flagged at the top.
#[semio_framework_async_macros::async_test]
async fn validation_feedback_marks_the_row_and_the_whole_record() {
    assert!(!json(base()).contains(labels().invalid_value.as_str()), "a default record shows no error");
    let angle = json(with_mesh(|mesh| mesh.min_angle = 40.0));
    assert!(angle.contains(&format!("{} [0, 33]", labels().invalid_value.as_str())), "{angle}");
    let record = json(with_mesh(|mesh| {
        mesh.min_size = 1.0;
        mesh.max_size = 0.5;
    }));
    assert!(record.contains(&format!("{ROOT}.violation")) && record.contains("must not undercut the minimum"), "{record}");
    assert!(!json(base()).contains(&format!("{ROOT}.violation")));
}

/// 📏️ LAW: every local size is an editable, removable entry: its kind, target, size and radius bind `patchMeshSize`, its remove button binds `removeMeshSize`.
#[semio_framework_async_macros::async_test]
async fn every_mesh_size_entry_is_editable_and_removable() {
    let rendered = json(sized());
    for id in ["n1", "e1", "r1", "p1"] {
        for (suffix, field) in [("kind", "targetKind"), ("size", "size"), ("radius", "radius")] {
            assert_bound(&rendered, &format!("{ROOT}.size.{id}.{suffix}.control"), PATCH_SIZE_ACTION, field);
        }
        let remove = binding_of(&rendered, &format!("{ROOT}.size.{id}.remove"));
        assert!(remove.contains(REMOVE_SIZE_ACTION) && remove.contains(&format!("\"{id}\"")), "{id}: {remove}");
    }
    for id in ["n1", "e1", "r1"] {
        assert_bound(&rendered, &format!("{ROOT}.size.{id}.target-id.control"), PATCH_SIZE_ACTION, "targetId");
    }
    assert_bound(&rendered, &format!("{ROOT}.size.p1.x.control"), PATCH_SIZE_ACTION, "x");
    assert_bound(&rendered, &format!("{ROOT}.size.p1.y.control"), PATCH_SIZE_ACTION, "y");
    assert_bound(&rendered, &format!("{ROOT}.size.p1.z.control"), PATCH_SIZE_ACTION, "z");
    assert!(!rendered.contains(&format!("{ROOT}.sizes.empty")));
    assert!(json(with_mesh(|mesh| mesh.sizes.clear())).contains(&format!("{ROOT}.sizes.empty")), "an empty list says so");
}

/// ➕️ LAW: one add button per target kind binds `addMeshSize` with the kind, a seed target and the inherited size; a kind with nothing to attach to is disabled and says why.
#[semio_framework_async_macros::async_test]
async fn the_add_buttons_cover_every_target_kind() {
    let doc = Boot::new(base());
    let json = json(base());
    for kind in ["node", "element", "solid", "point"] {
        let node = binding_of(&json, &format!("{ROOT}.add.{kind}"));
        assert!(node.contains(ADD_SIZE_ACTION) && node.contains(&format!("\"{kind}\"")), "{kind}: {node}");
    }
    let node = binding_of(&json, &format!("{ROOT}.add.node"));
    assert!(node.contains(doc.nodes.iter().next().expect("the demo has a node").id.as_str()), "{node}");
    let empty = semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::empty_fem3d_snapshot();
    let json = json_of(empty, Vec::new(), labels());
    assert!(json.contains(labels().no_target.as_str()), "{json}");
    assert!(json.contains(&format!("{ROOT}.add.point")), "a point needs no target");
}

/// 📊️ LAW: the quality readout shows the counts, the angle and aspect extremes, the angle histogram, every singularity with its kind and location, and the error estimate when the session has one.
#[semio_framework_async_macros::async_test]
async fn the_quality_readout_shows_counts_extremes_histogram_and_singularities() {
    let json = json_of(base(), vec![report("r1", false)], labels());
    for text in ["43", "30", "27.500\u{b0}", "110\u{b0}", "1.750", "0.050 \u{2013} 0.400", "50\u{2013}60\u{b0}", "60\u{2013}70\u{b0}", "Re-entrant corner (270\u{b0})", "Point load", "Point support", "(1, 2)", "4.500 %", "Mesh of r1"] {
        assert!(json.contains(text), "{text} missing: {json}");
    }
    assert!(!json.contains(labels().truncated_warning.as_str()), "an intact mesh shows no truncation warning");
    assert!(json.contains(&format!("{ROOT}.report.r1.singularity.2")));
    assert!(json_of(base(), Vec::new(), labels()).contains(labels().no_report.as_str()), "no report yet says so");
}

/// ⚠️ LAW: a mesh the element budget cut short carries a visible warning in the readout.
#[semio_framework_async_macros::async_test]
async fn a_truncated_mesh_shows_a_warning() {
    let json = json_of(base(), vec![report("r1", true)], labels());
    assert!(json.contains(&format!("{ROOT}.report.r1.truncated")), "{json}");
    assert!(json.contains(labels().truncated_warning.as_str()), "{json}");
}

/// 🇩🇪️ LAW: the panel speaks German when asked, with the same rows.
#[semio_framework_async_macros::async_test]
async fn the_panel_renders_in_german_with_the_same_rows() {
    let german = fem_mesh_labels(Locale::De);
    let json = json_of(sized(), vec![report("r1", true)], german);
    for text in [german.mesh_settings.as_str(), german.element_order.as_str(), german.max_elements.as_str(), german.truncated_warning.as_str(), "Bereich [0, 33]. Standard 25."] {
        assert!(json.contains(text), "{text} missing: {json}");
    }
    assert!(!json.contains("Element Budget"));
}

fn doc_view<'a>(snapshot: &'a Fem3dSnapshot, history: &'a semio_plugin::HistoryView) -> semio_plugin::ArtifactView<'a, Fem3dSnapshot> {
    semio_plugin::ArtifactView::new(snapshot, history)
}

fn sample(spec: &spec::NumberSpec) -> String {
    spec::number_text(spec.default.unwrap_or(if spec.max.is_finite() { (spec.min + spec.max) / 2.0 } else { spec.min.max(0.0) + 1.0 }))
}

/// 🎛️ LAW: the command each row binds really accepts the field the row names, with a value of the row's own range.
#[test]
fn every_bound_field_is_accepted_by_its_command() {
    let snapshot = Boot::new(sized());
    let history = semio_plugin::HistoryView::empty();
    let doc = doc_view(&snapshot, &history);
    let config = semio_plugin::NoConfig::default();
    let cfg = semio_plugin::ConfigView { snapshot: &config, window: None };
    let value = |field: &str| match field {
        "order" => "linear".to_owned(),
        "singularities.mode" => "detect".to_owned(),
        "singularities.pointLoads" | "singularities.pointSupports" | "adaptive.enabled" => "true".to_owned(),
        other => sample(spec::MESH_NUMBER_SPECS.iter().find(|spec| spec.field == other).expect("a number row")),
    };
    for (_, field) in SETTING_ROWS {
        let payload = SetMeshSettings { field: Some(field.into()), value: Some(value(field)), ..Default::default() };
        let emit = semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::set_mesh_settings::handle(&payload, &doc, &cfg);
        assert!(emit.is_ok(), "setMeshSettings refused {field}: {:?}", emit.err());
    }
    for (field, value) in [("size", "0.3"), ("radius", "2"), ("radius", ""), ("targetKind", "point"), ("x", "4"), ("z", "1")] {
        let id = if matches!(field, "x" | "z" | "targetKind") { "p1" } else { "n1" };
        let emit = semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::patch_mesh_size::handle(&PatchMeshSize { id: id.into(), field: field.into(), value: value.into() }, &doc, &cfg);
        assert!(emit.is_ok() || field == "targetKind", "patchMeshSize refused {field}: {:?}", emit.err());
    }
}

/// 🧮️ LAW: a solver row's field is accepted by `setAnalysisSettings`.
#[test]
fn every_solver_field_is_accepted_by_set_analysis_settings() {
    let snapshot = Boot::new(base());
    let history = semio_plugin::HistoryView::empty();
    let doc = doc_view(&snapshot, &history);
    let config = semio_plugin::NoConfig::default();
    let cfg = semio_plugin::ConfigView { snapshot: &config, window: None };
    for (field, value) in [("solver", "iterative".to_owned()), ("preconditioner", "jacobi".to_owned())].into_iter().chain(spec::SOLVER_NUMBER_SPECS.iter().map(|spec| (spec.field, sample(spec)))) {
        let payload = SetAnalysisSettings { field: Some(field.into()), value: Some(value), ..Default::default() };
        let emit = semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::set_analysis_settings::handle(&payload, &doc, &cfg);
        assert!(emit.is_ok(), "setAnalysisSettings refused {field}: {:?}", emit.err());
    }
}

fn mesh_with(field: &str, value: f64) -> FemMeshSettings {
    let mut mesh = FemMeshSettings { min_size: 1.0e-12, ..FemMeshSettings::default() };
    match field {
        "size" => mesh.size = Some(value),
        "minSize" => mesh.min_size = value,
        "maxSize" => mesh.max_size = value,
        "growthRate" => mesh.growth_rate = value,
        "minAngle" => mesh.min_angle = value,
        "maxElements" => mesh.max_elements = value as usize,
        "smoothingIterations" => mesh.smoothing_iterations = value as u32,
        "singularities.cornerAngle" => mesh.singularities.corner_angle = value,
        "singularities.sizeRatio" => mesh.singularities.size_ratio = value,
        "singularities.radius" => mesh.singularities.radius = Some(value),
        "adaptive.targetError" => mesh.adaptive.target_error = value,
        "adaptive.maxIterations" => mesh.adaptive.max_iterations = value as u32,
        "adaptive.singularReach" => mesh.adaptive.singular_reach = value,
        "adaptive.passGrowth" => mesh.adaptive.pass_growth = value,
        other => panic!("{other} is not a mesh number row"),
    }
    mesh
}

fn solver_with(field: &str, value: f64) -> FemAnalysisSettings {
    let mut analysis = FemAnalysisSettings::default();
    match field {
        "tolerance" => analysis.tolerance = Some(value),
        "maxIterations" => analysis.max_iterations = Some(value as usize),
        "residualLimit" => analysis.residual_limit = Some(value),
        "eigenTolerance" => analysis.eigen_tolerance = Some(value),
        "eigenMaxIterations" => analysis.eigen_max_iterations = Some(value as usize),
        other => panic!("{other} is not a solver number row"),
    }
    analysis
}

fn probes(spec: &spec::NumberSpec) -> Vec<f64> {
    let inside = if spec.max.is_finite() { (spec.min + spec.max) / 2.0 } else { spec.min + 1.0 };
    let inside = if spec.whole { inside.floor() } else { inside };
    let mut values = vec![spec.min, inside, spec.min - 1.0, spec.min + if spec.whole { 1.0 } else { 1.0e-6 }];
    if spec.max.is_finite() {
        values.extend([spec.max, spec.max + 1.0, spec.max - if spec.whole { 1.0 } else { 1.0e-6 }]);
    }
    values.into_iter().filter(|value| !spec.whole || *value >= 0.0).collect()
}

/// 🛡️ LAW (schema cross-check): the panel's range table admits a value exactly when the schema's own `violation()` does, at both bounds and on both sides of them.
#[test]
fn the_range_table_agrees_with_the_schema_violation_everywhere() {
    for spec in spec::MESH_NUMBER_SPECS {
        for value in probes(&spec) {
            let schema = mesh_with(spec.field, value).violation().is_none();
            assert_eq!(spec.admits(value), schema, "{} = {value}: the table and the schema disagree", spec.field);
        }
    }
    for spec in spec::SOLVER_NUMBER_SPECS {
        for value in probes(&spec) {
            let schema = solver_with(spec.field, value).violation().is_none();
            assert_eq!(spec.admits(value), schema, "{} = {value}: the table and the schema disagree", spec.field);
        }
    }
}

/// 🏷️ LAW (schema cross-check): every default the table shows is the schema default.
#[test]
fn the_table_defaults_are_the_schema_defaults() {
    let mesh = FemMeshSettings::default();
    let expected = [(spec::MIN_SIZE, mesh.min_size), (spec::MAX_SIZE, mesh.max_size), (spec::GROWTH_RATE, mesh.growth_rate), (spec::MIN_ANGLE, mesh.min_angle), (spec::MAX_ELEMENTS, mesh.max_elements as f64), (spec::SMOOTHING_ITERATIONS, f64::from(mesh.smoothing_iterations)), (spec::CORNER_ANGLE, mesh.singularities.corner_angle), (spec::SIZE_RATIO, mesh.singularities.size_ratio), (spec::TARGET_ERROR, mesh.adaptive.target_error), (spec::ADAPTIVE_ITERATIONS, f64::from(mesh.adaptive.max_iterations)), (spec::TOLERANCE, defaults::tolerance()), (spec::SOLVER_ITERATIONS, defaults::max_iterations() as f64), (spec::RESIDUAL_LIMIT, defaults::residual_limit()), (spec::EIGEN_TOLERANCE, defaults::eigen_tolerance()), (spec::EIGEN_ITERATIONS, defaults::eigen_max_iterations() as f64), (spec::SINGULAR_REACH, mesh.adaptive.singular_reach), (spec::PASS_GROWTH, mesh.adaptive.pass_growth)];
    for (spec, schema) in expected {
        assert_eq!(spec.default, Some(schema), "{}", spec.field);
    }
    assert_eq!((spec::GLOBAL_SIZE.default, spec::SINGULARITY_RADIUS.default), (None, None));
    assert_eq!(settings_view(&mesh).order, spec::ORDER_KEYS[0]);
    assert_eq!(settings_view(&mesh).singularity_mode, spec::SINGULARITY_MODE_KEYS[2]);
    assert_eq!(solver_view(&FemAnalysisSettings::default()).solver, spec::SOLVER_KEYS[0]);
    assert_eq!(solver_view(&FemAnalysisSettings::default()).preconditioner, spec::PRECONDITIONER_KEYS[1]);
    assert_eq!(solver_view(&FemAnalysisSettings::default()).formulation, None);
    assert!(FemSolver::ALL.iter().map(|solver| solver.key()).eq(spec::SOLVER_KEYS));
}

fn history() -> semio_s_fem_app_surface::AdaptiveHistoryView {
    use semio_s_fem_app_surface::{AdaptiveIteration, AdaptiveStop};
    let passes = [(60, 40.72, 0.37), (417, 19.64, 0.37), (1284, 11.83, 0.37)];
    let history: Vec<AdaptiveIteration> = passes.iter().enumerate().map(|(iteration, (element_count, relative_percent, energy))| AdaptiveIteration { iteration, element_count: *element_count, relative_percent: *relative_percent, energy: *energy, new_points: 0 }).collect();
    semio_s_fem_app_surface::AdaptiveHistoryView::new(&history, 12.0, 8, Some(AdaptiveStop::Converged))
}

fn json_with_history(snapshot: Fem3dSnapshot, reports: Vec<MeshReportView>, adaptive: Option<semio_s_fem_app_surface::AdaptiveHistoryView>, labels: &FemMeshLabels) -> String {
    let doc = Boot::new(snapshot);
    let node = render_with_adaptive(&doc, reports, adaptive, labels, &semio_plugin::TreeWindows::for_body(&semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native), BODY_KEY)).expect("mesh panel admission");
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("fixture projection")
}

/// 🪜️ LAW: the readout shows the error history of the adaptive loop, one row per finished pass with its mesh size and error, the target and why the loop ended, in both languages, and fills the ZZ row of every report with the last pass; a loop still running says so, and without a history the section is absent.
#[semio_framework_async_macros::async_test]
async fn the_quality_readout_shows_the_adaptive_error_history_and_the_stop_reason() {
    let json = json_with_history(base(), vec![report("r1", false)], Some(history()), labels());
    for text in ["Adaptive Passes", "Target Error", "12 %", "Pass 0/8", "Pass 2/8", "417 elements, error: 19.640 %", "1284 elements, error: 11.830 %", "Target error reached", "11.830 %"] {
        assert!(json.contains(text), "{text} missing: {json}");
    }
    for pass in 0..3 {
        assert!(json.contains(&format!("{ROOT}.adaptive-history.pass.{pass}")));
    }
    let german = fem_mesh_labels(Locale::De);
    let json = json_with_history(base(), vec![report("r1", false)], Some(history()), german);
    for text in ["Adaptive Durchl\u{e4}ufe", "Zielfehler", "Durchlauf 1/8", "417 Elemente, Fehler: 19.640 %", "Zielfehler erreicht", "Beendet, weil"] {
        assert!(json.contains(text), "{text} missing: {json}");
    }
    let mut running = history();
    running.stop = None;
    assert!(json_with_history(base(), Vec::new(), Some(running), labels()).contains(labels().adaptive_running.as_str()));
    let mut capped = history();
    capped.stop = Some(semio_s_fem_app_surface::AdaptiveStopView::MaxElements);
    assert!(json_with_history(base(), Vec::new(), Some(capped), labels()).contains("Element budget reached"));
    assert!(!json_of(base(), vec![report("r1", false)], labels()).contains(&format!("{ROOT}.adaptive-history")), "no loop, no history section");
}

