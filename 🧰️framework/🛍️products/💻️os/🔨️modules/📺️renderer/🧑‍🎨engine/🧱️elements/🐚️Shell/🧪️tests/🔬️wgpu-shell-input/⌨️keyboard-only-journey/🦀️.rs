use semio_renderer_wgpu_fixtures::shell::split_pane_shell;

/// ⌨️ One journey with no pointer at all: pick a tool, change its size, paint on the canvas, select a layer, change its
/// opacity, step back to the canvas, open the Image tab and undo. The documents stand for a raster app's canvas, tool
/// options, Layers and Details panels; actions are read where the plugin would receive them.
///
/// Painting by keyboard is one dab per press: arrows move a pixel cursor, Enter or Space stamps the brush there. There is
/// no dragged brush stroke from the keyboard.
#[test]
fn a_keyboard_alone_paints_edits_a_layer_opens_the_image_tab_and_undoes() {
    let _camera_owner = semio_renderer_wgpu_scene_state::camera_fixture_lease(semio_renderer_wgpu_scene_state::camera_fixture_grant());
    let mut shell = split_pane_shell();
    let app = &mut shell.docs.session.as_mut().expect("split pane session").app;
    app.tools = vec![semio_framework::ToolDefinition { id: "paintBrush".into(), label: semio_ui_locale::LocalizedLabel::data("Brush"), icon_id: "pencil".into(), keys: Some("b".into()), run: None }];
    app.modes = semio_framework::Modes::one(semio_framework::ModeDefinition { id: "default".into(), label: semio_ui_locale::LocalizedLabel::data("Default"), icon_id: "pencil".into(), tools: vec![semio_framework_async::block_on(semio_framework::ToolRef::new("paintBrush"))], layout_id: None, commands: Vec::new() });

    let (inspection, image, layers, canvas) = ("journey.inspection", "journey.image", "journey.layers", "pane-top");
    let measures = semio_renderer_wgpu_shell_chrome_state::window_measures_surface_id(canvas);
    shell.dock.dock_tabs = ShellDock::default();
    shell.dock.panel_anchors = std::array::from_fn(|_| PanelAnchorState::default());
    for (anchor, tab, label) in [(PanelAnchor::RightMiddle, inspection, "Inspection"), (PanelAnchor::RightMiddle, image, "Image"), (PanelAnchor::LeftMiddle, layers, "Layers")] {
        shell.dock.dock_tabs.tabs_mut(anchor).push(DockTabNode::leaf(tab, label, "settings", 0));
    }
    *shell.dock.anchor_state_mut(PanelAnchor::RightMiddle) = PanelAnchorState { visible: true, size: 300.0, path: vec![inspection.into()] };
    *shell.dock.anchor_state_mut(PanelAnchor::LeftMiddle) = PanelAnchorState { visible: true, size: 300.0, path: vec![layers.into()] };

    let component = |wire: Value| serde_json::from_value::<ui_contract::Component>(wire).expect("journey component");
    let bound = |mut record: ui_contract::UiNodeRecord, trigger, action: &str| {
        record.bindings.try_push(ui_contract::ActionBinding { trigger, action: ui_contract::ActionId::try_v1("s.test.tree", action).expect("bounded journey action"), args: None, capability: None }).expect("journey binding");
        record
    };
    let stepper = |key: &str, value: f64, step: f64, action: &str| {
        bound(tree_pointer_record(1, key, component(serde_json::json!({ "type": "numberStepper", "value": value, "step": step, "uniform": false })), &[], None), ui_contract::Trigger::Change, action)
    };
    let row = |id, key: &str| tree_pointer_record(id, key, component(serde_json::json!({ "type": "treeItem", "label": key })), &[], Some("selectLayer"));
    let paint: semio_ui_scene_plane::Paint2dScene = serde_json::from_value(serde_json::json!({
        "documentSyncJson": serde_json::json!({ "schema": "raster.document", "layers": [{ "kind": "pixel", "id": "base", "visible": true, "opacity": 1.0, "blendMode": "normal", "transform": { "x": 0.0, "y": 0.0, "a": 1.0, "b": 0.0, "c": 0.0, "d": 1.0 }, "mask": null, "width": 64, "height": 64 }] }).to_string(),
        "assetsJson": "{}",
        "cameraJson": serde_json::json!({ "x": 0.0, "y": 0.0, "zoom": 1.0 }).to_string(),
        "selectionJson": "[\"base\"]",
        "activeUtility": "paintBrush",
        "brushSize": 12.0,
        "brushOpacity": 1.0,
        "brushColor": "#e07020",
        "brushHardness": 0.5,
        "paintTarget": "pixels",
        "maskValue": 255,
        "fillTolerance": 24,
        "editingOptions": { "filterKind": "brightness", "filterAmount": 0.0, "imageGrid": { "x": 0, "y": 0, "width": 512, "height": 512, "bilinear": true } },
        "viewMode": "composite"
    }))
    .expect("journey paint scene");
    let paint = semio_ui_scene_surface::encode(ui_contract::SurfaceKind::Paint2d, &paint).expect("bounded Paint2d scene encodes");

    let surfaces = [
        (canvas, vec![tree_pointer_record(1, "journey-canvas", ui_contract::Component::Surface(paint), &[], None)], Rect::new(320.0, 0.0, 200.0, 200.0)),
        (measures.as_str(), vec![stepper("brush-size", 12.0, 1.0, "setBrushSize")], Rect::new(320.0, 210.0, 200.0, 40.0)),
        (layers, vec![tree_pointer_record(1, "layer-tree", component(serde_json::json!({ "type": "tree" })), &[2], None), tree_pointer_record(2, "layer-rows", component(serde_json::json!({ "type": "treeSection", "defaultOpen": true })), &[3, 4], None), row(3, "layer-top"), row(4, "layer-base")], Rect::new(0.0, 0.0, 300.0, 200.0)),
        (inspection, vec![stepper("layer-opacity", 1.0, 0.1, "setLayerOpacity")], Rect::new(540.0, 0.0, 300.0, 40.0)),
    ];
    let mut documents: Vec<(&str, UiDocumentLease, Rect)> = surfaces.into_iter().map(|(surface, records, body)| (surface, shell.windows.publish_surface_records(surface, records).expect("journey document publishes"), body)).collect();
    let mut turns = PointerFixtureTurns::default();
    let painted: Vec<(&str, &UiDocumentLease, Rect)> = documents.iter().map(|(surface, document, body)| (*surface, document, *body)).collect();
    let mut input = paint_tree_pointer_documents_in(&mut turns, &mut shell, &painted);

    semio_framework_trace::set_runtime_diagnostics(true);
    let mark = chrome_ledger::CHROME_LEDGER.borrow().actions.back().map_or(0, |entry| entry.seq);
    let dispatched = || chrome_ledger::CHROME_LEDGER.borrow().actions.iter().filter(|entry| entry.seq > mark).map(|entry| entry.action.clone()).collect::<Vec<_>>();
    let press = |shell: &mut ShellState, input: &mut InputState<ActionDescriptor>, key: KeyAction, modifiers: PointerModifiers| {
        let _ = semio_framework_async::block_on(PointerCtx::of(shell).handle_keyboard_async(key, &modifiers, input));
        collect_fixture_actions(input).into_iter().map(|action| action.action).collect::<Vec<_>>()
    };
    let plain = PointerModifiers::default;
    let back = || PointerModifiers { shift: true, ..PointerModifiers::default() };
    let surface_of = |shell: &mut ShellState| SessionCtx::of(shell).retained_keyboard_focus().map(|(surface, _)| surface);

    press(&mut shell, &mut input, KeyAction::Tab, plain());
    assert_eq!(surface_of(&mut shell).as_deref(), Some(canvas), "the first Tab enters the active window's canvas");

    press(&mut shell, &mut input, KeyAction::Char("b".into()), plain());
    assert!(dispatched().contains(&"setActiveTool".to_string()), "a tool shortcut reaches the app from the focused canvas: {:?}", dispatched());

    press(&mut shell, &mut input, KeyAction::Tab, plain());
    assert_eq!(surface_of(&mut shell).as_deref(), Some(measures.as_str()), "Tab leaves the canvas for its tool options");
    assert!(press(&mut shell, &mut input, KeyAction::ArrowUp, plain()).contains(&"setBrushSize".to_string()), "an arrow changes the tool size");

    assert!(press(&mut shell, &mut input, KeyAction::Tab, back()).iter().all(|action| action == "setBrushSize"));
    assert_eq!(surface_of(&mut shell).as_deref(), Some(canvas), "Shift+Tab returns to the canvas");
    press(&mut shell, &mut input, KeyAction::ArrowRight, plain());
    assert!(press(&mut shell, &mut input, KeyAction::Enter, plain()).contains(&"paintStroke".to_string()), "Enter stamps one brush dab at the pixel cursor");
    assert!(press(&mut shell, &mut input, KeyAction::Char("]".into()), plain()).contains(&"setBrushSize".to_string()), "a bracket changes the brush size on the canvas, as in React");

    press(&mut shell, &mut input, KeyAction::Tab, back());
    press(&mut shell, &mut input, KeyAction::Tab, back());
    assert_eq!(surface_of(&mut shell).as_deref(), Some(layers), "past the window's frame stop lies the Layers panel");
    press(&mut shell, &mut input, KeyAction::ArrowDown, plain());
    assert!(press(&mut shell, &mut input, KeyAction::Enter, plain()).contains(&"selectLayer".to_string()), "Enter selects the layer row");

    press(&mut shell, &mut input, KeyAction::Tab, back());
    assert_eq!(shell.input.accessibility_focused_control_id.as_deref(), Some(layers), "the Layers panel tab");
    press(&mut shell, &mut input, KeyAction::Tab, back());
    assert_eq!(surface_of(&mut shell).as_deref(), Some(inspection), "the inspector body follows the Details tabs, as in React");
    assert!(press(&mut shell, &mut input, KeyAction::ArrowDown, plain()).contains(&"setLayerOpacity".to_string()), "an arrow changes the layer opacity");

    press(&mut shell, &mut input, KeyAction::Enter, plain());
    assert_eq!(surface_of(&mut shell).as_deref(), Some(inspection), "Enter commits and keeps the field focused");
    press(&mut shell, &mut input, KeyAction::Escape, plain());
    assert_eq!(shell.input.accessibility_focused_control_id.as_deref(), Some(inspection), "Escape steps from the field back to its panel tab");
    press(&mut shell, &mut input, KeyAction::Escape, plain());
    assert_eq!(surface_of(&mut shell).as_deref(), Some(canvas), "Escape on the panel tab returns to the canvas");

    for _ in 0..4 {
        press(&mut shell, &mut input, KeyAction::Tab, back());
    }
    assert_eq!(surface_of(&mut shell).as_deref(), Some(inspection), "back over the frame stop and the Layers panel to the inspector body");
    press(&mut shell, &mut input, KeyAction::Tab, back());
    assert_eq!(shell.input.accessibility_focused_control_id.as_deref(), Some(image), "the inactive Image tab is its own Tab stop");
    let tool_picks = dispatched().iter().filter(|action| *action == "setActiveTool").count();
    press(&mut shell, &mut input, KeyAction::Char("b".into()), plain());
    assert_eq!(dispatched().iter().filter(|action| *action == "setActiveTool").count(), tool_picks, "a tool key does nothing while a plain button has focus, as in React");
    press(&mut shell, &mut input, KeyAction::Enter, plain());
    assert_eq!(shell.dock.anchor_state(PanelAnchor::RightMiddle).active_tab(), Some(image), "Enter opens the Image tab");

    press(&mut shell, &mut input, KeyAction::Char("z".into()), PointerModifiers { ctrl: true, ..PointerModifiers::default() });
    semio_framework_trace::set_runtime_diagnostics(false);
    assert!(dispatched().contains(&"undo".to_string()), "the undo chord reaches the app: {:?}", dispatched());

    for (_, document, _) in &mut documents {
        while !document.close_step() {}
    }
    turns.finish();
}
