/// 📊️ Native pointer picks against the shared React grid fixture.

fn mounted_pick_grid(fixture: &serde_json::Value, offset: u32, editable: bool) -> (UiTree, NodeId) {
    use semio_ui_retained_tree::reconcile::{UiDocumentReconcileCursor, UiDocumentReconcileStep};
    use semio_ui_retained_tree::tree::UiDocumentTree;
    use ui_contract::{SurfaceId, UiDocumentLeaseHeader, UiNodeId, UiNodeRecord, UiRevision};
    let rows = fixture["rows"].as_array().unwrap();
    let layout = serde_json::json!({"kind":"stack","axis":"vertical","gap":"none","padding":{"all":"none"},"align":"stretch","justify":"start","grow":true,"wrap":false});
    let mut nodes = vec![serde_json::json!({
        "id":0,"key":"grid","component":{"type":"table","label":"Sheet1","columns":fixture["columns"],"interactionDomain":fixture["domain"],"granularity":fixture["granularity"],"window":{"total":offset + 3,"offset":offset,"rowExtent":"standard"},"columnWindow":{"total":offset + 3,"offset":offset,"rowExtent":"standard"}},
        "layout":layout,"style":{},"activity":"idle","accessibility":{},"children":[1,2,3],
        "bindings":[{"trigger":"activate","action":{"scope":fixture["controller"],"name":fixture["verb"],"version":1},"args":{"domainId":fixture["domain"]}}]
    })];
    for (index, row) in rows.iter().enumerate() {
        let children = if editable && index == 1 { vec![4, 5] } else { Vec::new() };
        nodes.push(serde_json::json!({"id":index + 1,"key":row["key"],"component":{"type":"tableRow","cells":row["cells"],"cellIds":row["cellIds"]},"children":children,"layout":{"kind":"leaf","width":"hug","height":"hug"},"style":{},"activity":"idle","accessibility":{}}));
    }
    if editable {
        nodes.push(serde_json::json!({"id":4,"key":"cell-a2","component":{"type":"text","value":"4"},"layout":{"kind":"leaf","width":"hug","height":"hug"},"style":{},"activity":"idle","accessibility":{}}));
        nodes.push(serde_json::json!({"id":5,"key":"cell-b2","component":{"type":"input","kind":"text","value":"5","commit":"blur"},"layout":{"kind":"leaf","width":"hug","height":"hug"},"style":{},"activity":"idle","accessibility":{"label":"B2"}}));
    }
    let header = UiDocumentLeaseHeader { generation: 1, surface: SurfaceId::try_from("grid.fixture").unwrap(), revision: UiRevision(1), root: UiNodeId(0), layout_epoch: 0, node_count: nodes.len() };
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
