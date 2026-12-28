/// 📊️ Native pointer picks against the shared React grid fixture.

fn mounted_pick_grid(fixture: &serde_json::Value, offset: u32, editable: bool) -> (UiTree, NodeId) {
    use semio_ui_retained_tree::reconcile::{UiDocumentReconcileCursor, UiDocumentReconcileStep};
    use semio_ui_retained_tree::tree::UiDocumentTree;
    use ui_contract::{SurfaceId, UiDocumentLeaseHeader, UiNodeId, UiNodeRecord, UiRevision};
    let rows = fixture["rows"].as_array().unwrap();
    let materialized = fixture["cellChildren"].as_bool().unwrap_or(false);
    let layout = serde_json::json!({"kind":"stack","axis":"vertical","gap":"none","padding":{"all":"none"},"align":"stretch","justify":"start","grow":true,"wrap":false});
    let mut nodes = vec![serde_json::json!({
        "id":0,"key":"grid","component":{"type":"table","label":"Sheet1","columns":fixture["columns"],"interactionDomain":fixture["domain"],"granularity":fixture["granularity"],"window":{"total":offset + 3,"offset":offset,"rowExtent":"standard"},"columnWindow":{"total":offset + 3,"offset":offset,"rowExtent":"standard"},"frozenRows":fixture["frozenRows"],"frozenColumns":fixture["frozenColumns"]},
        "layout":layout,"style":{},"activity":"idle","accessibility":{},"children":[1,2,3],
        "bindings":[{"trigger":"activate","action":{"scope":fixture["controller"],"name":fixture["verb"],"version":1},"args":{"domainId":fixture["domain"]}}]
    })];
    for (index, row) in rows.iter().enumerate() {
        let children = if materialized { (0..3).map(|column| 4 + index * 3 + column).collect() } else if editable && index == 1 { vec![4, 5] } else { Vec::new() };
        let target = if fixture["activatable"].as_bool().unwrap_or(false) { serde_json::json!({"scope":"fixture.editor","version":1,"args":{},"activation":"open-row"}) } else { serde_json::Value::Null };
        nodes.push(serde_json::json!({"id":index + 1,"key":row["key"],"component":{"type":"tableRow","cells":row["cells"],"cellIds":row["cellIds"],"target":target},"children":children,"layout":{"kind":"leaf","width":"hug","height":"hug"},"style":{},"activity":"idle","accessibility":{}}));
    }
    if materialized {
        for (row_index, row) in rows.iter().enumerate() {
            for (column, value) in row["cells"].as_array().unwrap().iter().enumerate() {
                let component = if fixture["inputCell"].as_u64() == Some((row_index * 3 + column) as u64) { serde_json::json!({"type":"input","kind":"text","value":value,"commit":"blur"}) } else { serde_json::json!({"type":"text","value":value}) };
                nodes.push(serde_json::json!({"id":4 + row_index * 3 + column,"key":format!("cell-{column}"),"component":component,"layout":{"kind":"leaf","width":"hug","height":"hug"},"style":{},"activity":"idle","accessibility":{"label":"Cell"}}));
            }
        }
    } else if editable {
        nodes.push(serde_json::json!({"id":4,"key":"cell-a2","component":{"type":"text","value":"4"},"layout":{"kind":"leaf","width":"hug","height":"hug"},"style":{},"activity":"idle","accessibility":{}}));
        nodes.push(serde_json::json!({"id":5,"key":"cell-b2","component":{"type":"input","kind":"text","value":"5","commit":"blur"},"layout":{"kind":"leaf","width":"hug","height":"hug"},"style":{},"activity":"idle","accessibility":{"label":"B2"}}));
    }
    let header = UiDocumentLeaseHeader { generation: 1, surface: SurfaceId::try_from("grid.fixture").unwrap(), revision: UiRevision(fixture["revision"].as_u64().unwrap_or(1)), root: UiNodeId(0), layout_epoch: 0, node_count: nodes.len() };
    let mut document = UiDocumentTree::new(header).unwrap();
    for node in nodes { document.try_upsert_record(serde_json::from_value::<UiNodeRecord>(node).unwrap()).unwrap(); }
    let mut tree = UiTree::new();
    tree.publish_document(document);
    let mut cursor = UiDocumentReconcileCursor::default();
    cursor.rearm(1);
    let mut complete = false;
    for _ in 0..4096 {
        match tree.step_document_reconcile(&mut cursor, "grid.fixture", fixture["controller"].as_str().unwrap()) {
            UiDocumentReconcileStep::Pending => {},
            UiDocumentReconcileStep::Complete => { complete = true; break; },
            UiDocumentReconcileStep::Fault(fault) => panic!("grid reconcile: {fault:?}"),
        }
    }
    assert!(complete);
    let root = tree.root.unwrap();
    assert!(semio_ui_wgpu_mounted_layout::layout_tree_now(&mut tree, root, semio_ui_theme::Theme::default(), 800.0, 400.0));
    (tree, root)
}

fn grid_pick_commands(commands: &[UiCommand]) -> Vec<(String, Vec<String>)> {
    commands.iter().filter_map(|command| {
        let UiCommand::App { intent, .. } = command else { return None };
        if intent.action_name() != "interactionSelect" { return None; }
        let DslValue::Object(fields) = intent.input.as_ref()? else { return None };
        let text = |name: &str| fields.iter().find_map(|(key, value)| match value { DslValue::String(value) if key == name => Some(value.as_str()), _ => None });
        let targets: serde_json::Value = serde_json::from_str(text("targets")?).unwrap();
        assert_eq!(text("method"), Some("pick"));
        assert!(targets.as_array().unwrap().iter().all(|target| target["granularity"] == "cell"));
        assert_eq!(intent.args, Some(DslValue::Object(vec![("domainId".into(), DslValue::String("cells".into()))])));
        Some((text("merge")?.to_owned(), targets.as_array().unwrap().iter().map(|target| target["id"].as_str().unwrap().to_owned()).collect()))
    }).collect()
}

#[test]
fn native_frozen_pointer_uses_current_clipped_cells_and_contiguous_ranges() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let mut fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/📊️table-picks/🔣️.json")).unwrap();
    fixture["frozenRows"] = serde_json::json!(1);
    fixture["frozenColumns"] = serde_json::json!(1);
    fixture["cellChildren"] = serde_json::json!(true);
    fixture["columns"] = serde_json::json!(["A", "AE", "AF"]);
    for (index, row) in [1, 31, 32].into_iter().enumerate() {
        fixture["rows"][index]["key"] = serde_json::json!(format!("row-{row}"));
        fixture["rows"][index]["cellIds"] = serde_json::json!([format!("Sheet1!A{row}"), format!("Sheet1!AE{row}"), format!("Sheet1!AF{row}")]);
    }
    for scenario in ["drag", "stale", "gap", "focus"] {
        fixture["inputCell"] = if scenario == "focus" { serde_json::json!(4) } else { serde_json::Value::Null };
        let (mut tree, root) = mounted_pick_grid(&fixture, 30, false);
        let fixed_row = tree.document_node(ui_contract::UiNodeId(1)).unwrap();
        let scrolling_row = tree.document_node(ui_contract::UiNodeId(2)).unwrap();
        let fixed = tree.absolute_rect(fixed_row).unwrap();
        let scrolling = tree.absolute_rect(scrolling_row).unwrap();
        tree.node_mut(root).unwrap().state.scroll_offset = (80.0, (scrolling.y - fixed.y - fixed.h).max(0.0));
        let point = |tree: &UiTree, id: u64| {
            let cell = tree.document_node(ui_contract::UiNodeId(id)).unwrap();
            let row = tree.node(cell).unwrap().parent.unwrap();
            let row_bounds = tree.absolute_rect(row).unwrap();
            let row_layout = tree.accepted_layout(row).unwrap();
            let rect = tree.absolute_rect(cell).unwrap();
            let clip = tree.table_cell_clip(row, cell, (row_bounds.x - row_layout.x, row_bounds.y - row_layout.y));
            let left = clip.as_ref().map_or(rect.x, |clip| rect.x.max(clip.x));
            let right = clip.as_ref().map_or(rect.x + rect.w, |clip| (rect.x + rect.w).min(clip.x + clip.w));
            assert!(right > left);
            (left + (right - left) * 0.5, rect.y + rect.h * 0.5)
        };
        let mut router = EventRouter::new("grid.fixture");
        let start = if scenario == "gap" { 4 } else { 8 };
        let (x, y) = point(&tree, start);
        let down = UiEvent::PointerDown { x, y, button: PointerButton::Primary, modifiers: Default::default() };
        let commands = router.dispatch_pointer(&mut tree, root, 1, &down);
        let expected = if scenario == "gap" { "Sheet1!A1" } else { "Sheet1!AE31" };
        assert_eq!(grid_pick_commands(&commands), vec![("replace".into(), vec![expected.into()])], "{scenario}");
        if scenario == "focus" { assert_eq!(router.focus.focused, tree.document_node(ui_contract::UiNodeId(8))); continue; }
        if scenario == "stale" { tree.node_mut(scrolling_row).unwrap().key = semio_ui_retained_tree::tree::NodeKey::Explicit("wrong".into()); }
        let (x, y) = point(&tree, 12);
        let moved = UiEvent::PointerMove { x, y, modifiers: Default::default() };
        let commands = router.dispatch_pointer(&mut tree, root, 1, &moved);
        if scenario == "drag" {
            assert_eq!(grid_pick_commands(&commands), vec![("replace".into(), vec!["Sheet1!AE31".into(), "Sheet1!AF31".into(), "Sheet1!AE32".into(), "Sheet1!AF32".into()])]);
        } else { assert!(grid_pick_commands(&commands).is_empty(), "{scenario}"); }
    }
}

#[test]
fn native_table_pointer_picks_follow_shared_fixture_and_window_offsets() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/📊️table-picks/🔣️.json")).unwrap();
    for offset in [0, 1] {
        for scenario in fixture["scenarios"].as_array().unwrap().iter().take(3) {
            let (mut tree, root) = mounted_pick_grid(&fixture, offset, false);
            let mut router = EventRouter::new("grid.fixture");
            let mut actual = Vec::new();
            for step in scenario["steps"].as_array().unwrap() {
                let id = step["cell"].as_str().unwrap();
                let (row, column) = fixture["rows"].as_array().unwrap().iter().enumerate().find_map(|(r, row)| row["cellIds"].as_array().unwrap().iter().position(|value| value.as_str() == Some(id)).map(|c| (r, c))).unwrap();
                let row_node = tree.document_node(ui_contract::UiNodeId(row as u64 + 1)).unwrap();
                let bounds = tree.absolute_rect(row_node).unwrap();
                let x = bounds.x + column as f32 * 192.0 + 96.0;
                let y = bounds.y + bounds.h * 0.5;
                let modifiers = EventModifiers { shift: step["shift"].as_bool().unwrap_or(false), ctrl: step["ctrl"].as_bool().unwrap_or(false), ..Default::default() };
                let down = UiEvent::PointerDown { x, y, button: PointerButton::Primary, modifiers };
                actual.extend(grid_pick_commands(&router.dispatch(&mut tree, root, &down)));
                router.dispatch(&mut tree, root, &UiEvent::PointerUp { x, y, button: PointerButton::Primary, modifiers });
            }
            let expected: Vec<(String, Vec<String>)> = scenario["intents"].as_array().unwrap().iter().map(|intent| (intent["merge"].as_str().unwrap().to_owned(), intent["ids"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_owned()).collect())).collect();
            assert_eq!(actual, expected, "{} with offset {offset}", scenario["name"]);
        }
    }
}

#[test]
fn native_table_cell_pick_preserves_input_focus() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/📊️table-picks/🔣️.json")).unwrap();
    let (mut tree, root) = mounted_pick_grid(&fixture, 0, true);
    let input = tree.document_node(ui_contract::UiNodeId(5)).unwrap();
    let bounds = tree.absolute_rect(input).unwrap();
    let x = bounds.x + bounds.w * 0.5;
    let y = bounds.y + bounds.h * 0.5;
    let mut router = EventRouter::new("grid.fixture");
    let commands = router.dispatch(&mut tree, root, &UiEvent::PointerDown { x, y, button: PointerButton::Primary, modifiers: Default::default() });
    assert_eq!(grid_pick_commands(&commands), vec![("replace".into(), vec!["Sheet1!B2".into()])]);
    assert_eq!(router.focus.focused, Some(input));
}

#[test]
fn native_table_pointer_refuses_forged_origins_and_frozen_bands() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/📊️table-picks/🔣️.json")).unwrap();
    for corruption in ["revision", "surface", "node", "key", "domain", "frozen"] {
        let mut input = fixture.clone();
        if corruption == "frozen" { input["frozenRows"] = serde_json::json!(1); }
        let (mut tree, root) = mounted_pick_grid(&input, 0, false);
        if corruption != "frozen" {
            let bindings = tree.node_mut(root).unwrap().intent.as_mut().unwrap();
            match corruption {
                "revision" => bindings.address.revision += 1,
                "surface" => bindings.address.surface = "wrong.surface".into(),
                "node" => bindings.address.node += 1,
                "key" => bindings.address.node_key = "other".into(),
                "domain" => bindings.args.clear(),
                _ => unreachable!(),
            }
        }
        let row = tree.document_node(ui_contract::UiNodeId(2)).unwrap();
        let bounds = tree.absolute_rect(row).unwrap();
        let mut router = EventRouter::new("grid.fixture");
        let commands = router.dispatch(&mut tree, root, &UiEvent::PointerDown { x: bounds.x + 192.0 + 96.0, y: bounds.y + bounds.h * 0.5, button: PointerButton::Primary, modifiers: Default::default() });
        assert!(grid_pick_commands(&commands).is_empty(), "{corruption}");
        assert!(router.focus.table_anchor.is_empty(), "{corruption}");
    }
}

#[test]
fn native_table_drag_extends_and_stops_on_cancel_or_stale_origin() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/📊️table-picks/🔣️.json")).unwrap();
    for stop in ["release", "cancel", "revision", "other-pointer"] {
        let (mut tree, root) = mounted_pick_grid(&fixture, 0, false);
        let mut router = EventRouter::new("grid.fixture");
        let point = |tree: &UiTree, row: u64, column: usize| {
            let node = tree.document_node(ui_contract::UiNodeId(row + 1)).unwrap();
            let rect = tree.absolute_rect(node).unwrap();
            (rect.x + column as f32 * 192.0 + 96.0, rect.y + rect.h * 0.5)
        };
        let (x, y) = point(&tree, 0, 0);
        let down = UiEvent::PointerDown { x, y, button: PointerButton::Primary, modifiers: Default::default() };
        assert_eq!(grid_pick_commands(&router.dispatch_pointer(&mut tree, root, 1, &down)), vec![("replace".into(), vec!["Sheet1!A1".into()])]);
        let (x, y) = point(&tree, 0, 1);
        let moved = UiEvent::PointerMove { x, y, modifiers: Default::default() };
        assert_eq!(grid_pick_commands(&router.dispatch_pointer(&mut tree, root, 1, &moved)), vec![("replace".into(), vec!["Sheet1!A1".into(), "Sheet1!B1".into()])]);
        assert!(grid_pick_commands(&router.dispatch_pointer(&mut tree, root, 1, &moved)).is_empty(), "unchanged cell");
        let (x, y) = point(&tree, 1, 1);
        let moved = UiEvent::PointerMove { x, y, modifiers: Default::default() };
        assert_eq!(grid_pick_commands(&router.dispatch_pointer(&mut tree, root, 1, &moved)), vec![("replace".into(), vec!["Sheet1!A1".into(), "Sheet1!B1".into(), "Sheet1!A2".into(), "Sheet1!B2".into()])]);
        match stop {
            "release" => { router.dispatch_pointer(&mut tree, root, 1, &UiEvent::PointerUp { x, y, button: PointerButton::Primary, modifiers: Default::default() }); }
            "cancel" => { router.dispatch_pointer(&mut tree, root, 1, &UiEvent::PointerCancel); }
            "revision" => { tree.node_mut(root).unwrap().intent.as_mut().unwrap().address.revision += 1; }
            "other-pointer" => (),
            _ => unreachable!(),
        }
        let (x, y) = point(&tree, 2, 2);
        let moved = UiEvent::PointerMove { x, y, modifiers: Default::default() };
        let pointer = if stop == "other-pointer" { 2 } else { 1 };
        assert!(grid_pick_commands(&router.dispatch_pointer(&mut tree, root, pointer, &moved)).is_empty(), "{stop}");
    }
}

#[test]
fn native_table_drag_does_not_transfer_across_remounts_or_revisions() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/📊️table-picks/🔣️.json")).unwrap();
    for revision in [1, 2] {
        let (mut original, old_root) = mounted_pick_grid(&fixture, 0, false);
        let first = original.document_node(ui_contract::UiNodeId(1)).unwrap();
        let bounds = original.absolute_rect(first).unwrap();
        let mut previous = EventRouter::new("grid.fixture");
        let down = UiEvent::PointerDown { x: bounds.x + 96.0, y: bounds.y + bounds.h * 0.5, button: PointerButton::Primary, modifiers: Default::default() };
        assert_eq!(grid_pick_commands(&previous.dispatch(&mut original, old_root, &down)).len(), 1);
        let mut next_fixture = fixture.clone();
        next_fixture["revision"] = serde_json::json!(revision);
        let (mut candidate, root) = mounted_pick_grid(&next_fixture, 0, false);
        let second = candidate.document_node(ui_contract::UiNodeId(2)).unwrap();
        let bounds = candidate.absolute_rect(second).unwrap();
        let mut next = EventRouter::new("grid.fixture");
        next.transfer_interaction_from(&previous, &original, &candidate);
        let moved = UiEvent::PointerMove { x: bounds.x + 192.0 + 96.0, y: bounds.y + bounds.h * 0.5, modifiers: Default::default() };
        assert!(grid_pick_commands(&next.dispatch(&mut candidate, root, &moved)).is_empty(), "revision {revision}");
    }
}

#[test]
fn a_table_drag_does_not_turn_into_a_row_double_click() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let mut fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/📊️table-picks/🔣️.json")).unwrap();
    fixture["activatable"] = serde_json::json!(true);
    for drag in [false, true] {
        let (mut tree, root) = mounted_pick_grid(&fixture, 0, false);
        let row = tree.document_node(ui_contract::UiNodeId(1)).unwrap();
        let bounds = tree.absolute_rect(row).unwrap();
        let (x, y) = (bounds.x + 96.0, bounds.y + bounds.h * 0.5);
        let mut router = EventRouter::new("grid.fixture");
        let down = UiEvent::PointerDown { x, y, button: PointerButton::Primary, modifiers: Default::default() };
        let up = UiEvent::PointerUp { x, y, button: PointerButton::Primary, modifiers: Default::default() };
        router.dispatch(&mut tree, root, &down);
        router.dispatch(&mut tree, root, &up);
        router.advance_clock(&mut tree, 0.1);
        router.dispatch(&mut tree, root, &down);
        if drag { router.dispatch(&mut tree, root, &UiEvent::PointerMove { x: x + 192.0, y, modifiers: Default::default() }); }
        let commands = router.dispatch(&mut tree, root, &up);
        let activated = commands.iter().any(|command| matches!(command, UiCommand::App { intent, .. } if intent.action_name() == "open-row"));
        assert_eq!(activated, !drag);
    }
}
