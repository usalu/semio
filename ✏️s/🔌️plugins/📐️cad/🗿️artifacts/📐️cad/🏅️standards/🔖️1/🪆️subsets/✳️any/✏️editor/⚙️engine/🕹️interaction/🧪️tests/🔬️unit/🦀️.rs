use super::*;
use semio_framework_3d_brep_engine::Brep;

#[path = "../🗒️annotations/🦀️.rs"]
mod annotation_laws;
#[path = "../🧭️work-plane/🦀️.rs"]
mod work_plane_laws;
#[path = "../🎨️edge-blends/🦀️.rs"]
mod edge_blend_laws;
#[path = "../🤏️drags/🦀️.rs"]
mod drag_laws;
#[path = "../🔮️results/🦀️.rs"]
mod result_laws;
#[path = "../🧾️commits/🦀️.rs"]
mod commits;
#[path = "../🛠️modelling-tools/🦀️.rs"]
mod modelling_tools;
#[path = "../🪜️vocabulary/🦀️.rs"]
mod vocabulary;
#[path = "../🧲️richness/🦀️.rs"]
mod richness;
#[path = "../🚪️tool-exit/🦀️.rs"]
mod tool_exit_laws;
#[path = "../🎯️tool-picks/🦀️.rs"]
mod tool_picks_laws;
#[path = "../🔢️typed-values/🦀️.rs"]
mod typed_values_laws;
use semio_framework_test_fixtures::fixture_path;

fn point_arg(x: f64, y: f64, z: f64) -> DslValue {
    DslValue::object([("point".to_string(), vec3_json([x, y, z]))])
}

fn value_arg(value: f64) -> DslValue {
    DslValue::object([("value".to_string(), DslValue::float(value))])
}

#[semio_framework_async_macros::async_test]
async fn every_interaction_text_carries_both_languages_and_no_blank_cell() {
    let (mut texts, mut translated) = (0usize, 0usize);
    for (model_definition, spec) in parsed_specs() {
        assert!(spec.label.is_some(), "{model_definition}/{} has a label", spec.id);
        for label in spec.localized_labels() {
            assert!(!label.has_blank_cell(), "{model_definition}/{}: a blank language cell", spec.id);
            texts += 1;
            translated += usize::from(label.resolve(Terminology::Native, Locale::En) != label.resolve(Terminology::Native, Locale::De));
        }
    }
    assert!(texts >= 600, "{texts} localized texts");
    assert!(translated * 100 >= texts * 85, "{translated} of {texts} texts differ between en and de");
}

#[semio_framework_async_macros::async_test]
async fn catalog_lists_every_model_definition_asset() {
    assert!(interaction_by_id("primitive.box").is_some());
    assert!(interaction_by_id("solid.sphere").is_some());
    assert!(interaction_by_id("energy.energy.constructExternalWall").is_some());
    assert!(interaction_by_id("structure.structure.constructReinforcedConcreteColumn").is_some());
    assert!(interaction_by_id("building.building.placeWall").is_some());
    assert_eq!(list_interactions_for_model_definition("spatial.shape").len(), 69);
    assert_eq!(list_interactions_for_model_definition("aec.building").len(), 11);
    assert_eq!(catalog().len(), RAW_INTERACTION_ASSETS.iter().map(|assets| assets.len()).sum::<usize>(), "every embedded asset parses into a catalog entry");
}

/// 📌️ `RAW_INTERACTION_ASSETS` is a hand-maintained `include_str!` list — pin it against the
/// on-disk `🕹️interactions` folders so a new or renamed asset cannot silently vanish from the app.
#[semio_framework_async_macros::async_test]
async fn every_interaction_asset_on_disk_is_embedded() {
    let root = fixture_path!("../../../../../📚️examples/🖼️assets/🏗️modelDefinitions");
    let mut on_disk = Vec::new();
    for model_definition in std::fs::read_dir(&root).expect("model definitions root") {
        let interactions = model_definition.expect("entry").path().join("🕹️interactions");
        let Ok(files) = std::fs::read_dir(&interactions) else {
            continue;
        };
        for file in files {
            let path = file.expect("file").path();
            if path.extension().and_then(|extension| extension.to_str()) != Some("json") {
                continue;
            }
            let raw = std::fs::read_to_string(&path).expect("asset");
            let spec = parse_interaction_spec(&raw).unwrap_or_else(|| panic!("{} parses as an interaction spec", path.display()));
            on_disk.push(spec.id);
        }
    }
    on_disk.sort_unstable();
    let mut embedded: Vec<String> = catalog().iter().map(|entry| entry.id.clone()).collect();
    embedded.sort_unstable();
    assert!(!on_disk.is_empty(), "no interaction assets under {}", root.display());
    assert_eq!(embedded, on_disk, "embedded catalog ids match the on-disk 🕹️interactions assets");
}

#[semio_framework_async_macros::async_test]
async fn box_interaction_commits_after_height() {
    let mut session = start_session("primitive.box", CadPaneId::Shape).expect("session");
    assert!(apply_event(&mut session, "start", None));
    assert!(apply_event(&mut session, "mode.diagonal", None));
    assert!(apply_event(&mut session, "pointer.down", Some(&vec3_json([0.0, 0.0, 0.0]))));
    assert!(apply_event(&mut session, "pointer.down", Some(&vec3_json([2.0, 3.0, 0.0]))));
    assert!(apply_event(&mut session, "set.height", Some(&DslValue::float(2.5))));
    assert!(apply_event(&mut session, "confirm", None));
    assert!(can_commit(&session));
    let mut kernel = Brep::new();
    let object = commit_object(&mut kernel, &session, 0, |prefix| format!("{prefix}-1"));
    assert!(object.is_some());
    assert_eq!(object.unwrap().typology, "spatial.shape.primitive.box");
}

#[semio_framework_async_macros::async_test]
async fn box_interaction_default_mode_is_point_and_requires_length_prompt() {
    let mut session = start_session("primitive.box", CadPaneId::Shape).expect("session");
    assert!(apply_event(&mut session, "start", None));
    assert!(apply_event(&mut session, "pointer.down", Some(&vec3_json([0.0, 0.0, 0.0]))));
    assert_eq!(session.state, "first_corner_other_or_length");
}

#[semio_framework_async_macros::async_test]
async fn sphere_interaction_commits_via_command_finish() {
    let mut session = start_session("solid.sphere", CadPaneId::Shape).expect("session");
    assert!(apply_event(&mut session, "start", None));
    assert!(apply_event(&mut session, "pointer.down", Some(&point_arg(0.0, 0.0, 0.0))));
    assert!(apply_event(&mut session, "pointer.down", Some(&point_arg(2.0, 0.0, 0.0))));
    assert!(can_commit(&session));
    let mut kernel = Brep::new();
    let object = commit_object(&mut kernel, &session, 0, |prefix| format!("{prefix}-1"));
    let object = object.expect("sphere commits");
    assert_eq!(object.typology, "spatial.shape.solid.sphere");
    assert_eq!(object.origin, [0.0, 0.0, 0.0]);
    assert_eq!(object.extent, Some([4.0, 4.0, 4.0]));
}

#[semio_framework_async_macros::async_test]
async fn external_wall_interaction_commits_its_previewed_parts() {
    let mut session = start_session("energy.energy.constructExternalWall", CadPaneId::Energy).expect("session");
    assert!(apply_event(&mut session, "mode.2points", None));
    assert!(apply_event(&mut session, "pointer.down", Some(&point_arg(0.0, 0.0, 0.0))));
    assert!(apply_event(&mut session, "pointer.down", Some(&point_arg(4.0, 0.0, 0.0))));
    assert!(apply_event(&mut session, "set.height", Some(&value_arg(3.0))));
    assert!(apply_event(&mut session, "confirm", None));
    assert!(apply_event(&mut session, "confirm", None));
    assert!(can_commit(&session));
    let mut kernel = Brep::new();
    let object = commit_object(&mut kernel, &session, 0, |prefix| format!("{prefix}-1"));
    let object = object.expect("wall commits");
    assert_eq!(object.typology, "energy.energy.externalwall");
}

#[semio_framework_async_macros::async_test]
async fn reinforced_concrete_column_interaction_commits_its_previewed_section() {
    let mut session = start_session("structure.structure.constructReinforcedConcreteColumn", CadPaneId::StructureClassic).expect("session");
    assert!(apply_event(&mut session, "mode.2points", None));
    assert!(apply_event(&mut session, "pointer.down", Some(&point_arg(1.0, 1.0, 0.0))));
    assert!(apply_event(&mut session, "confirm", None));
    assert!(apply_event(&mut session, "set.height", Some(&value_arg(3.0))));
    assert!(apply_event(&mut session, "confirm", None));
    assert!(apply_event(&mut session, "confirm", None));
    let mut kernel = Brep::new();
    let object = commit_object(&mut kernel, &session, 0, |prefix| format!("{prefix}-1"));
    let object = object.expect("column commits");
    assert_eq!(object.typology, "structure.structure.reinforcedconcretecolumn");
    assert_eq!(object.origin, [0.85, 0.85, 0.0]);
}

#[semio_framework_async_macros::async_test]
async fn slab_interaction_commits() {
    let mut session = start_session("structure.structure.constructOneWayReinforcedConcreteSlab", CadPaneId::StructureClassic).expect("session");
    assert!(apply_event(&mut session, "mode.2points", None));
    assert!(apply_event(&mut session, "pointer.down", Some(&point_arg(0.0, 0.0, 0.0))));
    assert!(apply_event(&mut session, "pointer.down", Some(&point_arg(4.0, 5.0, 0.0))));
    assert!(apply_event(&mut session, "confirm", None));
    assert!(apply_event(&mut session, "set.height", Some(&value_arg(0.3))));
    assert!(apply_event(&mut session, "confirm", None));
    assert!(apply_event(&mut session, "confirm", None));
    let mut kernel = Brep::new();
    let object = commit_object(&mut kernel, &session, 0, |prefix| format!("{prefix}-1"));
    assert!(object.is_some());
}

#[semio_framework_async_macros::async_test]
async fn slab_preview_shows_footprint_point() {
    let mut session = start_session("structure.structure.constructOneWayReinforcedConcreteSlab", CadPaneId::StructureClassic).expect("session");
    assert!(apply_event(&mut session, "mode.2points", None));
    assert!(apply_event(&mut session, "pointer.down", Some(&point_arg(0.0, 0.0, 0.0))));
    let items = preview_display_items(&session, Terminology::Native, Locale::En);
    assert!(items.iter().any(|item| item.get("kind").and_then(|value| value.as_str()) == Some("point")));
}

#[semio_framework_async_macros::async_test]
async fn building_column_preview_follows_the_asset_display_block() {
    let mut session = start_session("building.building.placeColumn", CadPaneId::Building).expect("session");
    assert!(apply_event(&mut session, "start", None));
    assert!(apply_event(&mut session, "mode.grid", None));
    assert!(apply_event(&mut session, "pointer.move", Some(&point_arg(1.0, 2.0, 0.0))));
    assert!(apply_event(&mut session, "pointer.down", Some(&point_arg(1.0, 2.0, 0.0))));
    assert!(apply_event(&mut session, "pointer.move", Some(&point_arg(11.0, 10.0, 0.0))));
    let items = preview_display_items(&session, Terminology::Native, Locale::En);
    let kinds: Vec<&str> = items.iter().filter_map(|item| item.get("kind").and_then(|value| value.as_str())).collect();
    assert!(["point", "parts", "polyline", "dimension", "readout"].iter().all(|kind| kinds.contains(kind)), "grid_span previews the column grid: {kinds:?}");
    let anchor = items.iter().find(|item| item.get("id").and_then(|value| value.as_str()) == Some("anchor")).expect("anchor");
    assert_eq!(anchor.get("position").and_then(parse_vec3), Some([1.0, 2.0, 0.0]));
    assert_eq!(state_prompt(&session, Terminology::Native, Locale::En), "Drag to the last grid intersection, then click");
    assert_eq!(state_prompt(&session, Terminology::Native, Locale::De), "Zum letzten Rasterschnittpunkt ziehen, dann klicken");
}

#[semio_framework_async_macros::async_test]
async fn building_wall_asset_commits_a_wall_from_two_picks() {
    let mut session = start_session("building.building.placeWall", CadPaneId::Building).expect("session");
    assert!(apply_event(&mut session, "start", None));
    assert!(apply_event(&mut session, "pointer.down", Some(&point_arg(0.0, 0.0, 0.0))));
    assert!(!can_commit(&session));
    assert!(apply_event(&mut session, "pointer.down", Some(&point_arg(4.0, 0.0, 0.0))));
    assert!(!can_commit(&session), "walls chain until the chain is finished");
    assert!(apply_event(&mut session, "confirm", None));
    assert!(can_commit(&session), "`committed` is the asset's final state");
    let mut kernel = Brep::new();
    let object = commit_object(&mut kernel, &session, 0, |prefix| format!("{prefix}-1")).expect("wall");
    assert_eq!(object.typology, "building.building.wall");
    assert_eq!(object.origin, [0.0, -0.1, 0.0], "the wall bar is centered on its segment");
    assert_eq!(object.extent, Some([4.0, 0.2, 2.7]), "span × wall thickness × the asset's 2.7 m height");
    let items = preview_display_items(&session, Terminology::Native, Locale::En);
    assert!(items.iter().any(|item| item.get("id").and_then(|value| value.as_str()) == Some("preview-final")));
}

#[semio_framework_async_macros::async_test]
async fn building_beam_asset_commits_a_bar_between_two_picks() {
    let mut session = start_session("building.building.placeBeam", CadPaneId::Building).expect("session");
    assert!(apply_event(&mut session, "start", None));
    assert!(apply_event(&mut session, "pointer.down", Some(&point_arg(0.0, 0.0, 3.0))));
    assert!(apply_event(&mut session, "pointer.down", Some(&point_arg(0.0, 5.0, 3.0))));
    let mut kernel = Brep::new();
    let object = commit_object(&mut kernel, &session, 0, |prefix| format!("{prefix}-1")).expect("beam");
    assert_eq!(object.typology, "building.building.beam");
    assert!(object.origin.iter().zip([0.15, 0.0, 2.5]).all(|(found, expected)| (found - expected).abs() < 1e-12), "the beam is centred on its axis and hangs below the picked top: {:?}", object.origin);
    assert_eq!(object.extent, Some([5.0, 0.3, 0.5]), "span along its own x, then the default 0.3 m x 0.5 m section");
}

#[semio_framework_async_macros::async_test]
async fn parse_repl_line_accepts_raw_forms() {
    assert_eq!(parse_repl_line("set.height 2.5", None), Some(("set.height".into(), Some(DslValue::float(2.5)))));
    assert_eq!(parse_repl_line("dist 12", None), Some(("set.distance".into(), Some(DslValue::float(12.0)))));
}

#[semio_framework_async_macros::async_test]
async fn parse_repl_line_accepts_shell_normalized_forms() {
    assert_eq!(parse_repl_line("SetHeight3.5", None), Some(("set.height".into(), Some(DslValue::float(3.5)))));
    assert_eq!(parse_repl_line("setheight0.25", None), Some(("set.height".into(), Some(DslValue::float(0.25)))));
    assert_eq!(parse_repl_line("Dist12.75", None), Some(("set.distance".into(), Some(DslValue::float(12.75)))));
}

#[semio_framework_async_macros::async_test]
async fn parse_repl_line_commits_bare_number_only_in_numeric_entry_state() {
    assert_eq!(parse_repl_line("3.5", Some("first_corner_height")), Some(("set.height".into(), Some(DslValue::float(3.5)))));
    assert_eq!(parse_repl_line("2", Some("column_height")), Some(("set.height".into(), Some(DslValue::float(2.0)))));
    assert_eq!(parse_repl_line("3.5", None), Some(("3.5".into(), None)));
    assert_eq!(parse_repl_line("3.5", Some("idle")), Some(("3.5".into(), None)));
}

#[semio_framework_async_macros::async_test]
async fn box_interaction_commits_via_shell_normalized_repl_line() {
    let mut session = start_session("primitive.box", CadPaneId::Shape).expect("session");
    assert!(apply_event(&mut session, "start", None));
    assert!(apply_event(&mut session, "mode.diagonal", None));
    assert!(apply_event(&mut session, "pointer.down", Some(&vec3_json([0.0, 0.0, 0.0]))));
    assert!(apply_event(&mut session, "pointer.down", Some(&vec3_json([2.0, 3.0, 0.0]))));
    let (event_kind, payload) = parse_repl_line("SetHeight2.5", Some(&session.state)).expect("parsed line");
    assert!(apply_event(&mut session, &event_kind, payload.as_ref()));
    assert!(apply_event(&mut session, "confirm", None));
    assert!(can_commit(&session));
}

//#region 🔖️EveryInteraction
/// 🤖️ Drives one JSON-driven session to its commit state the way the shell would: `start`, then per
/// state the first applicable handler — a ground pick (`pointer.down`, walking a diagonal so no two
/// picks coincide), a scalar entry (`set.*`), the injected selection, or a keyed `confirm`/`close`.
/// 📼️ `apply_event`, recording the step as the fixture's JSON.
fn logged(session: &mut CadEngagementScratch, log: &mut Vec<String>, event: &str, payload: Option<&DslValue>) -> bool {
    let applied = apply_event(session, event, payload);
    if applied {
        let extra = match payload {
            Some(value) if value.as_array().is_some() => format!(", \"point\": {}", value.as_array().unwrap().iter().map(|n| format!("{}", n.as_f64().unwrap())).collect::<Vec<_>>().join(",").pipe_brackets()),
            Some(value) => format!(", \"value\": {}", value.as_f64().unwrap()),
            None => String::new(),
        };
        log.push(format!("{{\"event\": \"{event}\"{extra}}}"));
    }
    applied
}

trait PipeBrackets {
    fn pipe_brackets(self) -> String;
}

impl PipeBrackets for String {
    fn pipe_brackets(self) -> String {
        format!("[{self}]")
    }
}

fn drive_to_commit(session: &mut CadEngagementScratch, scene: &CommitScene, selection: &[String], log: &mut Vec<String>) -> bool {
    let _ = logged(session, log, "start", None);
    let _ = logged(session, log, "mode.diagonal", None);
    let mut picks = 0usize;
    let mut selected_in: Option<String> = None;
    let mut scalar_in: Option<String> = None;
    for _ in 0..24 {
        if can_commit(session) {
            return true;
        }
        let spec = spec_by_id(&session.interaction_id).expect("spec");
        let state = spec.state(&session.state).expect("state");
        let events: Vec<&str> = state.on.iter().map(|handler| handler.event.as_str()).collect();
        let next_point = {
            let step = (picks + 1) as f64;
            vec3_json([step * 1.5, step, 0.0])
        };
        let applied = if events.contains(&"selection.changed") && selected_in.as_deref() != Some(session.state.as_str()) {
            selected_in = Some(session.state.clone());
            { log.push(format!("{{\"select\": {:?}}}", selection)); inject_selection(session, scene, selection) }
        } else if events.contains(&"selection.changed") && events.contains(&"confirm") {
            logged(session, log, "confirm", None)
        } else if events.contains(&"selection.changed") && events.contains(&"contextmenu") {
            logged(session, log, "contextmenu", None)
        } else if let Some(event) = events.iter().find(|event| event.starts_with("set.")).filter(|_| (picks >= 2 || !events.contains(&"pointer.down")) && scalar_in.as_deref() != Some(session.state.as_str())) {
            scalar_in = Some(session.state.clone());
            logged(session, log, event, Some(&DslValue::float(2.0)))
        } else if scalar_in.as_deref() == Some(session.state.as_str()) && events.contains(&"confirm") {
            logged(session, log, "confirm", None)
        } else if picks >= 3 && events.iter().any(|event| ["confirm", "close", "contextmenu"].contains(event)) {
            let event = ["close", "confirm", "contextmenu"].into_iter().find(|event| events.contains(event)).unwrap();
            logged(session, log, event, None)
        } else if events.contains(&"pointer.down") {
            picks += 1;
            logged(session, log, "pointer.down", Some(&next_point))
        } else if events.contains(&"confirm") {
            logged(session, log, "confirm", None)
        } else if events.contains(&"close") {
            logged(session, log, "close", None)
        } else if events.contains(&"contextmenu") {
            logged(session, log, "contextmenu", None)
        } else if let Some(keyed) = keyed_transitions(session).into_iter().next() {
            logged(session, log, &keyed.event_kind, None)
        } else {
            false
        };
        if !applied {
            return false;
        }
    }
    can_commit(session)
}

/// 🧵️ The real curves an interaction that counts wires needs: a closed four-curve loop for a network, two separate
/// curves for a loft, one curve for each rail and section of a sweep.
fn wire_scene(interaction_id: &str) -> Option<CommitScene> {
    let lines: &[[[f64; 3]; 2]] = match interaction_id {
        "surface.networkSrf" => &[[[0.0, 0.0, 0.0], [3.0, 0.0, 0.0]], [[3.0, 0.0, 0.0], [3.0, 3.0, 0.0]], [[3.0, 3.0, 0.0], [0.0, 3.0, 0.0]], [[0.0, 3.0, 0.0], [0.0, 0.0, 0.0]]],
        "surface.loft" => &[[[0.0, 0.0, 0.0], [3.0, 0.0, 0.0]], [[0.0, 0.0, 3.0], [3.0, 0.0, 3.0]]],
        "surface.sweep1" | "surface.sweep2" => &[[[0.0, 0.0, 0.0], [0.0, 0.0, 3.0]]],
        _ => return None,
    };
    let curves: Vec<CreatedObject> = lines.iter().enumerate().map(|(index, line)| wires::curve_object("spatial.shape.curve.line", CadObjectName::literal(format!("curve-{index}")), &wires::line_run(line, false), &|_: &str| format!("curve-{index}")).expect("a curve object")).collect();
    Some(CommitScene::default().with_created(&curves))
}

/// 🧾️ Every model-definition interaction asset drives to a committable state through the generic interpreter —
/// choosers included, which run their `interaction.call` callee to its own commit state. One that needs real
/// operands or guarded values, which generic picks cannot supply, must instead have a fixture case: what each of
/// those commits on a real scene is pinned by `every_interaction_commits_the_result_its_fixture_declares`.
#[semio_framework_async_macros::async_test]
async fn every_model_definition_interaction_drives_to_a_commit_outcome() {
    let mut stuck = Vec::new();
    let fixture: DslValue = semio_framework_pack_json::from_json_str(semio_framework_test_fixtures::fixture_text!("../../🧪️tests/🧫️fixtures/🧾️interaction-commits/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture parses");
    let tools: DslValue = semio_framework_pack_json::from_json_str(semio_framework_test_fixtures::fixture_text!("../../🧪️tests/🧫️fixtures/🛠️modelling-tools/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture parses");
    let scripted: Vec<&str> = [&fixture, &tools].iter().flat_map(|fixture| fixture.get("cases").and_then(DslValue::as_array).expect("cases")).filter_map(|case| case.get("interaction").and_then(DslValue::as_str)).collect();
    let selection = ["object-a", "object-b", "object-c", "object-d"].map(str::to_string).to_vec();
    for entry in catalog() {
        let pane = semio_s_artifact_cad_cad_model::snapshot::cad_pane_from_model_definition_id(&entry.model_definition_id).unwrap_or(CadPaneId::Shape);
        let mut session = start_session(&entry.id, pane).expect("session");
        let wired = wire_scene(&entry.id);
        let picks = wired.as_ref().map_or_else(|| selection.clone(), |scene| scene.objects.iter().map(|object| object.id.clone()).collect());
        let scene = wired.unwrap_or_default();
        attach_scene(&mut session, Arc::new(SceneIndex::build(&scene)));
        if !drive_to_commit(&mut session, &scene, &picks, &mut Vec::new()) && !scripted.contains(&entry.id.as_str()) {
            stuck.push(format!("{}@{}", entry.id, session.state));
        }
    }
    assert!(stuck.is_empty(), "every interaction reaches a committable state, generically or by its fixture script: {stuck:?}");
    assert_eq!(catalog().len(), 94);
}

#[semio_framework_async_macros::async_test]
async fn polyline_commits_one_closed_curve_of_exact_segments() {
    let mut session = start_session("curve.polyline", CadPaneId::Shape).expect("session");
    assert!(apply_event(&mut session, "start", None));
    for point in [[0.0, 0.0, 0.0], [4.0, 0.0, 0.0], [4.0, 3.0, 0.0]] {
        assert!(apply_event(&mut session, "pointer.down", Some(&vec3_json(point))));
    }
    assert!(apply_event(&mut session, "close", None));
    let mut kernel = Brep::new();
    let Some(CommitOutcome::Curves(curves)) = commit_session(&mut kernel, &session, &CommitScene::default(), 0, |prefix| format!("{prefix}-{}", next_test_id())) else { panic!("polyline commits a curve") };
    assert_eq!(curves.len(), 1);
    let scene = CommitScene::default().with_created(&curves);
    let edges = scene.curve_edges(&scene.objects[0]);
    assert_eq!(edges.len(), 3, "two authored segments plus the closing one");
    assert!((edges.iter().map(|edge| edge.length).sum::<f64>() - 12.0).abs() < 1e-9);
    assert_eq!(edges[2].end, edges[0].start);
}

fn next_test_id() -> u64 {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

#[semio_framework_async_macros::async_test]
async fn move_interaction_commits_the_selection_delta() {
    let mut session = start_session("transform.move", CadPaneId::Building).expect("session");
    assert!(apply_event(&mut session, "start", None));
    assert!(!apply_event(&mut session, "confirm", None), "confirm is guarded on a non-empty selection");
    let wall = CadObject { id: "bim-1".into(), label: CadObjectName::literal("bim-1"), typology: "building.building.wall".into(), visible: true, locked: false, origin: [0.0; 3], orientation: None, scale: None, mesh_url: None, extent: Some([4.0, 0.3, 3.0]), solid_handle: None, primitives: Vec::new(), styling: Default::default() };
    assert!(!inject_selection(&mut session, &CommitScene::default(), &["bim-1".to_string()]), "a pick of nothing that stands in the scene is not taken");
    assert!(inject_selection(&mut session, &CommitScene::new(vec![wall], None), &["bim-1".to_string()]));
    assert!(apply_event(&mut session, "confirm", None));
    assert!(apply_event(&mut session, "pointer.down", Some(&vec3_json([1.0, 1.0, 0.0]))));
    assert!(apply_event(&mut session, "pointer.down", Some(&vec3_json([3.0, 2.0, 0.0]))));
    let mut kernel = Brep::new();
    assert_eq!(commit_session(&mut kernel, &session, &CommitScene::default(), 0, |prefix| prefix.to_string()), Some(CommitOutcome::Move { targets: vec!["bim-1".into()], delta: [2.0, 1.0, 0.0] }));
}

#[semio_framework_async_macros::async_test]
async fn numeric_entry_follows_the_state_declared_scalar_event() {
    let mut session = start_session("curve.circle", CadPaneId::Shape).expect("session");
    assert!(apply_event(&mut session, "start", None));
    assert!(apply_event(&mut session, "pointer.down", Some(&vec3_json([0.0, 0.0, 0.0]))));
    assert_eq!(numeric_entry_event(&session).as_deref(), Some("set.radius"));
    assert_eq!(parse_repl_line_for("2.5", Some(&session)), Some(("set.radius".to_string(), Some(DslValue::float(2.5)))));
    assert_eq!(parse_repl_line("SetRadius2.5", None), Some(("set.radius".to_string(), Some(DslValue::float(2.5)))));
    assert_eq!(state_prompt(&session, Terminology::Native, Locale::En), "Click a point on the circle or type the radius", "the display prompt label, not the raw state name");
    assert_eq!(state_prompt(&session, Terminology::Native, Locale::De), "Punkt auf dem Kreis anklicken oder Radius eingeben");
    assert!(apply_event(&mut session, "set.radius", Some(&DslValue::float(2.5))));
    let mut kernel = Brep::new();
    let Some(CommitOutcome::Curves(curves)) = commit_session(&mut kernel, &session, &CommitScene::default(), 0, |prefix| format!("{prefix}-{}", next_test_id())) else { panic!("circle commits") };
    let scene = CommitScene::default().with_created(&curves);
    let edges = scene.curve_edges(&scene.objects[0]);
    assert_eq!(edges.len(), 1, "a circle is one exact edge");
    assert_eq!(edges[0].radius, Some(2.5));
    assert!((edges[0].length - 5.0 * std::f64::consts::PI).abs() < 1e-6);
}
//#endregion 🔖️EveryInteraction

#[semio_framework_async_macros::async_test]
async fn final_state_satisfies_a_dangling_commit_from_state() {
    let spec: InteractionSpec = semio_framework_pack_json::from_json_str(
        r#"{"id":"t","version":"1","machine":{"initial":"s","states":[{"name":"s","final":true}]},"commit":{"fromStates":["ready"],"operation":{"action":"construct.parts"}}}"#,
        semio_framework_pack_json::JsonMemberPolicy::Reject,
    )
    .expect("spec");
    let session = CadEngagementScratch { interaction_id: "t".into(), state: "s".into(), context: CadEngagementContext(HashMap::new()), pane: CadPaneId::Shape, last_response: None, frames: Vec::new(), confirmed_in: None, scene: AttachedScene::default(), result: Default::default() };
    assert!(can_commit_compiled(&Compiled::new(&spec), &session), "a final state satisfies a dangling from-state");
}


/// 🔤️ The persisted session JSON is canonical — `snapshot_of` compares it byte-for-byte against the
/// checkpointed twin, so two encodes of one multi-field context must agree regardless of `HashMap`
/// iteration order.
#[semio_framework_async_macros::async_test]
async fn engagement_session_json_is_canonical_across_encodes() {
    let mut session = start_session("primitive.box", CadPaneId::Shape).expect("session");
    assert!(apply_event(&mut session, "start", None));
    assert!(apply_event(&mut session, "pointer.move", Some(&vec3_json([1.0, 2.0, 0.0]))));
    assert!(apply_event(&mut session, "pointer.down", Some(&vec3_json([1.0, 2.0, 0.0]))));
    assert!(session.context.0.len() >= 2, "the box session carries several context fields: {:?}", session.context.0.keys().collect::<Vec<_>>());
    let first = semio_framework_pack_json::to_json_string(&session);
    for _ in 0..8 {
        let decoded: CadEngagementScratch = semio_framework_pack_json::from_json_str(&first, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("scratch");
        let again = semio_framework_pack_json::to_json_string(&decoded);
        assert_eq!(again, first, "re-encoding a decoded session must reproduce the same bytes");
    }
}

#[test]
fn a_commit_ready_session_reopens_in_the_step_its_last_event_was_given_in() {
    let point = |x: f64, y: f64| DslValue::Array(vec![DslValue::float(x), DslValue::float(y), DslValue::float(0.0)]);
    let mut session = start_session("primitive.box", CadPaneId::Shape).expect("box");
    assert!(apply_event(&mut session, "start", None));
    assert!(apply_event(&mut session, "pointer.down", Some(&point(0.0, 0.0))));
    assert!(apply_event(&mut session, "pointer.down", Some(&point(2.0, 3.0))));
    assert!(apply_event(&mut session, "set.height", Some(&DslValue::float(2.0))));
    let before = session.clone();
    assert!(apply_event(&mut session, "confirm", None));
    assert!(can_commit(&session));
    let reopened = reopen(&session);
    assert_eq!((reopened.state.as_str(), &reopened.context), (before.state.as_str(), &before.context));
    assert_eq!(reopen(&before), before);
}

/// ⚖️ LAW: every `interaction.call` of every compiled spec names an interaction, so no call is ever refused for a name.
#[test]
fn every_interaction_call_names_a_known_interaction() {
    for (_, spec) in parsed_specs() {
        for effect in spec.machine.states.iter().flat_map(|state| &state.on).flat_map(|handler| &handler.transitions).flat_map(|transition| &transition.effects) {
            if let Effect::InteractionCall { interaction, .. } = effect {
                assert!(compiled_by_id(interaction).is_some(), "{} calls `{interaction}`", spec.id);
            }
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn a_pick_step_with_nothing_to_draw_ghosts_what_it_can_take() {
    let scene = wire_scene("surface.loft").expect("two curves");
    let mut session = start_session("surface.sweep1", CadPaneId::Shape).expect("session");
    assert!(apply_event(&mut session, "start", None));
    let ghosts = |session: &CadEngagementScratch| preview_viewport(session, Terminology::Native).items.iter().filter(|item| item.get("role").and_then(DslValue::as_str) == Some("ghost")).count();
    assert_eq!(ghosts(&session), 0, "without a scene there is nothing to ghost");
    let index = Arc::new(SceneIndex::build(&scene));
    let drawn: usize = index.operands().map(|(id, _)| index.outline(id).len()).sum();
    attach_scene(&mut session, index);
    assert!(drawn > 0);
    assert_eq!(ghosts(&session), drawn, "every curve is offered as the rail");
}

/// 📏️ A prompt says the goal; the keys that act in the state are chips beside it, not prose.
#[semio_framework_async_macros::async_test]
async fn every_prompt_states_its_goal_briefly_in_both_languages() {
    for (_, spec) in parsed_specs() {
        let selected = spec.machine.states.iter().filter_map(|state| state.selection.as_ref()?.prompt.as_ref());
        let displayed = spec.display.states.iter().flat_map(|state| state.items.iter()).filter_map(|item| match item {
            DisplayItemSpec::Label { role, text, .. } if role.as_deref() == Some("prompt") => Some(text),
            _ => None,
        });
        for label in selected.chain(displayed) {
            for locale in [Locale::En, Locale::De] {
                let words = label.resolve(Terminology::Native, locale);
                assert!(!words.is_empty() && words.chars().count() <= 100 && !words.contains(" · ") && !words.contains("u back") && !words.contains("u zurück"), "{}: {words}", spec.id);
            }
        }
    }
}

/// ▦ A window's grid step replaces the scene index's own.
#[semio_framework_async_macros::async_test]
async fn a_window_grid_step_is_what_the_grid_snap_rounds_to() {
    let index = SceneIndex::build(&CommitScene::default());
    let snapped = |off: SnapOff| index.snap_from([0.26, 0.49, 0.0], 0.25, None, off).get("point").and_then(parse_vec3);
    assert_eq!(snapped(SnapOff::default().with_grid_step(0.25)), Some([0.25, 0.5, 0.0]));
    assert_eq!(snapped(SnapOff::default().with_grid_step(0.5)), Some([0.5, 0.5, 0.0]));
}

/// 🖱️ Every last step that takes no point and no operand of its own is finished by a click: the box's height first.
#[semio_framework_async_macros::async_test]
async fn a_click_finishes_the_height_step_of_the_box_and_commits() {
    let at = |x: f64, y: f64, z: f64| Pointer { point: Some([x, y, z]), ..Pointer::default() };
    let mut session = start_session("primitive.box", CadPaneId::Shape).expect("box");
    assert!(apply_event(&mut session, "start", None));
    assert!(press(&mut session, &at(0.0, 0.0, 0.0)));
    assert!(press(&mut session, &at(2.0, 3.0, 0.0)));
    assert_eq!(session.state, "first_corner_height");
    assert!(click_confirms(&session));
    assert!(press(&mut session, &at(2.0, 3.0, 2.5)));
    assert!(can_commit(&session), "one click sets the height and commits: {}", session.state);
}

#[semio_framework_async_macros::async_test]
async fn a_step_that_takes_points_or_operands_is_not_finished_by_the_click_itself() {
    for (interaction, events) in [("primitive.box", 0), ("curve.polyline", 1)] {
        let mut session = start_session(interaction, CadPaneId::Shape).expect(interaction);
        assert!(apply_event(&mut session, "start", None));
        for _ in 0..events {
            assert!(press(&mut session, &Pointer { point: Some([0.0; 3]), ..Pointer::default() }));
        }
        assert!(!click_confirms(&session), "{interaction} {}", session.state);
    }
}
