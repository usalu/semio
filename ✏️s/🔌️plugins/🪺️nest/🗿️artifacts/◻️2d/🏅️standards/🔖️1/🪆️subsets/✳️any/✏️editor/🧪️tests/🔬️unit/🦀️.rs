//! 🧪️ The command bridge, the pure reducer and the manifest.

use semio_os_kernel as protocol;
use semio_s_artifact_nest_2d::editor::nest2d::*;
use semio_s_artifact_nest_2d::{examples, inferences, mutations, scene, Nest2dMutation, Nest2dPlacement, Nest2dSnapshot};
use semio_s_artifact_nest_2d::schema::snapshot::{Nest2dInstanceKey, Nest2dListOrientation, Nest2dOrientation};
use config::Nest2dConfig;
use presence::Nest2dPresenceMutation;
use transient::{Nest2dTransient, Nest2dTransientMutation};
use semio_framework_value::DslValue;
use semio_plugin::{ArtifactEditor, Fault};
use semio_ui_locale::Locale;

fn document() -> Nest2dSnapshot {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🖼️scene/🧪️tests/🧫️fixtures/🔣️.json")).expect("scene fixture");
    semio_framework_pack_json::from_json_str(&fixture["document"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture document")
}

fn run(command: &Nest2dEditorCommand, document: &Nest2dSnapshot, transient: &Nest2dTransient, selection: &[String]) -> Result<Outcome, Fault> {
    let config = Nest2dConfig::default();
    dispatch(command, &Session { document, config: &config, transient, selection, held_reservations: &[], preview: &[], linear: None, linear_provisional: false, nest_run: None, window_id: Some("window"), locale: Some(Locale::En) })
}

#[test]
fn inventory_actions_preserve_exact_integer_arguments() {
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("../🧫️fixtures/inventory-unsigned-action.json")).unwrap();
    for row in rows {
        let expected = row["read"].as_str().map(|value| value.parse::<u64>().unwrap());
        let text = || row["value"].as_str().unwrap();
        let value = match row["kind"].as_str().unwrap() {
            "missing" => None,
            "null" => Some(DslValue::Null),
            "boolean" => Some(DslValue::Bool(true)),
            "signed" => Some(DslValue::int(text().parse().unwrap())),
            "unsigned" => Some(DslValue::uint(text().parse().unwrap())),
            "float" => Some(DslValue::float(text().parse().unwrap())),
            "text" => Some(DslValue::String(text().into())),
            kind => panic!("unknown argument kind {kind}"),
        };
        for action in ["add-part", "add-stock"] {
            let mut args = value.clone().map(|value| DslValue::Object(vec![("quantity".into(), value)]));
            let result = Nest2dEditor::command_from_action(action, &mut args, &mut None);
            let actual = match result {
                Ok(Nest2dEditorCommand::AddPart { quantity, .. } | Nest2dEditorCommand::AddStock { quantity, .. }) => Some(quantity),
                Err(_) => None,
                _ => panic!("unexpected inventory command"),
            };
            assert_eq!(actual, expected);
        }
    }
}

#[test]
fn inventory_creation_preserves_the_requested_positive_count_or_refuses() {
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("../🧫️fixtures/inventory-create-count.json")).unwrap();
    let document = document();
    let transient = Nest2dTransient::default();
    let config = Nest2dConfig::default();
    let session = Session { document: &document, config: &config, transient: &transient, selection: &[], held_reservations: &[], preview: &[], linear: None, linear_provisional: false, nest_run: Some(tools::nest::RunKind::Nest), window_id: Some("window"), locale: Some(Locale::En) };
    for row in rows {
        let quantity = row["requested"].as_u64().unwrap();
        let expected = row["created"].as_u64();
        let part = dispatch(&Nest2dEditorCommand::AddPart { id: "added-part".into(), label: None, width: 10.0, height: 15.0, quantity }, &session);
        let stock = dispatch(&Nest2dEditorCommand::AddStock { id: "added-stock".into(), label: None, width: 10.0, height: 15.0, quantity, cost: 0.0 }, &session);
        let Some(expected) = expected else { assert!(part.is_err() && stock.is_err()); continue; };
        let (part, stock) = (part.unwrap(), stock.unwrap());
        let [Nest2dMutation::CreatePart(part)] = part.emit.artifact_mutations.as_slice() else { panic!("expected one new part kind") };
        let [Nest2dMutation::CreateStock(stock)] = stock.emit.artifact_mutations.as_slice() else { panic!("expected one new stock kind") };
        assert_eq!((u64::from(part.part.quantity), u64::from(stock.stock.quantity)), (expected, expected));
    }
}

#[test]
fn interaction_keys_distinguish_stock_copies_and_curve_controls() {
    use scene::interaction::{copy_id, linear_id, parse_copy, parse_linear};
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("../🧫️fixtures/interaction-ids.json")).unwrap();
    for row in &rows {
        let key = row["key"].as_str().unwrap();
        let kind = row["kind"].as_str().unwrap();
        if matches!(kind, "copy" | "linear-copy") {
            let id = row["id"].as_str().unwrap();
            let copy = row["copy"].as_u64().unwrap() as u32;
            if kind == "copy" {
                assert_eq!(copy_id(id, copy), key);
                assert_eq!(parse_copy(key), Some((id, copy)));
                assert!(parse_linear(key).is_none());
            } else {
                assert_eq!(linear_id(id, copy), key);
                assert_eq!(parse_linear(key), Some((id, copy)));
                assert!(parse_copy(key).is_none());
            }
        } else {
            assert!(parse_copy(key).is_none());
            assert!(parse_linear(key).is_none());
        }
    }
    let mut document = document();
    let part_id = rows[0]["id"].as_str().unwrap();
    let stock_id = rows[1]["id"].as_str().unwrap();
    let previous_part = std::mem::replace(&mut document.parts[0].id, part_id.into());
    let previous_stock = std::mem::replace(&mut document.stock[0].id, stock_id.into());
    for row in &mut document.placements {
        if row.part_id == previous_part { row.part_id = part_id.into(); }
        if row.stock_id == previous_stock { row.stock_id = stock_id.into(); }
    }
    let copy_key = rows[0]["key"].as_str().unwrap();
    let stock_key = rows[1]["key"].as_str().unwrap();
    let topology = panels::artifact::interaction_topology(&document);
    let nodes = &topology.domains[panels::artifact::DOMAIN].ordered;
    for (key, kind) in [(copy_key, "instance"), (stock_key, "stock")] {
        assert_eq!(nodes.iter().filter(|node| node.id == key && node.granularity == kind).count(), 1);
    }
    assert!(matches!(panels::inspection::inspected(&document, &[copy_key.into()]), panels::inspection::Inspected::Copies(_)));
    assert!(matches!(panels::inspection::inspected(&document, &[stock_key.into()]), panels::inspection::Inspected::Stock(id) if id == stock_id));
    let selected = operations::targets(&document, &[copy_key.into()]);
    assert_eq!(selected.len(), 1);
    assert_eq!(selected[0].key().to_string(), stock_key);
    assert!(operations::targets(&document, &[stock_key.into()]).is_empty());
}

#[test]
fn every_action_maps_to_the_command_with_its_own_id() {
    for id in NEST_2D_RETAINED_TOOL_IDS {
        let command = Nest2dEditor::command_from_action(id, &mut None::<DslValue>, &mut None).unwrap_or_else(|error| panic!("{id}: {error:?}"));
        assert_eq!(nest2d_command_id(&command), *id);
    }
    assert_eq!(NEST_2D_ACTIONS.len(), NEST_2D_RETAINED_TOOL_IDS.len());
}

#[test]
fn every_keybinding_names_a_declared_action_once_per_chord() {
    let mut chords = std::collections::BTreeSet::new();
    for (chord, action) in KEYBINDINGS {
        assert!(chords.insert(chord), "{chord} bound twice");
        assert!(NEST_2D_RETAINED_TOOL_IDS.contains(action), "{action}");
    }
}

#[test]
fn a_nudge_moves_the_selection_as_one_move_mutation() {
    let outcome = run(&Nest2dEditorCommand::Nudge { direction: "right".into(), far: true }, &document(), &Nest2dTransient::default(), &["copy:a#0".into(), "copy:b#0".into()]).unwrap();
    assert_eq!(outcome.emit.artifact_mutations.len(), 1);
    let Nest2dMutation::ChangeCopyStates(batch) = &outcome.emit.artifact_mutations[0] else { panic!("expected guarded moves") };
    let moved = test_placement_changes(batch);
    assert_eq!(moved.changes.iter().map(|change| change.replacement.as_ref().unwrap().pose.x).collect::<Vec<_>>(), vec![10.0, 15.0]);
}

#[test]
fn a_drag_on_the_canvas_holds_then_drops_and_pins() {
    let document = document();
    let fit = scene::project(&document, &[]).fit;
    let [x, y] = fit.canvas([1.0, 1.0]);
    let pressed = run(&Nest2dEditorCommand::CanvasPointerDown { x, y, shift: false, command: false }, &document, &Nest2dTransient::default(), &[]).unwrap();
    assert!(pressed.emit.artifact_mutations.is_empty(), "a press writes nothing durable");
    assert_eq!(pressed.presence, vec![Nest2dPresenceMutation::SetHeld { keys: vec!["copy:a#0".into()] }]);
    let held = Nest2dTransient { drag_keys: vec!["copy:a#0".into()], drag_from: vec![1.0, 1.0], drag_to: vec![1.0, 1.0], ..Nest2dTransient::default() };
    let [x, y] = fit.canvas([61.0, 31.0]);
    let released = run(&Nest2dEditorCommand::CanvasPointerUp { x, y, cancelled: false }, &document, &held, &["copy:a#0".into()]).unwrap();
    let [Nest2dMutation::ChangeCopyStates(batch)] = released.emit.artifact_mutations.as_slice() else { panic!("expected a guarded drop") };
        let change = test_placement_change(&batch.changes[0]);
    assert_eq!(change.expected.as_ref(), document.placements.iter().find(|row| row.key().to_string() == "a#0"));
    assert!(change.replacement.as_ref().unwrap().pinned);
    let cancelled = run(&Nest2dEditorCommand::CanvasPointerUp { x, y, cancelled: true }, &document, &held, &["copy:a#0".into()]).unwrap();
    assert!(cancelled.emit.artifact_mutations.is_empty());
}

#[test]
fn switching_tools_releases_held_presence_without_writing_placements() {
    let held = Nest2dTransient { drag_keys: vec!["copy:a#0".into()], drag_from: vec![1.0, 1.0], drag_to: vec![2.0, 2.0], ..Default::default() };
    let outcome = run(&Nest2dEditorCommand::SetTool { tool: "measure".into() }, &document(), &held, &["copy:a#0".into()]).unwrap();
    assert!(outcome.emit.artifact_mutations.is_empty());
    assert_eq!(outcome.presence, vec![Nest2dPresenceMutation::SetHeld { keys: Vec::new() }]);
}

#[test]
fn live_copy_can_be_hovered_selected_and_pinned() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🛠️tools/live-placement.json")).unwrap();
    let row: Nest2dPlacement = semio_framework_pack_json::from_json_str(&fixture["placement"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let key = fixture["key"].as_str().unwrap().to_string();
    let document = document();
    let config = Nest2dConfig::default();
    let transient = Nest2dTransient::default();
    let preview = vec![row.clone()];
    let selection = vec![key.clone()];
    let session = Session { document: &document, config: &config, transient: &transient, selection: &selection, held_reservations: &[], preview: &preview, linear: None, linear_provisional: false, nest_run: None, window_id: Some("window"), locale: Some(Locale::En) };
    let fit = scene::project(&document, &preview).fit;
    let [x, y] = fit.canvas([fixture["point"][0].as_f64().unwrap(), fixture["point"][1].as_f64().unwrap()]);
    let hover = dispatch(&Nest2dEditorCommand::CanvasPointerMove { x, y }, &session).unwrap();
    assert!(matches!(&hover.presence[0], Nest2dPresenceMutation::SetPointer { hovered, .. } if hovered == &key));
    let press = dispatch(&Nest2dEditorCommand::CanvasPointerDown { x, y, shift: false, command: false }, &session).unwrap();
    assert_eq!(press.presence, vec![Nest2dPresenceMutation::SetHeld { keys: selection.clone() }]);
    let pinned = dispatch(&Nest2dEditorCommand::Pin { keys: Vec::new() }, &session).unwrap();
    let [Nest2dMutation::ChangeCopyStates(batch)] = pinned.emit.artifact_mutations.as_slice() else { panic!("expected a guarded placement") };
        let change = test_placement_change(&batch.changes[0]);
    assert_eq!(change.expected, None);
    assert_eq!(change.replacement, Some(Nest2dPlacement { pinned: true, ..row }));
}

#[test]
fn fields_are_validated_before_a_mutation_is_written() {
    let document = document();
    let change = |field: &str, value: &str| run(&Nest2dEditorCommand::ChangePart { id: "a".into(), field: field.into(), value: value.into(), expected_value: None }, &document, &Nest2dTransient::default(), &[]);
    let edited = change("priority", "5").unwrap();
    assert!(matches!(edited.emit.artifact_mutations.as_slice(), [Nest2dMutation::ChangePart(ChangePart { edit: crate::schema::mutations::change_part::PartFieldEdit::Priority { replacement: 5, .. }, .. })]));
    assert_eq!(change("quantity", "5").unwrap().emit.artifact_mutations.len(), 1);
    assert_eq!(change("quantity", "3").unwrap().emit.artifact_mutations.len(), 0, "unchanged writes nothing");
    assert!(change("quantity", "0").is_err());
    assert!(change("orientation", "sideways").is_err());
    assert_eq!(parse_orientation("list:0,180").unwrap(), Nest2dOrientation::List(Nest2dListOrientation { degrees: vec![0.0, 180.0] }));
}

#[test]
fn a_report_export_needs_a_language() {
    let document = document();
    let config = Nest2dConfig::default();
    let transient = Nest2dTransient::default();
    let session = Session { document: &document, config: &config, transient: &transient, selection: &[], held_reservations: &[], preview: &[], linear: None, linear_provisional: false, nest_run: None, window_id: None, locale: None };
    assert!(dispatch(&Nest2dEditorCommand::ExportReport { format: "txt".into(), language: String::new() }, &session).is_err());
    assert!(dispatch(&Nest2dEditorCommand::ExportReport { format: "txt".into(), language: "de".into() }, &session).is_ok());
}

#[test]
fn linear_report_export_uses_complete_frame_and_refuses_partial_or_large_idle() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/linear-report-export.json")).unwrap();
    let mut document = document();
    let plan = semio_framework_pack_json::from_json_str(&fixture["linear"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    document.rules.linear = Some(plan);
    let mut frame = crate::inferences::linear::solve(document.rules.linear.as_ref().unwrap(), &mut || false).unwrap().unwrap();
    frame.placements[0].distance = fixture["displayedFirstDistance"].as_f64().unwrap();
    frame.placements[0].translation[0] = 0.5;
    let (_, _, json) = exchange::export_report(&document, "json", "en", None, Some(&frame)).unwrap();
    let exported: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(exported["placements"][0]["distanceMm"], fixture["displayedFirstDistance"]);
    let mut incomplete = frame.clone();
    incomplete.unplaced.clear();
    assert!(exchange::export_report(&document, "json", "en", None, Some(&incomplete)).is_err());
    let mut duplicate = frame.clone();
    duplicate.unplaced.push(frame.placements[0].instance.clone());
    assert!(exchange::export_report(&document, "json", "en", None, Some(&duplicate)).is_err());
    let mut stale = document.clone();
    stale.rules.linear.as_mut().unwrap().curve[1][1] = 1.0;
    assert!(exchange::export_report(&stale, "json", "en", None, Some(&frame)).is_err());
    let mut pinned = document.clone();
    pinned.rules.linear.as_mut().unwrap().elements[0].pinned_distance = Some(1.5);
    assert!(exchange::export_report(&pinned, "json", "en", None, Some(&frame)).is_err());
    let mut spaced = document.clone();
    spaced.rules.linear.as_mut().unwrap().gap = 0.6;
    assert!(exchange::export_report(&spaced, "json", "en", None, Some(&frame)).is_err());
    let plan = document.rules.linear.as_mut().unwrap();
    let original = plan.elements[0].clone();
    plan.elements = (0..129).map(|copy| { let mut e = original.clone(); e.copy = copy; e }).collect();
    assert!(exchange::export_report(&document, "json", "en", None, None).is_err());
    let complete = crate::inferences::linear::solve(document.rules.linear.as_ref().unwrap(), &mut || false).unwrap().unwrap();
    assert!(exchange::export_report(&document, "json", "en", None, Some(&complete)).is_ok());
}

#[test]
fn report_export_uses_linear_preview_in_both_languages() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/linear-report-export.json")).unwrap();
    let schema: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/linear-report-export.schema.json")).unwrap();
    let mut document = document();
    document.rules.linear = Some(semio_framework_pack_json::from_json_str(&fixture["linear"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap());
    for (language, expected) in [("en", "Curve length: 10 mm"), ("de", "Kurvenlänge: 10 mm")] {
        let (_, _, json) = exchange::export_report(&document, "json", language, None, None).unwrap();
        let report: serde_json::Value = serde_json::from_str(&json).unwrap();
        for key in schema["required"].as_array().unwrap() {
            assert!(report.get(key.as_str().unwrap()).is_some(), "missing {key}");
        }
        assert_eq!(report.as_object().unwrap().len(), schema["properties"].as_object().unwrap().len());
        assert_eq!(report["mode"], "linear");
        assert_eq!(report["metrics"], fixture["metrics"]);
        assert_eq!(report["unplaced"], fixture["unplaced"]);
        assert_eq!(report["placements"][0]["distanceMm"].as_f64(), Some(1.5));
        assert_eq!(report["placements"][1]["distanceMm"].as_f64(), Some(5.0));
        assert!((report["placements"][1]["angleRadians"].as_f64().unwrap() - std::f64::consts::FRAC_PI_2).abs() < 1e-6);
        assert!(report.get("sheets").is_none());
        let (_, _, text) = exchange::export_report(&document, "txt", language, None, None).unwrap();
        assert!(text.contains(expected), "{text}");
    }
    document.rules.linear.as_mut().unwrap().curve.clear();
    assert!(exchange::export_report(&document, "json", "en", None, None).is_err());
}

#[test]
fn a_json_import_replaces_the_document_once() {
    let next = document();
    let content = semio_framework_pack_json::to_json_string(&next);
    let command = Nest2dEditorCommand::ImportDocument { format: "json".into(), content };
    let empty = Nest2dSnapshot::default();
    assert_eq!(run(&command, &empty, &Nest2dTransient::default(), &[]).unwrap().emit.artifact_mutations.len(), 1);
    assert_eq!(run(&command, &next, &Nest2dTransient::default(), &[]).unwrap().emit.artifact_mutations.len(), 0);
}

#[test]
fn a_press_on_the_knob_starts_a_turn_and_the_release_writes_one_mutation() {
    let document = document();
    let fit = scene::project(&document, &[]).fit;
    let selection = vec!["copy:a#1".to_string()];
    let handle = scene::rotate_handle(&scene::shapes(&document), &selection.iter().filter_map(|id| operations::parse_instance(id)).collect(), fit.scale).expect("a handle");
    let [x, y] = fit.canvas(handle.knob);
    let pressed = run(&Nest2dEditorCommand::CanvasPointerDown { x, y, shift: false, command: false }, &document, &Nest2dTransient::default(), &selection).unwrap();
    assert!(pressed.emit.artifact_mutations.is_empty());
    let [Nest2dTransientMutation::SetGesture(gesture), ..] = pressed.transient.as_slice() else { panic!("expected a gesture") };
    assert_eq!(gesture.turn, handle.pivot.to_vec());
    let held = Nest2dTransient { drag_keys: gesture.drag_keys.clone(), drag_from: gesture.drag_from.clone(), drag_to: gesture.drag_to.clone(), turn: gesture.turn.clone(), ..Nest2dTransient::default() };
    let [x, y] = fit.canvas([handle.pivot[0] - 10.0, handle.pivot[1]]);
    let released = run(&Nest2dEditorCommand::CanvasPointerUp { x, y, cancelled: false }, &document, &held, &selection).unwrap();
    let [Nest2dMutation::ChangeCopyStates(batch)] = released.emit.artifact_mutations.as_slice() else { panic!("expected guarded move") };
        let moved = test_placement_change(&batch.changes[0]);
    assert_eq!(moved.replacement.as_ref().unwrap().pose.angle, 90.0);
}

#[test]
fn a_part_dropped_from_the_parts_window_is_placed_under_the_pointer() {
    let document = document();
    let world = scene::project(&document, &[]).fit.canvas([70.0, 30.0]);
    let command = Nest2dEditorCommand::CanvasDrop { x: world[0] + 400.0, y: world[1] + 300.0, width: 800.0, height: 600.0, data: r#"{"partId":"a"}"#.into() };
    let outcome = run(&command, &document, &Nest2dTransient::default(), &[]).unwrap();
    let [Nest2dMutation::ChangeCopyStates(batch)] = outcome.emit.artifact_mutations.as_slice() else { panic!("expected one placement") };
        let change = test_placement_change(&batch.changes[0]);
    let placed = change.replacement.as_ref().unwrap();
    assert!(change.expected.is_none());
    assert_eq!((placed.part_id.as_str(), placed.copy, placed.pinned), ("a", 2, true));
    let foreign = Nest2dEditorCommand::CanvasDrop { x: 0.0, y: 0.0, width: 800.0, height: 600.0, data: "{}".into() };
    assert!(run(&foreign, &document, &Nest2dTransient::default(), &[]).is_err());
}

#[test]
fn keyboard_placement_uses_named_stock_coordinates_and_selects_the_copy() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🛠️tools/placement.json")).unwrap();
    let mut args = Some(semio_framework_pack_json::from_json_str::<DslValue>(&fixture["args"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap());
    let command = Nest2dEditor::command_from_action("place-part", &mut args, &mut None).unwrap();
    let mut document = document();
    document.stock[0].quantity = u32::try_from(fixture["stockQuantity"].as_u64().unwrap()).unwrap();
    let outcome = run(&command, &document, &Nest2dTransient::default(), &[]).unwrap();
    let [Nest2dMutation::ChangeCopyStates(batch)] = outcome.emit.artifact_mutations.as_slice() else { panic!("expected one placement") };
        let change = test_placement_change(&batch.changes[0]);
    assert!(change.expected.is_none());
    let placement = change.replacement.as_ref().unwrap();
    assert_eq!(placement.stock_id, fixture["args"]["stock"].as_str().unwrap());
    assert_eq!(u64::from(placement.stock_copy) + 1, fixture["args"]["sheet"].as_u64().unwrap());
    assert!(placement.pinned);
    assert_eq!(serde_json::json!([placement.pose.x, placement.pose.y]), fixture["expectedOrigin"]);
    assert_eq!(outcome.presence, vec![Nest2dPresenceMutation::SetSelection { keys: vec![fixture["selected"].as_str().unwrap().into()] }]);
}

#[test]
fn a_waiting_copy_can_be_selected_and_placed_by_number() {
    let source = include_str!("../🧫️fixtures/🛠️tools/exact-placement.json");
    let fixture: serde_json::Value = serde_json::from_str(source).unwrap();
    let mut document = document();
    let id = fixture["part"].as_str().unwrap();
    document.parts.iter_mut().find(|row| row.id == id).unwrap().quantity = fixture["partQuantity"].as_u64().unwrap() as u32;
    let key = format!("copy:{id}#{}", fixture["copyIndex"]);
    let selected = vec![key.clone()];
    let topology = panels::artifact::interaction_topology(&document);
    assert!(topology.domains[panels::artifact::DOMAIN].ordered.iter().any(|node| node.id == key));
    assert!(matches!(panels::inspection::inspected(&document, &selected), panels::inspection::Inspected::Waiting(_)));
    let args = |copy| {
        let values = serde_json::json!({"id": id, "stock": fixture["stock"], "copy": copy, "x": fixture["point"][0], "y": fixture["point"][1]});
        Some(semio_framework_pack_json::from_json_str::<DslValue>(&values.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap())
    };
    let transient = Nest2dTransient::default();
    let command = Nest2dEditor::command_from_action("place-part", &mut args(&fixture["copyNumber"]), &mut None).unwrap();
    let result = run(&command, &document, &transient, &selected).unwrap();
    let [Nest2dMutation::ChangeCopyStates(batch)] = result.emit.artifact_mutations.as_slice() else { panic!("expected placement") };
        let change = test_placement_change(&batch.changes[0]);
    assert!(change.expected.is_none());
    let placed = change.replacement.as_ref().unwrap();
    assert_eq!(placed.copy, fixture["copyIndex"].as_u64().unwrap() as u32);
    assert_eq!(result.presence, vec![Nest2dPresenceMutation::SetSelection { keys: selected.clone() }]);
    let point = [fixture["point"][0].as_f64().unwrap(), fixture["point"][1].as_f64().unwrap()];
    let world = scene::project(&document, &[]).fit.canvas(point);
    let data = serde_json::json!({"partId": id, "copy": fixture["copyNumber"].to_string()}).to_string();
    let drop = Nest2dEditorCommand::CanvasDrop { x: world[0] + 400.0, y: world[1] + 300.0, width: 800.0, height: 600.0, data };
    let dropped = run(&drop, &document, &transient, &selected).unwrap();
    let [Nest2dMutation::ChangeCopyStates(batch)] = dropped.emit.artifact_mutations.as_slice() else { panic!("expected dropped copy") };
        let dropped_change = test_placement_change(&batch.changes[0]);
    assert!(dropped_change.expected.is_none());
    assert_eq!(dropped_change.replacement.as_ref().unwrap().copy, placed.copy);
    assert_eq!(dropped.presence, result.presence);
    let invalid = Nest2dEditor::command_from_action("place-part", &mut args(&fixture["invalidCopyNumber"]), &mut None).unwrap();
    assert!(run(&invalid, &document, &transient, &selected).is_err());
    document.placements.push(placed.clone());
    assert!(run(&command, &document, &transient, &selected).is_err());
}

#[test]
fn the_file_picker_answers_with_the_import_action_and_the_file_name_names_the_format() {
    let outcome = run(&Nest2dEditorCommand::RequestImport { format: String::new() }, &document(), &Nest2dTransient::default(), &[]).unwrap();
    let [semio_framework::kernel::Effect::RequestFileOpen { import_action, accept, .. }] = outcome.emit.effects.as_slice() else { panic!("expected a picker") };
    assert_eq!(import_action, "import-document");
    for extension in [".json", ".svg", ".dxf", ".csv"] {
        assert!(accept.contains(extension), "{accept}");
    }
    let mut args = None::<DslValue>;
    let picked = semio_framework_pack_json::object([("payload".into(), semio_framework_pack_json::Value::String("text".into())), ("name".into(), semio_framework_pack_json::Value::String("part.SVG".into()))]);
    args.replace(semio_framework_pack_json::to_dsl_value(&picked));
    let command = Nest2dEditor::command_from_action("import-document", &mut args, &mut None).unwrap();
    assert_eq!(command, Nest2dEditorCommand::ImportDocument { format: "svg".into(), content: "text".into() });
}

#[test]
fn every_ephemeral_change_rides_a_declared_publication_lane() {
    use semio_plugin::{ArtifactOwnedToolJobFactory, ArtifactToolPublicationLane};
    let document = document();
    let [x, y] = scene::project(&document, &[]).fit.canvas([1.0, 1.0]);
    let selection = vec!["copy:a#0".to_string()];
    let commands = [
        Nest2dEditorCommand::CanvasPointerDown { x, y, shift: false, command: false },
        Nest2dEditorCommand::CanvasPointerMove { x, y },
        Nest2dEditorCommand::CanvasPointerUp { x, y, cancelled: false },
        Nest2dEditorCommand::SelectStep { forward: true },
        Nest2dEditorCommand::SelectStep { forward: false },
        Nest2dEditorCommand::CancelGesture,
        Nest2dEditorCommand::CanvasDragLeave,
        Nest2dEditorCommand::SetTool { tool: "transform".into() },
        Nest2dEditorCommand::SetTool { tool: "measure".into() },
    ];
    let held = Nest2dTransient { drag_keys: selection.clone(), drag_from: vec![1.0, 1.0], drag_to: vec![1.0, 1.0], ..Nest2dTransient::default() };
    for command in &commands {
        let outcome = run(command, &document, &held, &selection).unwrap();
        let id = nest2d_command_id(command);
        let lanes = <Nest2dRetainedCommandJobFactory as ArtifactOwnedToolJobFactory>::PUBLICATION_CONTRACTS.iter().find(|contract| contract.tool_id == id).expect("a contract").lanes;
        assert!(outcome.presence.is_empty() || lanes.contains(&ArtifactToolPublicationLane::Presence), "{id}");
        assert!(outcome.transient.is_empty() || lanes.contains(&ArtifactToolPublicationLane::Transient), "{id}");
    }
}

#[semio_framework_async_macros::async_test]
async fn every_declared_action_has_a_handler() {
    semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::EditorApp<Nest2dEditor>>(create_nest2d_editor).await;
}

#[path = "../../../../../../../../../🧪️tests/🪢️app-run/🦀️.rs"]
mod app_run;

/// 🗄️ 48 cabinet panels: a layout of several provisional operations.
#[semio_framework_async_macros::async_test]
async fn a_finalized_run_is_one_history_entry_in_the_mounted_editor() {
    let mut document = crate::examples::cabinet_panels::document();
    document.rules.work_limit = Some(400);
    let copies = document.parts.iter().map(|part| part.quantity as usize).sum();
    let run = app_run::NestAppRun::<semio_plugin::EditorApp<Nest2dEditor>> {
        manifest: || semio_plugin::App { definition: create_nest2d_editor(), examples: Vec::new() },
        window: "layout-1",
        window_kind: modes::edit::windows::layout::WINDOW,
        load: Nest2dEditorCommand::ImportDocument { format: "json".into(), content: semio_framework_pack_json::to_json_string(&document) },
        start: Nest2dEditorCommand::NestStart,
        placed: |document| document.placements.len(),
        expected: copies,
    };
    app_run::assert_run_is_one_history_entry(run, 9_200).await;
}

fn tools_fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🛠️tools/🔣️.json")).expect("tool fixture")
}

#[test]
fn the_tool_the_shell_armed_outranks_the_stored_one() {
    for row in tools_fixture()["armed"].as_array().expect("rows") {
        let stored = Nest2dConfig { active_tool: row["stored"].as_str().expect("stored").into(), ..Nest2dConfig::default() };
        assert_eq!(armed(&stored, row["shell"].as_str()).active_tool, row["active"].as_str().expect("active"), "{row}");
    }
}

#[test]
fn a_click_with_the_pin_tool_toggles_the_pin_and_drags_nothing() {
    let document = document();
    let config = Nest2dConfig { active_tool: "pin".into(), ..Nest2dConfig::default() };
    let transient = Nest2dTransient::default();
    let session = Session { document: &document, config: &config, transient: &transient, selection: &[], held_reservations: &[], preview: &[], linear: None, linear_provisional: false, nest_run: None, window_id: Some("window"), locale: Some(Locale::En) };
    let [x, y] = scene::project(&document, &[]).fit.canvas([1.0, 1.0]);
    let pressed = dispatch(&Nest2dEditorCommand::CanvasPointerDown { x, y, shift: false, command: false }, &session).unwrap();
    assert!(pressed.presence.is_empty() && pressed.emit.artifact_mutations.is_empty());
    let released = dispatch(&Nest2dEditorCommand::CanvasPointerUp { x, y, cancelled: false }, &session).unwrap();
    assert_eq!(released.emit.artifact_mutations.len(), 1);
}

#[test]
fn a_file_the_host_sends_in_chunks_imports_as_the_whole_file() {
    use semio_framework::kernel::{import_chunk_arguments, ImportArguments, ImportChunk, ImportStaging, IMPORT_STAGING_MAXIMUM_BYTES};
    let pieces = ["0\nSECTION\n", "2\nENTITIES — ü\n", "0\nEOF\n"];
    let admit = |staging: &mut ImportStaging, payload: String, chunk: usize, chunk_count: usize| staging.admit_args(Some(&import_chunk_arguments("part.dxf", &ImportChunk { payload, chunk, chunk_count }, None)), IMPORT_STAGING_MAXIMUM_BYTES).expect("admitted");
    let command = |arguments: ImportArguments| {
        let ImportArguments::Whole(arguments) = arguments else { panic!("expected the whole file") };
        Nest2dEditor::command_from_action("import-document", &mut Some(arguments), &mut None).expect("command")
    };
    let mut staging = ImportStaging::default();
    for (chunk, piece) in pieces.iter().enumerate().take(pieces.len() - 1) {
        assert!(matches!(admit(&mut staging, piece.to_string(), chunk, pieces.len()), ImportArguments::Staged { .. }));
    }
    let last = admit(&mut staging, pieces[2].into(), 2, pieces.len());
    assert_eq!(command(last), command(admit(&mut ImportStaging::default(), pieces.concat(), 0, 1)));
}

#[test]
fn the_add_tools_create_a_sheet_and_a_part_on_the_canvas() {
    let document = document();
    let fit = scene::project(&document, &[]).fit;
    let release = |tool: &str, from: [f64; 2], to: [f64; 2]| {
        let config = Nest2dConfig { active_tool: tool.into(), ..Nest2dConfig::default() };
        let transient = Nest2dTransient { measure: from.to_vec(), ..Nest2dTransient::default() };
        let session = Session { document: &document, config: &config, transient: &transient, selection: &[], held_reservations: &[], preview: &[], linear: None, linear_provisional: false, nest_run: None, window_id: Some("window"), locale: Some(Locale::En) };
        let [x, y] = fit.canvas(to);
        dispatch(&Nest2dEditorCommand::CanvasPointerUp { x, y, cancelled: false }, &session).unwrap().emit.artifact_mutations
    };
    let sheet = release("add-stock", [0.0, 0.0], [600.0, 400.0]);
    assert!(matches!(sheet.as_slice(), [Nest2dMutation::CreateStock(_)]), "{sheet:?}");
    let part = release("add-part", [1.0, 1.0], [1.0, 1.0]);
    assert!(matches!(part.first(), Some(Nest2dMutation::CreatePart(_))), "{part:?}");
}


#[test]
fn an_outline_point_drag_keeps_its_authored_source_and_frozen_sheet_mapping() {
    use semio_s_artifact_nest_2d::schema::snapshot::{Nest2dContour, Nest2dLineSegment, Nest2dSegment, Nest2dStockOutline};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../📌️panels/🔍️inspection/🧪️tests/🧫️fixtures/outline-point.json")).unwrap();
    let point = |value: &serde_json::Value| [value[0].as_f64().unwrap(), value[1].as_f64().unwrap()];
    let points = fixture["points"].as_array().unwrap();
    let mut document = document();
    let mut stock = document.stock[0].clone();
    stock.id = fixture["stockId"].as_str().unwrap().into();
    stock.outline = Nest2dStockOutline::Contour(Nest2dContour {
        start: point(&points[0]), segments: points[1..].iter().map(|value| Nest2dSegment::Line(Nest2dLineSegment { to: point(value) })).collect(),
    });
    let config = Nest2dConfig { active_tool: tools::transform::TOOL_ID.into(), ..Default::default() };
    let stock_target = format!("stock:{}", stock.id);
    let anchor_target = fixture["selection"].as_str().unwrap().to_owned();
    document.stock.push(stock);
    let projection = scene::project(&document, &[]);
    let sheet = projection.sheets.iter().find(|sheet| sheet.stock == document.stock.len() - 1).unwrap();
    let canvas = |local: [f64; 2]| projection.fit.canvas([local[0] + sheet.offset[0], local[1] + sheet.offset[1]]);
    let [x, y] = canvas(point(&points[1]));
    let empty = Nest2dTransient::default();
    let selection = [stock_target];
    let session = Session { document: &document, config: &config, transient: &empty, selection: &selection, held_reservations: &[], preview: &[], linear: None, linear_provisional: false, nest_run: None, window_id: None, locale: Some(Locale::En) };
    let down = dispatch(&Nest2dEditorCommand::CanvasPointerDown { x, y, shift: false, command: false }, &session).unwrap();
    let [Nest2dTransientMutation::SetGesture(gesture), Nest2dTransientMutation::SetProjection(held)] = down.transient.as_slice() else { panic!("outline gesture and projection") };
    assert_eq!(gesture.drag_keys, [anchor_target.clone()]);
    assert!(down.emit.artifact_mutations.is_empty());
    let transient = Nest2dTransient { drag_keys: gesture.drag_keys.clone(), drag_linear_base: gesture.drag_linear_base.clone(), drag_from: gesture.drag_from.clone(), drag_to: gesture.drag_to.clone(), projection_stock: held.projection_stock.clone(), projection_copy: held.projection_copy.clone(), projection_fit: held.projection_fit.clone(), projection_offsets: held.projection_offsets.clone(), ..Default::default() };
    let mut latest = document.clone();
    latest.stock.last_mut().unwrap().cost += 5.0;
    if let Nest2dStockOutline::Rectangle(size) = &mut latest.stock[0].outline { size.width += 50.0; }
    let selection = [anchor_target];
    let live = Session { document: &latest, transient: &transient, selection: &selection, ..session };
    let expected = point(&fixture["expected"]);
    let [x, y] = canvas(expected);
    let moved = dispatch(&Nest2dEditorCommand::CanvasPointerMove { x, y }, &live).unwrap();
    assert!(moved.emit.artifact_mutations.is_empty());
    let released = dispatch(&Nest2dEditorCommand::CanvasPointerUp { x, y, cancelled: false }, &live).unwrap();
    let [Nest2dMutation::MoveStockAnchor(edit)] = released.emit.artifact_mutations.as_slice() else { panic!("one outline point edit") };
    for (coordinate, expected) in edit.edit.point.replacement.into_iter().zip(expected) { assert!((coordinate - expected).abs() < 1e-8); }
    assert!(edit.changed(latest.stock.last().unwrap()).is_ok());
    assert!(matches!(released.transient.last(), Some(Nest2dTransientMutation::SetProjection(cleared)) if cleared.projection_fit.is_empty()));
    let cancelled = dispatch(&Nest2dEditorCommand::CanvasPointerUp { x, y, cancelled: true }, &live).unwrap();
    assert!(cancelled.emit.artifact_mutations.is_empty());
}

#[test]
fn a_part_drops_on_the_candidate_sheet_under_the_held_pointer() {
    let mut document = document();
    document.stock[0].quantity = 3;
    let mut candidate = document.placements[0].clone();
    candidate.stock_copy = 1;
    let config = Nest2dConfig { camera_zoom: 1.0, camera_x: 0.0, camera_y: 0.0, snapping: false, ..Nest2dConfig::default() };
    let transient = Nest2dTransient::default();
    let projection = scene::project(&document, std::slice::from_ref(&candidate));
    let target = &projection.sheets[1];
    let [x, y] = projection.fit.canvas([target.offset[0] + 20.0, target.offset[1] + 20.0]);
    let (width, height) = (800.0, 600.0);
    let (x, y) = (x + width / 2.0, y + height / 2.0);
    let session = Session { document: &document, config: &config, transient: &transient, selection: &[], held_reservations: &[], preview: std::slice::from_ref(&candidate), linear: None, linear_provisional: false, nest_run: None, window_id: None, locale: None };
    let hover = dispatch(&Nest2dEditorCommand::CanvasDragOver { x, y, width, height }, &session).unwrap();
    let [Nest2dTransientMutation::SetGesture(gesture), Nest2dTransientMutation::SetProjection(held)] = hover.transient.as_slice() else { panic!("expected a held stock projection") };
    let transient = Nest2dTransient { drop: gesture.drop.clone(), projection_stock: held.projection_stock.clone(), projection_copy: held.projection_copy.clone(), projection_fit: held.projection_fit.clone(), projection_offsets: held.projection_offsets.clone(), ..Nest2dTransient::default() };
    candidate.stock_copy = 2;
    let session = Session { document: &document, config: &config, transient: &transient, selection: &[], held_reservations: &[], preview: std::slice::from_ref(&candidate), linear: None, linear_provisional: false, nest_run: None, window_id: None, locale: None };
    let outcome = dispatch(&Nest2dEditorCommand::CanvasDrop { x, y, width, height, data: "{\"partId\":\"a\"}".into() }, &session).unwrap();
    let [Nest2dMutation::ChangeCopyStates(batch)] = outcome.emit.artifact_mutations.as_slice() else { panic!("expected one placement") };
        let change = test_placement_change(&batch.changes[0]);
    let placement = change.replacement.as_ref().unwrap();
    assert_eq!(placement.stock_copy, 1);
    assert!((placement.pose.x - 10.0).abs() < 1e-9 && (placement.pose.y - 15.0).abs() < 1e-9);
    assert!(matches!(outcome.transient.last(), Some(Nest2dTransientMutation::SetProjection(cleared)) if cleared.projection_fit.is_empty()));
}

#[test]
fn waiting_stock_preview_and_drop_require_stock_material() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🛠️tools/drag-across-sheets.json")).unwrap();
    let document = document();
    let fit = scene::project(&document, &[]).fit;
    let pointer = &fixture["steps"].as_array().unwrap().last().unwrap()["pointer"];
    let [x, y] = fit.canvas([pointer[0].as_f64().unwrap(), pointer[1].as_f64().unwrap()]);
    let (x, y, width, height) = (x + 400.0, y + 300.0, 800.0, 600.0);
    let transient = Nest2dTransient::default();
    let over = run(&Nest2dEditorCommand::CanvasDragOver { x, y, width, height }, &document, &transient, &[]).unwrap();
    assert!(over.transient.iter().any(|mutation| matches!(mutation, Nest2dTransientMutation::SetGesture(gesture) if gesture.drop.is_empty())));
    for data in [r#"{"partId":"a"}"#, r#"{"partId":"a","copy":"3"}"#] {
        let released = run(&Nest2dEditorCommand::CanvasDrop { x, y, width, height, data: data.into() }, &document, &transient, &[]).unwrap();
        assert!(released.emit.artifact_mutations.is_empty());
        assert!(released.presence.is_empty());
    }
}

#[test]
fn duplicate_uses_current_preview_and_preserves_waiting_copies() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/part-duplicate-preview.json")).unwrap();
    let document = document();
    let id = fixture["part"].as_str().unwrap();
    let preview_copy = fixture["previewCopy"].as_u64().unwrap() as u32;
    let waiting_copy = fixture["waitingCopy"].as_u64().unwrap() as u32;
    let mut preview = document.placements.iter().find(|row| row.part_id == id && row.copy == preview_copy).unwrap().clone();
    preview.pose.x = fixture["previewX"].as_f64().unwrap();
    let config = Nest2dConfig::default();
    let transient = Nest2dTransient::default();
    let selection = vec![scene::interaction::copy_id(id, preview_copy), scene::interaction::copy_id(id, waiting_copy)];
    let session = Session { document: &document, config: &config, transient: &transient, selection: &selection, held_reservations: &[], preview: std::slice::from_ref(&preview), linear: None, linear_provisional: false, nest_run: None, window_id: Some("window"), locale: Some(Locale::En) };
    let result = dispatch(&Nest2dEditorCommand::Duplicate { keys: Vec::new() }, &session).unwrap();
    let [Nest2dMutation::SetPartQuantity(change)] = result.emit.artifact_mutations.as_slice() else { panic!("expected one atomic part edit") };
    assert_eq!(change.quantity, fixture["expectedQuantity"].as_u64().unwrap() as u32);
    assert_eq!(change.restore.len(), 1);
    assert_eq!(change.restore[0].copy, change.expected);
    assert_eq!(change.restore[0].pose.x, preview.pose.x + fixture["offset"].as_f64().unwrap());
    let next = change.successor::<Nest2dMutation>(&document).unwrap();
    assert!(next.placements.iter().any(|row| row.part_id == id && row.copy == change.expected));
    assert!(!next.placements.iter().any(|row| row.part_id == id && row.copy == change.expected + 1));
}

#[test]
fn part_commands_address_the_kind_of_a_selected_planar_copy() {
    let document = document();
    let part = &document.parts[0];
    let selected = [scene::interaction::copy_id(&part.id, 0)];
    let transient = Nest2dTransient::default();
    let delete = Nest2dEditorCommand::DeletePart { id: String::new() };
    let changed = run(&delete, &document, &transient, &selected).unwrap();
    let [Nest2dMutation::DeletePart(operation)] = changed.emit.artifact_mutations.as_slice() else { panic!("expected one kind deletion") };
    assert_eq!(operation.id, part.id);
    assert!(run(&delete, &document, &transient, &[scene::interaction::copy_id(&part.id, part.quantity)]).is_err());
}

#[test]
fn active_inventory_removal_checks_the_authored_kind_and_affected_rows() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/live-inventory-delete.json")).unwrap();
    let mut document = document();
    let part_id = document.placements[0].part_id.clone();
    let kind = document.parts.iter_mut().find(|row| row.id == part_id).unwrap();
    let waiting_copy = kind.quantity;
    kind.quantity += 1;
    let placed = &document.placements[0];
    let config = Nest2dConfig::default();
    let transient = Nest2dTransient::default();
    let mut preview = placed.clone();
    preview.pose.x += 5.0;
    let session = Session {
        document: &document, config: &config, transient: &transient, selection: &[],
        preview: std::slice::from_ref(&preview), linear: None, linear_provisional: false,
        nest_run: Some(tools::nest::RunKind::Nest), window_id: None, locale: Some(Locale::En),
    };
    for case in fixture["cases"].as_array().unwrap() {
        let part = case["target"] == "part";
        let command = if part { Nest2dEditorCommand::DeletePart { id: placed.part_id.clone() } }
            else { Nest2dEditorCommand::DeleteStock { id: placed.stock_id.clone() } };
        let outcome = dispatch(&command, &session).unwrap();
        let [mutation] = outcome.emit.artifact_mutations.as_slice() else { panic!("expected one guarded inventory deletion") };
        let mut current = document.clone();
        match case["changed"].as_str().unwrap() {
            "unchanged" => {}
            "kind" if part => { current.parts.iter_mut().find(|row| row.id == placed.part_id).unwrap().label = Some("Changed by a peer".into()); }
            "kind" => { current.stock.iter_mut().find(|row| row.id == placed.stock_id).unwrap().label = Some("Changed by a peer".into()); }
            "placement" => current.placements[0].pose.x += 10.0,
            "reservation" => {
                let key = Nest2dInstanceKey { part_id: placed.part_id.clone(), copy: waiting_copy };
                current.waiting_reservations.push(key);
                current.waiting_reservations.sort();
            }
            change => panic!("unexpected case {change}"),
        }
        let applied = protocol::apply_mutation(&current, mutation).is_ok();
        assert_eq!(applied, case["allowed"].as_bool().unwrap(), "{case}");
    }
}

#[test]
fn unplace_refuses_solver_only_and_guards_authored_group() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/live-unplace-guard.json")).unwrap();
    let live: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🛠️tools/live-placement.json")).unwrap();
    let preview: Nest2dPlacement = semio_framework_pack_json::from_json_str(&live["placement"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let document = document();
    let config = Nest2dConfig::default();
    let transient = Nest2dTransient::default();
    let selection = vec![fixture["preview"].as_str().unwrap().to_string()];
    let session = Session { document: &document, config: &config, transient: &transient, selection: &selection, held_reservations: &[], preview: std::slice::from_ref(&preview), linear: None, linear_provisional: false, nest_run: None, window_id: Some("window"), locale: Some(Locale::En) };
    assert!(dispatch(&Nest2dEditorCommand::Unplace { keys: Vec::new() }, &session).is_err());
    let keys: Vec<_> = fixture["authored"].as_array().unwrap().iter().map(|value| value.as_str().unwrap().to_string()).collect();
    let session = Session { selection: &keys, ..session };
    let outcome = dispatch(&Nest2dEditorCommand::Unplace { keys: Vec::new() }, &session).unwrap();
    let [Nest2dMutation::ChangeCopyStates(copy_batch)] = outcome.emit.artifact_mutations.as_slice() else { panic!("expected one guarded group") };
    let batch = test_placement_changes(copy_batch);
    assert_eq!(batch.changes.len(), 2);
    assert!(batch.changes.iter().all(|change| change.expected.is_some() && change.replacement.is_none()));
    let mut peer = document.clone();
    peer.placements[1].pose.x = fixture["peerX"].as_f64().unwrap();
    assert!(protocol::apply_mutation(&peer, &outcome.emit.artifact_mutations[0]).is_err());
}

#[test]
fn waiting_selection_pins_and_unpins_with_guarded_copy_states() {
    use crate::mutations::change_copy_states::CopyState2d;
    let mut document = document();
    let part = &mut document.parts[0];
    let key = Nest2dInstanceKey { part_id: part.id.clone(), copy: part.quantity };
    part.quantity += 1;
    let selection = vec![operations::instance_target(&key)];
    let pin = run(&Nest2dEditorCommand::Pin { keys: vec![] }, &document, &Nest2dTransient::default(), &selection).unwrap();
    let [Nest2dMutation::ChangeCopyStates(batch)] = pin.emit.artifact_mutations.as_slice() else { panic!("expected copy state change") };
    assert_eq!(batch.changes[0].expected, CopyState2d::Waiting);
    assert_eq!(batch.changes[0].replacement, CopyState2d::Reserved);
    let mut peer = document.clone();
    peer.parts[0].label = Some("changed by peer".into());
    assert!(semio_os_kernel::apply_mutation(&peer, &pin.emit.artifact_mutations[0]).is_err());
    let (reserved, _) = semio_os_kernel::apply_mutation(&document, &pin.emit.artifact_mutations[0]).unwrap();
    assert!(reserved.waiting_reservations.contains(&key));
    let unpin = run(&Nest2dEditorCommand::Unpin { keys: vec![] }, &reserved, &Nest2dTransient::default(), &selection).unwrap();
    let [Nest2dMutation::ChangeCopyStates(batch)] = unpin.emit.artifact_mutations.as_slice() else { panic!("expected copy state change") };
    assert_eq!(batch.changes[0].expected, CopyState2d::Reserved);
    assert_eq!(batch.changes[0].replacement, CopyState2d::Waiting);
    assert!(semio_os_kernel::apply_mutation(&reserved, &pin.emit.artifact_mutations[0]).is_err());
}

fn test_placement_change(change: &crate::mutations::change_copy_states::CopyStateChange) -> crate::mutations::change_placement::ChangePlacement {
    use crate::mutations::change_copy_states::CopyState2d;
    let placed = |state: &CopyState2d| match state { CopyState2d::Placed { placement } => Some(placement.clone()), _ => None };
    crate::mutations::change_placement::ChangePlacement { expected: placed(&change.expected), replacement: placed(&change.replacement) }
}
fn test_placement_changes(batch: &crate::mutations::change_copy_states::ChangeCopyStates) -> crate::mutations::change_placements::ChangePlacements {
    crate::mutations::change_placements::ChangePlacements { changes: batch.changes.iter().map(test_placement_change).collect() }
}

fn layout_host_fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../../🎭️modes/✏️edit/🪟️windows/🗺️layout/🧪️tests/🧫️fixtures/🔣️.json")).expect("host input fixture")
}

/// 🖱️ The canvas host wires pointers, drops and the camera only for actions, never for commands, and a release that drops writes the document.
#[test]
fn the_layout_window_owns_every_action_its_host_sends() {
    let fixture = layout_host_fixture();
    let app = create_nest2d_editor();
    for row in fixture["hostActions"].as_array().expect("host actions") {
        let id = row["id"].as_str().expect("id");
        let kind = match row["kind"].as_str() {
            Some("mutation") => semio_plugin::ActionKind::Mutation,
            _ => semio_plugin::ActionKind::View,
        };
        let window = app.window_kinds.iter().find(|window| Some(window.id.as_str()) == fixture["windowKind"].as_str()).expect("window");
        assert_eq!(semio_plugin::resolve_window_actions(&app, window).into_iter().find(|action| action.id == id).map(|action| action.kind), Some(kind), "{id}");
        assert!(app.commands.iter().all(|command| command.id != id), "{id} is also a command");
    }
}

#[test]
fn the_host_camera_publication_is_read_from_its_nested_pose() {
    use semio_plugin::ArtifactEditor;
    let fixture = layout_host_fixture();
    let args = semio_framework_pack_json::parse(&fixture["setCamera"]["args"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("args");
    let mut args = Some(semio_framework_pack_json::to_dsl_value(&args));
    let command = Nest2dEditor::command_from_action("setCamera", &mut args, &mut None).expect("command");
    let camera: Vec<f64> = fixture["setCamera"]["camera"].as_array().expect("camera").iter().filter_map(serde_json::Value::as_f64).collect();
    assert_eq!(command, Nest2dEditorCommand::ChangeCamera { x: camera[0], y: camera[1], zoom: camera[2] });
}
