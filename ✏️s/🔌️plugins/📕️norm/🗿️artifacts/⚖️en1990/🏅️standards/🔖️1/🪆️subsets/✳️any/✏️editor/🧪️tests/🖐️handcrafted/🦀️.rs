use crate::handcrafted::{self, Cx, BODY_ACTIONS, BODY_FATIGUE, BODY_MATRIX, BODY_RELIABILITY};
use semio_plugin::TreeWindows;
use semio_s_artifact_norm_en1990_model::En1990Snapshot;
use semio_s_plugin_norm_app_surface::ModeSummary;
use semio_s_plugin_norm_compliance::AnnexChoice;
use semio_ui_locale::Locale;

const FIXTURE: &str = include_str!("🔣️.json");

fn expected() -> (Vec<ModeSummary>, serde_json::Value) {
    let value: serde_json::Value = serde_json::from_str(FIXTURE).expect("fixture is json");
    let text = |item: &serde_json::Value| item.as_str().map(str::to_owned).unwrap_or_default();
    let list = |item: &serde_json::Value| item.as_array().map(|items| items.iter().map(text).collect::<Vec<_>>()).unwrap_or_default();
    let modes = value["modes"].as_array().expect("modes").iter().map(|mode| ModeSummary { id: text(&mode["id"]), windows: list(&mode["windows"]), signature: list(&mode["signature"]) }).collect();
    (modes, value)
}

fn render(body: &str, controller: Option<&'static str>, locale: Locale) -> String {
    let _arena = semio_s_plugin_norm_app_surface::law_ui_arena();
    let document = En1990Snapshot::example(AnnexChoice::De);
    let report = semio_s_artifact_norm_en1990_inferences::live::responsive(&document, semio_s_plugin_norm_app_surface::PAINT_BUDGET, &live()).0;
    let view = semio_plugin::ViewModel::new(locale, semio_ui_locale::Terminology::Native);
    let node = handcrafted::render(body, &Cx { controller, locale }, &document, &report, &TreeWindows::for_body(&view, body)).expect("signature window renders");
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("project the signature window")
}

#[test]
fn the_workspace_agrees_with_the_language_agnostic_fixture() {
    let (modes, _) = expected();
    assert_eq!(handcrafted::workspace(false).disagreement(&modes), None);
}

#[test]
fn the_app_declares_the_fixture_modes_windows_and_bodies() {
    let (modes, value) = expected();
    let app = crate::create_en1990_app();
    assert_eq!(app.modes.iter().map(|mode| mode.id.as_str()).collect::<Vec<_>>(), modes.iter().map(|mode| mode.id.as_str()).collect::<Vec<_>>());
    assert_eq!(app.default_mode_id, modes[0].id);
    for mode in &modes {
        for window in &mode.windows {
            let id = semio_s_plugin_norm_app_surface::visual_window_id("en1990", window);
            assert!(app.window_kinds.iter().any(|kind| kind.id == id), "window kind {id} of mode {} is declared", mode.id);
        }
    }
    for (role, body) in value["signatureBodies"].as_object().expect("bodies") {
        let id = semio_s_plugin_norm_app_surface::visual_window_id("en1990", role);
        assert_eq!(app.window_kinds.iter().find(|kind| kind.id == id).map(|kind| kind.body_key.as_str()), body.as_str());
    }
}

#[test]
fn every_signature_window_speaks_the_norm_in_english_and_german() {
    for (body, en, de) in [
        (BODY_ACTIONS, "Permanent actions", "Ständige Einwirkungen"),
        (BODY_MATRIX, "Combination", "Kombination"),
        (BODY_RELIABILITY, "Consequence class CC", "Schadensfolgeklasse CC"),
        (BODY_FATIGUE, "spectrum", "Kollektiv"),
    ] {
        assert!(render(body, Some(crate::CONTROLLER_ID), Locale::En).contains(en), "{body} en");
        assert!(render(body, Some(crate::CONTROLLER_ID), Locale::De).contains(de), "{body} de");
    }
}

#[test]
fn the_editing_windows_commit_through_the_event_sourced_commands_and_the_read_only_ones_do_not() {
    for (body, command, path) in [(BODY_RELIABILITY, "setField", "consequenceClass"), (BODY_RELIABILITY, "setField", "reliabilityClass"), (BODY_MATRIX, "insertItem", "factorOverrides"), (BODY_ACTIONS, "setField", "permanents[id="), (BODY_FATIGUE, "insertItem", "fatigueSpectra")] {
        let editing = render(body, Some(crate::CONTROLLER_ID), Locale::En);
        assert!(editing.contains(command) && editing.contains(path), "{body} {command} {path}");
        let reading = render(body, None, Locale::En);
        assert!(!reading.contains("setField") && !reading.contains("insertItem") && !reading.contains("removeItem"), "{body} reads only");
    }
}

#[test]
fn the_reliability_target_and_verdict_follow_annex_b() {
    use crate::handcrafted::reliability_panel::{target_beta, verdict};
    use semio_s_plugin_norm_compliance::CheckStatus;
    assert_eq!(target_beta(2, 50.0).map(|beta| (beta * 10.0).round() / 10.0), Some(3.8));
    assert_eq!(target_beta(4, 50.0), None);
    for annex in [AnnexChoice::En, AnnexChoice::De] {
        for (beta, period, status) in [(4.0, 50.0, CheckStatus::UnverifiedBasis), (3.0, 50.0, CheckStatus::Fail), (4.0, 0.0, CheckStatus::UnverifiedBasis)] {
            let document = En1990Snapshot { beta_computed: beta, reference_period_years: period, ..En1990Snapshot::example(annex) };
            assert_eq!(verdict(&document), status, "beta {beta} over {period} a");
            let report = semio_s_artifact_norm_en1990_inferences::evaluate(&document);
            assert_eq!(report.checks.iter().find(|check| check.id == "en1990.annex-c.beta").expect("beta check").status, status);
        }
    }
}

#[test]
fn the_app_definition_and_the_shell_hook_agree_with_the_workspace() {
    let app = crate::create_en1990_app();
    assert_eq!(handcrafted::workspace(false).app_disagreement(false, &app.default_mode_id, app.modes.iter(), &app.named_layouts), None);
}

/// 🪟️ The request of the window of the running test: its owner is the test thread, so tests running in parallel never share a retained evaluation.
fn live() -> semio_s_plugin_norm_compliance::LiveRequest {
    semio_s_plugin_norm_compliance::LiveRequest::of_thread(semio_s_plugin_norm_compliance::incremental_evaluation::CancelToken::never())
}

#[test]
fn the_office_combination_matrix_fits_the_retained_surface_budget() {
    let (_, fixture) = expected();
    let document = semio_s_artifact_norm_en1990_examples::high_consequence_office::reference_snapshot();
    assert_eq!(document.project_id, fixture["matrixBudget"]["example"].as_str().unwrap());
    for locale in [Locale::En, Locale::De] {
        for controller in [Some(crate::CONTROLLER_ID), None] {
            let _arena = semio_s_plugin_norm_app_surface::law_ui_arena();
            let report = semio_s_artifact_norm_en1990_inferences::live::responsive(&document, semio_s_plugin_norm_app_surface::PAINT_BUDGET, &live()).0;
            let view = semio_plugin::ViewModel::new(locale, semio_ui_locale::Terminology::Native);
            let node = handcrafted::render(BODY_MATRIX, &Cx { controller, locale }, &document, &report, &TreeWindows::for_body(&view, BODY_MATRIX)).expect("matrix renders");
            let text = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("matrix projection");
            let tree: serde_json::Value = serde_json::from_str(&text).expect("matrix JSON");
            fn count(node: &serde_json::Value) -> usize { 1 + node["children"].as_array().unwrap().iter().map(count).sum::<usize>() }
            let count = count(&tree);
            assert!(count <= fixture["matrixBudget"]["maximumNodes"].as_u64().unwrap() as usize, "{locale:?} controller={controller:?}: {count} nodes");
            fn find_tree(node: &serde_json::Value) -> Option<&serde_json::Value> {
                if node["component"]["type"] == "tree" { return Some(node); }
                node["children"].as_array()?.iter().find_map(find_tree)
            }
            let sections = find_tree(&tree).expect("matrix tree")["children"].as_array().unwrap();
            assert!(sections.iter().all(|section| section["component"]["type"] == "treeSection"));
            let rows: Vec<_> = sections.iter().flat_map(|section| section["children"].as_array().unwrap()).collect();
            assert!(!rows.is_empty() && rows.iter().all(|row| row["component"]["type"] == "treeItem"), "the host renders section children as rows");
            for action in fixture["matrixBudget"]["actions"].as_array().unwrap() { assert!(text.contains(action.as_str().unwrap())); }
            if controller.is_some() { assert!(text.contains("insertItem") && text.contains("factorOverrides")); }
        }
    }
}

#[test]
fn the_matrix_windows_late_action_factors_within_the_same_budget() {
    let (_, fixture) = expected();
    let mut document = semio_s_artifact_norm_en1990_examples::high_consequence_office::reference_snapshot();
    let extra = fixture["matrixBudget"]["additionalVariables"].as_u64().unwrap() as usize;
    for index in 0..extra {
        let mut action = document.variables[0].clone();
        action.id = format!("Q-stress-{index}");
        document.variables.push(action);
    }
    let offset = 2 + (document.variables.len() - 1) * 8;
    let _arena = semio_s_plugin_norm_app_surface::law_ui_arena();
    let report = semio_s_artifact_norm_en1990_inferences::live::responsive(&document, semio_s_plugin_norm_app_surface::PAINT_BUDGET, &live()).0;
    let mut view = semio_plugin::ViewModel::new(Locale::En, semio_ui_locale::Terminology::Native);
    view.tree_windows.push(semio_framework::TreeWindowRequest { body_key: BODY_MATRIX.into(), node_key: "matrix.factors.rows".into(), open: Some(true), offset: offset as u32, rows: 8 });
    let node = handcrafted::render(BODY_MATRIX, &Cx { controller: Some(crate::CONTROLLER_ID), locale: Locale::En }, &document, &report, &TreeWindows::for_body(&view, BODY_MATRIX)).expect("paged matrix renders");
    let text = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("matrix projection");
    let tree: serde_json::Value = serde_json::from_str(&text).expect("matrix JSON");
    fn count(node: &serde_json::Value) -> usize { 1 + node["children"].as_array().unwrap().iter().map(count).sum::<usize>() }
    assert!(count(&tree) <= fixture["matrixBudget"]["maximumNodes"].as_u64().unwrap() as usize);
    assert!(text.contains(&format!("Q-stress-{}", extra - 1)), "the requested late action remains reachable");
    assert!(text.contains("factorOverrides") && text.contains("insertItem"));
}

#[test]
fn the_matrix_rows_follow_the_independent_row_oracle() {
    let (_, fixture) = expected();
    for case in fixture["matrixRows"].as_array().expect("matrix rows") {
        let name = case["case"].as_str().expect("case");
        let mut document = semio_s_artifact_norm_en1990_examples::high_consequence_office::reference_snapshot();
        match name {
            "override" => document.factor_overrides.push(semio_s_artifact_norm_en1990_model::FactorOverride { id: "ov-psi0-Q-office".into(), factor: semio_s_artifact_norm_en1990_model::FactorKind::Psi0, target: "Q-office".into(), value: 0.6, justification: "law".into() }),
            "refused" => {
                document.annex = AnnexChoice::De;
                document.factor_overrides.push(semio_s_artifact_norm_en1990_model::FactorOverride { id: "ov-gamma-Q-office".into(), factor: semio_s_artifact_norm_en1990_model::FactorKind::Gamma, target: "Q-office".into(), value: 1.2, justification: "law".into() });
            }
            "empty" => {
                document.permanents.clear();
                document.variables.truncate(1);
                document.variables[0].category = "unknown".into();
            }
            _ => {}
        }
        let controller = case["input"]["editing"].as_bool().expect("editing").then_some(crate::CONTROLLER_ID);
        let _arena = semio_s_plugin_norm_app_surface::law_ui_arena();
        let report = semio_s_artifact_norm_en1990_inferences::live::responsive(&document, semio_s_plugin_norm_app_surface::PAINT_BUDGET, &live()).0;
        let view = semio_plugin::ViewModel::new(Locale::En, semio_ui_locale::Terminology::Native);
        let node = handcrafted::render(BODY_MATRIX, &Cx { controller, locale: Locale::En }, &document, &report, &TreeWindows::for_body(&view, BODY_MATRIX)).expect("matrix renders");
        let text = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("matrix projection");
        let tree: serde_json::Value = serde_json::from_str(&text).expect("matrix JSON");
        let root = tree["children"].as_array().expect("parts").iter().find(|part| part["component"]["type"] == "tree").expect("matrix tree");
        let sections: Vec<_> = root["children"].as_array().expect("sections").iter().map(|section| serde_json::json!({ "id": section["key"], "rows": section["children"].as_array().expect("rows").iter().map(|row| row["key"].clone()).collect::<Vec<_>>() })).collect();
        assert_eq!(serde_json::Value::Array(sections), case["sections"], "{name}");
        assert_eq!(text.contains("project value, not used"), name == "refused", "{name}");
    }
}

/// 📏️ A document with the list lengths of a `longLists` case; the ids follow the fixture (`G-1`, `Q-1`, `A-1`, `E-1`, `M1`, `M1-1`, `X-1`).
fn long_document(input: &serde_json::Value) -> En1990Snapshot {
    use semio_s_artifact_norm_en1990_model::{AccidentalAction, FatigueSpectrum, ImportanceClass, SeismicAction};
    let count = |key: &str| input[key].as_u64().unwrap_or(0);
    let mut document = En1990Snapshot::example(AnnexChoice::De);
    let (permanent, variable, member) = (document.permanents[0].clone(), document.variables[0].clone(), document.members[0].clone());
    let grouped: Vec<u64> = input["grouped"].as_array().into_iter().flatten().filter_map(|number| number.as_u64()).collect();
    document.permanents = (1..=count("permanent")).map(|number| { let mut row = permanent.clone(); row.id = format!("G-{number}"); row }).collect();
    document.variables = (1..=count("variable")).map(|number| { let mut row = variable.clone(); row.id = format!("Q-{number}"); row.group = if grouped.contains(&number) { "gr1a".into() } else { String::new() }; row }).collect();
    document.accidentals = (1..=count("accidental")).map(|number| AccidentalAction { id: format!("A-{number}"), ad: 1.0e4 }).collect();
    document.seismics = (1..=count("seismic")).map(|number| SeismicAction { id: format!("E-{number}"), a_ek: 1.0e4, importance_class: ImportanceClass::II }).collect();
    if let Some(bins) = input["bins"].as_array() {
        let bin = |member_id: &str, id: String| FatigueSpectrum { id, member_id: member_id.to_owned(), detail_category: 71.0e6, stress_range: 80.0e6, cycles: 1.0e5 };
        document.members = (1..=bins.len()).map(|number| { let mut row = member.clone(); row.id = format!("M{number}"); row }).collect();
        document.fatigue_spectra = bins.iter().enumerate().flat_map(|(index, count)| (1..=count.as_u64().expect("bins")).map(move |number| (index + 1, number))).map(|(member, number)| bin(&format!("M{member}"), format!("M{member}-{number}"))).chain((1..=count("orphans")).map(|number| bin("gone", format!("X-{number}")))).collect();
    }
    document
}

fn tree_of(body: &str, controller: Option<&'static str>, locale: Locale, document: &En1990Snapshot, report: &semio_s_plugin_norm_compliance::CheckReport, requests: Vec<semio_framework::TreeWindowRequest>) -> serde_json::Value {
    let _arena = semio_s_plugin_norm_app_surface::law_ui_arena();
    let mut view = semio_plugin::ViewModel::new(locale, semio_ui_locale::Terminology::Native);
    view.tree_windows.extend(requests);
    let node = handcrafted::render(body, &Cx { controller, locale }, document, report, &TreeWindows::for_body(&view, body)).expect("long window renders");
    serde_json::from_str(&semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("long window projects")).expect("window JSON")
}

fn nodes(node: &serde_json::Value) -> usize {
    1 + node["children"].as_array().expect("children").iter().map(nodes).sum::<usize>()
}

/// 📜️ No list of the actions and fatigue windows ends early: scrolled section by section, every row of the independent row oracle appears in its order, and no step exceeds the node budget of one window.
#[test]
fn long_lists_reach_every_row_the_independent_oracle_names() {
    const STEP: usize = 6;
    let (_, fixture) = expected();
    let maximum = fixture["matrixBudget"]["maximumNodes"].as_u64().expect("nodes") as usize;
    for case in fixture["longLists"].as_array().expect("long lists") {
        let name = case["case"].as_str().expect("case");
        let body = fixture["signatureBodies"][case["input"]["window"].as_str().expect("window")].as_str().expect("body");
        let controller = case["input"]["editing"].as_bool().expect("editing").then_some(crate::CONTROLLER_ID);
        let document = long_document(&case["input"]);
        let report = semio_s_artifact_norm_en1990_inferences::evaluate(&document);
        assert!(nodes(&tree_of(body, controller, Locale::De, &document, &report, Vec::new())) <= maximum, "{name}: first paint");
        let sections = case["sections"].as_array().expect("sections");
        for section in sections {
            let (id, rows) = (section["id"].as_str().expect("id"), section["rows"].as_array().expect("rows"));
            let mut seen: Vec<serde_json::Value> = Vec::new();
            let (mut offset, mut step) = (0, STEP);
            while offset < rows.len() {
                let requests = sections.iter().map(|other| {
                    let open = other["id"] == section["id"];
                    semio_framework::TreeWindowRequest { body_key: body.into(), node_key: other["id"].as_str().expect("id").into(), open: Some(open), offset: if open { offset as u32 } else { 0 }, rows: if open { step as u32 } else { 0 } }
                }).collect();
                let tree = tree_of(body, controller, Locale::En, &document, &report, requests);
                assert!(nodes(&tree) <= maximum, "{name} {id} at {offset}");
                let root = tree["children"].as_array().expect("parts").iter().find(|part| part["component"]["type"] == "tree").expect("tree");
                let shown = root["children"].as_array().expect("sections").iter().find(|found| found["key"] == section["id"]).expect("section");
                let shown = shown["children"].as_array().expect("rows");
                let next = offset.min(rows.len().saturating_sub(step)) + shown.len();
                assert!(!shown.is_empty() && (next > offset || shown.len() < step), "{name} {id} stops at {offset}");
                (offset, step) = (offset.max(next), step.min(shown.len()));
                for row in shown {
                    if !seen.contains(&row["key"]) { seen.push(row["key"].clone()); }
                }
            }
            assert_eq!(&seen, rows, "{name} {id}");
        }
    }
}

/// 🗣️ The text alternative counts the whole document in both languages and names bins without a member; a member without bins is never called safe, and a hundred members still fit one label.
#[test]
fn long_lists_are_counted_in_words() {
    let (_, fixture) = expected();
    let input = |name: &str| fixture["longLists"].as_array().expect("long lists").iter().find(|case| case["case"] == name).expect("case")["input"].clone();
    let actions = long_document(&input("actions reading"));
    let report_of = semio_s_artifact_norm_en1990_inferences::evaluate;
    let report = report_of(&actions);
    for (locale, text) in [(Locale::En, "16 permanent, 12 variable, 15 accidental and 10 seismic actions"), (Locale::De, "16 ständige, 12 veränderliche, 15 außergewöhnliche und 10 Erdbebeneinwirkungen")] {
        assert!(tree_of(BODY_ACTIONS, None, locale, &actions, &report, Vec::new()).to_string().contains(text), "{text}");
    }
    let mut fatigue = long_document(&input("fatigue reading"));
    let report = report_of(&fatigue);
    for (locale, texts) in [(Locale::En, ["Spectrum bins: 14, members with bins: 5", "Bins without a member: 1."]), (Locale::De, ["Kollektivklassen: 14, Bauteile mit Klassen: 5", "Klassen ohne Bauteil: 1."])] {
        let tree = tree_of(BODY_FATIGUE, None, locale, &fatigue, &report, Vec::new()).to_string();
        for text in texts { assert!(tree.contains(text), "{text}"); }
    }
    fatigue.fatigue_spectra.clear();
    let empty = tree_of(BODY_FATIGUE, None, Locale::De, &fatigue, &report_of(&fatigue), Vec::new()).to_string();
    assert!(empty.contains("keine Kollektivklassen") && !empty.contains("erfüllt"));
    let many = long_document(&serde_json::json!({ "bins": vec![1; 120] }));
    assert!(tree_of(BODY_FATIGUE, None, Locale::De, &many, &report_of(&many), Vec::new()).to_string().contains("Kollektivklassen: 120, Bauteile mit Klassen: 120"));
}

/// 🌉️ The showcase bridge has fatigue data on two members and so two drawings: with its real report every signature window renders inside the node budget, and the fatigue window holds both its list and its drawings.
#[test]
fn every_signature_window_of_the_showcase_bridge_renders_with_its_real_report() {
    let (_, fixture) = expected();
    let document: En1990Snapshot = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🚦️check-outcome/road-bridge-showcase-pass/🔣️.json")).expect("showcase");
    let report = semio_s_artifact_norm_en1990_inferences::evaluate(&document);
    let drawings = semio_s_plugin_norm_app_surface::pick_diagrams(&handcrafted::combination_matrix::diagram_set(&document, &report), &["fatigue:"]);
    assert_eq!(drawings.iter().map(|drawing| drawing.id.as_str()).collect::<Vec<_>>(), ["fatigue:span-1", "fatigue:span-2"]);
    for (body, controller) in [BODY_ACTIONS, BODY_MATRIX, BODY_RELIABILITY, BODY_FATIGUE].into_iter().flat_map(|body| [(body, Some(crate::CONTROLLER_ID)), (body, None)]) {
        for locale in [Locale::En, Locale::De] {
            let tree = tree_of(body, controller, locale, &document, &report, Vec::new());
            assert!(nodes(&tree) <= fixture["matrixBudget"]["maximumNodes"].as_u64().expect("nodes") as usize, "{body} {locale:?}");
            if body == BODY_FATIGUE {
                let keys: Vec<&serde_json::Value> = tree["children"].as_array().expect("parts").iter().map(|part| &part["key"]).collect();
                assert!(keys.iter().any(|key| **key == format!("{BODY_FATIGUE}.drawings")), "{keys:?}");
                assert!(tree.to_string().contains("fatigue.member.span-1.damage"));
            }
        }
    }
}

/// 🔢️ The matrix window names the annex value of γ that the generator uses, also for a traffic action that leads as part of its group and for an office under the EN annex, where Eq. 6.10a reduces the leading action by ψ₀.
#[test]
fn the_annex_value_of_gamma_is_the_one_of_the_tables() {
    use semio_s_artifact_norm_en1990_checks::{ndp, resolve_psi_category};
    for (document, id, expected) in [
        (semio_s_artifact_norm_en1990_examples::road_bridge_compliant::reference_snapshot(), "road_traffic", 1.35),
        (En1990Snapshot::example(AnnexChoice::En), "office", 1.5),
        (En1990Snapshot::example(AnnexChoice::De), "office", 1.5),
    ] {
        let category = resolve_psi_category(document.annex, id, document.altitude_m);
        assert_eq!(handcrafted::combination_matrix::annex_gamma(&document, Some(&category)), expected, "{id}");
        assert_eq!(handcrafted::combination_matrix::annex_gamma(&document, None), 1.35, "{id}");
    }
    assert_eq!(ndp(AnnexChoice::En, "ndp.en1990.gQ.str.A1"), 1.5);
}

/// 🛡️ The reliability window names the K_FI the checks use: the value of the class, also beside a project value, which the annex refuses; it offers no project value then.
#[test]
fn the_reliability_window_names_the_applied_k_fi() {
    let mut document = En1990Snapshot::example(AnnexChoice::En);
    let spoken = |document: &En1990Snapshot| tree_of(BODY_RELIABILITY, None, Locale::En, document, &semio_s_plugin_norm_compliance::CheckReport::default(), Vec::new()).to_string();
    assert!(spoken(&document).contains("CC2 and RC2 with K_FI 1;"), "{}", spoken(&document));
    assert!(spoken(&document).contains("reliability.kfi.override.refused") && !spoken(&document).contains("reliability.kfi.override.add"), "{}", spoken(&document));
    document.factor_overrides.push(semio_s_artifact_norm_en1990_model::FactorOverride { id: "ov-k_fi".into(), factor: semio_s_artifact_norm_en1990_model::FactorKind::KFi, target: String::new(), value: 1.05, justification: "law".into() });
    assert!(spoken(&document).contains("CC2 and RC2 with K_FI 1;"), "{}", spoken(&document));
    document.reliability_class = semio_s_plugin_norm_compliance::ReliabilityClass::RC3;
    assert!(spoken(&document).contains("CC2 and RC3 with K_FI 1.1;"), "{}", spoken(&document));
}

/// 📏️ The windows with drawings of every shipped document and of crowded ones, in both languages, take less than fifteen sixteenths of what the page holds for a window; the opened document takes less than five eighths of it, and every window still shows a card.
#[test]
fn every_window_with_drawings_stays_below_the_bytes_the_page_holds() {
    use crate::windows::diagrams::{self, BODY_DIAGRAMS};
    use semio_s_artifact_norm_en1990_examples as examples;
    let crowded = |variables: usize, members: usize| {
        let mut document = En1990Snapshot::example(AnnexChoice::De);
        let (action, member) = (document.variables[0].clone(), document.members[0].clone());
        document.variables = (0..variables).map(|i| semio_s_artifact_norm_en1990_model::VariableAction { id: format!("Q-{i}"), qk: 1000.0 + i as f64, ..action.clone() }).collect();
        document.members = (0..members).map(|i| semio_s_artifact_norm_en1990_model::Member { id: format!("m{i}"), ..member.clone() }).collect();
        document.effects = document.members.iter().flat_map(|m| (0..variables).map(|i| semio_s_artifact_norm_en1990_model::MemberEffect { member_id: m.id.clone(), action_id: format!("Q-{i}"), influence: 1.0 }).collect::<Vec<_>>()).collect();
        document
    };
    let mut catalogue = En1990Snapshot::example(AnnexChoice::De);
    catalogue.cases = semio_s_artifact_norm_en1990_checks::catalogue::catalogue_demo_cases();
    let documents = [
        ("opened", En1990Snapshot::example(AnnexChoice::De)),
        ("high-consequence-office", examples::high_consequence_office::reference_snapshot()),
        ("accidental-seismic", examples::accidental_seismic_compliant::reference_snapshot()),
        ("fatigue", examples::fatigue_compliant::reference_snapshot()),
        ("road-bridge", examples::road_bridge_compliant::reference_snapshot()),
        ("showcase", serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🚦️check-outcome/road-bridge-showcase-pass/🔣️.json")).expect("showcase")),
        ("catalogue", catalogue),
        ("60 actions", crowded(60, 1)),
        ("12 actions, 60 members", crowded(12, 60)),
    ];
    let (mut measured, mut wrong) = (Vec::new(), 0);
    for (name, document) in &documents {
        let report = semio_s_plugin_norm_compliance::incremental_evaluation::evaluate_units::<semio_s_artifact_norm_en1990_inferences::En1990Units>(document);
        for locale in [Locale::En, Locale::De] {
            for body in [BODY_DIAGRAMS, BODY_MATRIX, BODY_RELIABILITY, BODY_FATIGUE] {
                let _arena = semio_s_plugin_norm_app_surface::law_ui_arena();
                let view = semio_plugin::ViewModel::new(locale, semio_ui_locale::Terminology::Native);
                let node = handcrafted::within_window_bytes(
                    || TreeWindows::for_body(&view, body),
                    |windows| if body == BODY_DIAGRAMS { diagrams::render(document, &report, None, None, windows, locale) } else { handcrafted::render(body, &Cx { controller: Some(crate::CONTROLLER_ID), locale }, document, &report, windows) },
                )
                .expect("the window renders");
                let bytes = handcrafted::window_bytes(&node);
                let text = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("window projection");
                let empty = body == BODY_DIAGRAMS && !text.contains(".card");
                let limit = if *name == "opened" { handcrafted::WINDOW_BYTES } else { handcrafted::WINDOW_BYTES_MAX };
                wrong += usize::from(bytes > limit || empty);
                measured.push(format!("{name} {locale:?} {body}: {bytes} bytes, {} nodes{}", text.matches("\"component\"").count(), if empty { ", no card" } else { "" }));
            }
        }
    }
    eprintln!("{}", measured.join("\n"));
    assert!(wrong == 0, "{}", measured.join("\n"));
}
