/// 📊 Exercises the mounted input, authored pick binding and edit guard together.
#[test]
fn mounted_frozen_keyboard_uses_current_authored_bands() {
    use semio_ui_retained_tree::reconcile::{UiDocumentReconcileCursor, UiDocumentReconcileStep};
    use semio_ui_retained_tree::tree::UiDocumentTree;
    use ui_contract::{SurfaceId, UiDocumentLeaseHeader, UiNodeId, UiNodeRecord, UiRevision};
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let fixture = include_str!("../../../🎯️targets/🧊️wgpu/⚡️events/frozen-keyboard.tsv");
    for line in fixture.lines() {
        let fields: Vec<_> = line.split('\t').collect();
        let number = |index: usize| fields[index].parse::<usize>().unwrap();
        let position = |value: usize| if value == 0 { 0 } else { value - 29 };
        let stack = serde_json::json!({"kind":"stack","axis":"vertical","gap":"none","padding":{"all":"none"},"align":"stretch","justify":"start","grow":true,"wrap":false});
        let mut records = vec![serde_json::json!({"id":0,"key":"grid","component":{"type":"table","label":"Sheet1","columns":["A","AE","AF"],"interactionDomain":"cells","granularity":"cell","window":{"total":100,"offset":30,"rowExtent":"standard"},"columnWindow":{"total":100,"offset":30,"rowExtent":"standard"},"frozenRows":1,"frozenColumns":1},"layout":stack,"style":{},"activity":"idle","accessibility":{},"children":[1,2,3],"bindings":[{"trigger":"activate","action":{"scope":"fixture","name":"interactionSelect","version":1},"args":{"domainId":"cells"}}]})];
        for (row_index, row) in [0, 30, 31].into_iter().enumerate() {
            let children: Vec<_> = (0..3).map(|column| 4 + row_index * 3 + column).collect();
            let ids: Vec<_> = ["A", "AE", "AF"].into_iter().map(|column| format!("Sheet1!{column}{}", row + 1)).collect();
            records.push(serde_json::json!({"id":row_index+1,"key":format!("row-{row}"),"component":{"type":"tableRow","cells":["a","b","c"],"cellIds":ids},"children":children,"layout":stack,"style":{},"activity":"idle","accessibility":{}}));
            for (column, child) in [0, 30, 31].into_iter().zip(children) {
                records.push(serde_json::json!({"id":child,"key":format!("cell-{column}"),"component":{"type":"input","kind":"text","value":"abc","commit":"blur"},"layout":{"kind":"leaf","width":"hug","height":"hug"},"style":{},"activity":"idle","accessibility":{"label":"Cell"},"bindings":[{"trigger":"commit","action":{"scope":"fixture","name":"edit","version":1}}]}));
            }
        }
        let header = UiDocumentLeaseHeader { generation: 1, surface: SurfaceId::try_from("grid.fixture").unwrap(), revision: UiRevision(1), root: UiNodeId(0), layout_epoch: 0, node_count: records.len() };
        let mut document = UiDocumentTree::new(header).unwrap();
        for record in records { document.try_upsert_record(serde_json::from_value::<UiNodeRecord>(record).unwrap()).unwrap(); }
        let mut tree = UiTree::new(); tree.publish_document(document);
        let mut cursor = UiDocumentReconcileCursor::default(); cursor.rearm(1);
        let mut complete = false;
        for _ in 0..4096 {
            match tree.step_document_reconcile(&mut cursor, "grid.fixture", "fixture") {
                UiDocumentReconcileStep::Pending => {},
                UiDocumentReconcileStep::Complete => { complete = true; break; },
                UiDocumentReconcileStep::Fault(fault) => panic!("grid reconcile: {fault:?}"),
            }
        }
        assert!(complete);
        let root = tree.root.unwrap();
        let origin = tree.document_node(UiNodeId((4 + position(number(1)) * 3 + position(number(2))) as u64)).unwrap();
        let mut router = EventRouter::new("grid.fixture");
        router.focus.set_focus(&mut tree, Some(origin), true);
        let edit = tree.node_mut(origin).unwrap().state.edit.as_mut().unwrap(); edit.caret = 3; edit.anchor = 3;
        let key = UiEvent::KeyDown { key: fields[0].into(), modifiers: EventModifiers { ctrl: fields[3] == "1", ..Default::default() } };
        let commands = router.dispatch(&mut tree, root, &key);
        let selected = commands.iter().find_map(|command| match command {
            UiCommand::App { intent, .. } if intent.action_name() == "interactionSelect" => match intent.input.as_ref() {
                Some(DslValue::Object(fields)) => fields.iter().find_map(|(name, value)| match value { DslValue::String(value) if name == "targets" => Some(value), _ => None }),
                _ => None,
            }, _ => None,
        });
        if fields[4] == "-" { assert_eq!(router.focus.focused, Some(origin)); assert!(selected.is_none()); }
        else {
            let destination = tree.document_node(UiNodeId((4 + position(number(4)) * 3 + position(number(5))) as u64)).unwrap();
            assert_eq!(router.focus.focused, Some(destination));
            let targets: serde_json::Value = serde_json::from_str(selected.unwrap()).unwrap();
            assert_eq!(targets[0]["id"], format!("Sheet1!{}", fields[6]));
            let source_row = tree.node(origin).unwrap().parent.unwrap();
            let destination_row = tree.node(destination).unwrap().parent.unwrap();
            for victim in [source_row, origin, destination_row, destination] {
                let original = tree.node(victim).unwrap().key.clone();
                tree.node_mut(victim).unwrap().key = semio_ui_retained_tree::tree::NodeKey::Explicit("wrong".into());
                router.focus.set_focus(&mut tree, Some(origin), true);
                let commands = router.dispatch(&mut tree, root, &key);
                assert_eq!(router.focus.focused, Some(origin));
                assert!(!commands.iter().any(|command| matches!(command, UiCommand::App { intent, .. } if intent.action_name() == "interactionSelect")));
                tree.node_mut(victim).unwrap().key = original;
            }
        }
        assert!(!commands.iter().any(|command| matches!(command, UiCommand::App { intent, .. } if intent.action_name() == "edit")));
        if fields[4] != "-" {
            let original = tree.node(root).unwrap().intent.clone();
            for corruption in ["revision", "surface", "node", "key", "domain"] {
                tree.node_mut(root).unwrap().intent = original.clone();
                let bindings = tree.node_mut(root).unwrap().intent.as_mut().unwrap();
                match corruption {
                    "revision" => bindings.address.revision += 1,
                    "surface" => bindings.address.surface = "wrong.surface".into(),
                    "node" => bindings.address.node += 1,
                    "key" => bindings.address.node_key = "wrong".into(),
                    "domain" => bindings.args.clear(),
                    _ => unreachable!(),
                }
                router.focus.set_focus(&mut tree, Some(origin), true);
                let commands = router.dispatch(&mut tree, root, &key);
                assert_eq!(router.focus.focused, Some(origin), "{corruption}");
                assert!(!commands.iter().any(|command| matches!(command, UiCommand::App { intent, .. } if intent.action_name() == "interactionSelect")), "{corruption}");
            }
        }
    }
}

/// 📊 Exercises the mounted input, authored pick binding and edit guard together.
#[test]
fn mounted_table_keyboard_focuses_and_picks_without_stealing_edits() {
    use semio_ui_retained_tree::reconcile::{UiDocumentReconcileCursor, UiDocumentReconcileStep};
    use semio_ui_retained_tree::tree::UiDocumentTree;
    use ui_contract::{SurfaceId, UiDocumentLeaseHeader, UiNodeId, UiNodeRecord, UiRevision};
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let stack = serde_json::json!({"kind":"stack","axis":"vertical","gap":"none","padding":{"all":"none"},"align":"stretch","justify":"start","grow":true,"wrap":false});
    let mut records = vec![serde_json::json!({"id":0,"key":"grid","component":{"type":"table","label":"Sheet1","columns":["A","B"],"interactionDomain":"cells","granularity":"cell","window":{"total":3,"offset":0,"rowExtent":"standard"},"columnWindow":{"total":3,"offset":0,"rowExtent":"standard"},"keyboardEnd":{"row":1,"column":1}},"layout":stack,"style":{},"activity":"idle","accessibility":{},"children":[1,2],"bindings":[{"trigger":"activate","action":{"scope":"fixture","name":"interactionSelect","version":1},"args":{"domainId":"cells"}}]})];
    for row in 0..2 {
        let ids = if row == 0 { ["Sheet1!A1", "Sheet1!B1"] } else { ["Sheet1!A2", "Sheet1!B2"] };
        let children = [3 + row * 2, 4 + row * 2];
        records.push(serde_json::json!({"id":row+1,"key":format!("row-{row}"),"component":{"type":"tableRow","cells":["a","b"],"cellIds":ids},"children":children,"layout":stack,"style":{},"activity":"idle","accessibility":{}}));
        for column in 0..2 {
            records.push(serde_json::json!({"id":children[column],"key":format!("cell-{column}"),"component":{"type":"input","kind":"text","value":"abc","commit":"blur"},"layout":{"kind":"leaf","width":"hug","height":"hug"},"style":{},"activity":"idle","accessibility":{"label":"Cell"},"bindings":[{"trigger":"commit","action":{"scope":"fixture","name":"edit","version":1}}]}));
        }
    }
    let header = UiDocumentLeaseHeader { generation: 1, surface: SurfaceId::try_from("grid.fixture").unwrap(), revision: UiRevision(1), root: UiNodeId(0), layout_epoch: 0, node_count: records.len() };
    let mut document = UiDocumentTree::new(header).unwrap();
    for record in records { document.try_upsert_record(serde_json::from_value::<UiNodeRecord>(record).unwrap()).unwrap(); }
    let mut tree = UiTree::new(); tree.publish_document(document);
    let mut cursor = UiDocumentReconcileCursor::default(); cursor.rearm(1);
    let mut complete = false;
    for _ in 0..4096 {
        match tree.step_document_reconcile(&mut cursor, "grid.fixture", "fixture") {
            UiDocumentReconcileStep::Pending => {},
            UiDocumentReconcileStep::Complete => { complete = true; break; },
            UiDocumentReconcileStep::Fault(fault) => panic!("grid reconcile: {fault:?}"),
        }
    }
    assert!(complete);
    let root = tree.root.unwrap();
    let origin = tree.document_node(UiNodeId(6)).unwrap();
    let destination = tree.document_node(UiNodeId(3)).unwrap();
    let mut router = EventRouter::new("grid.fixture");
    router.focus.set_focus(&mut tree, Some(origin), true);
    let key = UiEvent::KeyDown { key: "Home".into(), modifiers: EventModifiers { ctrl: true, ..Default::default() } };
    let commands = router.dispatch(&mut tree, root, &key);
    assert_eq!(router.focus.focused, Some(destination));
    let selected = commands.iter().find_map(|command| match command {
        UiCommand::App { intent, .. } if intent.action_name() == "interactionSelect" => match intent.input.as_ref() {
            Some(DslValue::Object(fields)) => fields.iter().find_map(|(name, value)| match value { DslValue::String(value) if name == "targets" => Some(value), _ => None }),
            _ => None,
        },
        _ => None,
    }).expect("selection command");
    let targets: serde_json::Value = serde_json::from_str(selected).unwrap();
    assert_eq!(targets[0]["id"], "Sheet1!A1");
    assert!(!commands.iter().any(|command| matches!(command, UiCommand::App { intent, .. } if intent.action_name() == "edit")), "clean navigation must not commit a cell");
    let right = UiEvent::KeyDown { key: "ArrowRight".into(), modifiers: Default::default() };
    let commands = router.dispatch(&mut tree, root, &right);
    assert_eq!(router.focus.focused, tree.document_node(UiNodeId(4)));
    assert!(commands.iter().any(|command| matches!(command, UiCommand::App { intent, .. } if intent.action_name() == "interactionSelect")));
    let end = UiEvent::KeyDown { key: "End".into(), modifiers: EventModifiers { meta: true, ..Default::default() } };
    let commands = router.dispatch(&mut tree, root, &end);
    assert_eq!(router.focus.focused, Some(origin));
    assert!(commands.iter().any(|command| matches!(command, UiCommand::App { intent, .. } if intent.action_name() == "interactionSelect")));
    let down = UiEvent::KeyDown { key: "ArrowDown".into(), modifiers: Default::default() };
    let commands = router.dispatch(&mut tree, root, &down);
    assert_eq!(router.focus.focused, Some(origin), "an unmaterialized destination cannot receive focus");
    assert!(!commands.iter().any(|command| matches!(command, UiCommand::App { intent, .. } if intent.action_name() == "interactionSelect")));

    tree.node_mut(origin).unwrap().state.edit.as_mut().unwrap().text = "draft".into();
    let commands = router.dispatch(&mut tree, root, &key);
    assert_eq!(router.focus.focused, Some(origin));
    assert!(!commands.iter().any(|command| matches!(command, UiCommand::App { intent, .. } if intent.action_name() == "interactionSelect")));
    let edit = tree.node_mut(origin).unwrap().state.edit.as_mut().unwrap(); edit.text = "abc".into(); edit.composition = Some(String::new());
    let commands = router.dispatch(&mut tree, root, &key);
    assert_eq!(router.focus.focused, Some(origin));
    assert!(!commands.iter().any(|command| matches!(command, UiCommand::App { intent, .. } if intent.action_name() == "interactionSelect")));
}
