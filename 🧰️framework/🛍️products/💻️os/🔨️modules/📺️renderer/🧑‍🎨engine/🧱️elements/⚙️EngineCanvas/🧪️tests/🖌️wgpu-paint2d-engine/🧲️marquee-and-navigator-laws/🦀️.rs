/// 🧲️ Marquee and navigator laws: the marquee drag, the point pick, the you are here viewport rectangle, middle drag panning and the navigator wheel.

//#region Paint2dMarqueeAndNavigatorTests
#[test]
fn paint2d_selected_layer_marquee_publishes_intrinsic_intent_and_cancel_keeps_config(){
    let _serialized=engine_surface_law_guard();
    let surface_id="paint2d-intrinsic-selection";drop_engine_surface(surface_id);
    let mut scene=paint2d_scene(surface_id,"selectMarquee",&["base"]);
    let bounds=Rect {x:0.0,y:0.0,w:100.0,h:100.0};
    assert!(sync_engine_scene(&scene,"law-window",bounds,&Theme::default()));
    let mut input=InputState::<ActionDescriptor>::default();
    paint2d_pointer_button_into(&scene, "law-window",bounds,18.0,18.0,true,0,false,false,&mut input).unwrap();
    paint2d_pointer_move_into(&scene, "law-window",bounds,50.0,50.0,&mut input).unwrap();drain(&mut input);
    paint2d_pointer_button_into(&scene, "law-window",bounds,50.0,50.0,false,0,false,false,&mut input).unwrap();
    assert!(drain(&mut input).is_empty());
    assert!(!semio_renderer_wgpu_engine_board::paint2d::advance_paint2d_pixel_selection_into(&scene,"selection-fixture-window",&mut input).unwrap().2);
    assert!(drain(&mut input).is_empty());
    let mut actions=Vec::new();for _ in 0..100{if let Some(action)=input.drive_retained_action_step().unwrap(){actions.push(action.descriptor);}if semio_renderer_wgpu_engine_board::paint2d::advance_paint2d_pixel_selection_into(&scene,"selection-fixture-window",&mut input).unwrap().2{break;}}
    assert_eq!(actions.len(),1);assert_eq!(actions[0].action,"selectPixels");
    let args=actions[0].args.as_ref().unwrap().as_object().unwrap();
    let path=args.iter().find(|(key,_)|key=="path").unwrap().1.as_str().unwrap();let points:Vec<[f64;2]>=serde_json::from_str(path).unwrap();assert_eq!(points,vec![[0.0,0.0],[32.0,32.0]]);
    scene.paint_2d.as_mut().unwrap().pixel_selection_json=Some(json!({"layerId":"base","target":"pixels","width":64,"height":64,"spans":[]}).to_string());
    paint2d_pointer_button_into(&scene, "law-window",bounds,18.0,18.0,true,0,false,false,&mut input).unwrap();
    paint2d_pointer_move_into(&scene, "law-window",bounds,50.0,50.0,&mut input).unwrap();drain(&mut input);
    paint2d_pointer_button_into(&scene, "law-window",bounds,50.0,50.0,false,0,false,false,&mut input).unwrap();
    paint2d_pointer_cancel_into(surface_id);
    assert!(semio_renderer_wgpu_engine_board::paint2d::advance_paint2d_pixel_selection_into(&scene,"selection-fixture-window",&mut input).unwrap().2);
    assert!(drain(&mut input).is_empty());assert!(scene.paint_2d.as_ref().unwrap().pixel_selection_json.is_some());
    drop_engine_surface(surface_id);
}

/// 🖱️ React `🖌️Paint2dHost/🟦️.tsx` `onPointerDown`/`onPointerMove`/`onPointerUp`: a selection press
/// that TRAVELS past `PAINT_2D_MARQUEE_THRESHOLD_PX` becomes a marquee, and the release commits
/// `session.marqueeHitsJson(...)` through `commitMarqueeSelection` instead of the single-point pick.
#[test]
fn paint2d_marquee_drag_commits_the_hosts_marquee_hits_not_a_point_pick() {
    let _serialized = engine_surface_law_guard();
    let surface_id = "paint2d-marquee";
    drop_engine_surface(surface_id);
    let scene = paint2d_scene(surface_id, "selectLayers", &["base"]);
    let bounds = Rect { x: 0.0, y: 0.0, w: 640.0, h: 480.0 };
    assert!(sync_engine_scene(&scene, "law-window", bounds, &Theme::default()), "attach");

    let mut input = InputState::<ActionDescriptor>::default();
    assert!(!paint2d_pointer_button_into(&scene, "law-window", bounds, 4.0, 4.0, true, 0, false, false, &mut input).expect("bounded"), "the press itself publishes nothing — it only arms the gesture");
    assert!(paint2d_marquee_overlay(surface_id, "selectLayers").is_none(), "an armed but unmoved gesture paints no overlay");
    let _ = paint2d_pointer_move_into(&scene, "law-window", bounds, 600.0, 440.0, &mut input);
    let (points, _crossing, lasso) = paint2d_marquee_overlay(surface_id, "selectLayers").expect("a travelled gesture paints a marquee overlay");
    assert!(!lasso, "selectLayers is the rectangle method");
    assert_eq!(points.len(), 2, "a rectangle marquee is its two corners");
    let _ = drain(&mut input);

    assert!(paint2d_pointer_button_into(&scene, "law-window", bounds, 600.0, 440.0, false, 0, false, false, &mut input).expect("bounded"), "the release commits the marquee");
    let actions = drain(&mut input);
    let select = actions.iter().find(|action| action.action == "interactionSelect").expect("the marquee release publishes interactionSelect");
    let fields = action_fields(select);
    assert_eq!(fields.iter().find(|(key, _)| key == "domainId").map(|(_, value)| value.as_str()), Some("layers"));
    let targets = fields.iter().find(|(key, _)| key == "targets").map(|(_, value)| value.clone()).expect("targets");
    let parsed: Vec<Value> = serde_json::from_str(&targets).expect("targets is a JSON array");
    assert!(!parsed.is_empty(), "a marquee spanning the whole viewport covers the document's pixel layers");
    assert!(paint2d_marquee_overlay(surface_id, "selectLayers").is_none(), "the release clears the overlay");

    drop_engine_surface(surface_id);
}

/// 🖱️ A selection press that does NOT travel stays a point pick — React only promotes `marqueeRef`
/// to `active` past the threshold, so a plain click still resolves one layer.
#[test]
fn paint2d_selection_press_without_travel_is_still_a_point_pick() {
    let _serialized = engine_surface_law_guard();
    let surface_id = "paint2d-marquee-click";
    drop_engine_surface(surface_id);
    let scene = paint2d_scene(surface_id, "selectMarquee", &[]);
    let bounds = Rect { x: 0.0, y: 0.0, w: 640.0, h: 480.0 };
    assert!(sync_engine_scene(&scene, "law-window", bounds, &Theme::default()), "attach");

    let mut input = InputState::<ActionDescriptor>::default();
    let (x, y) = layer_hit_point(surface_id, bounds).expect("a pickable layer");
    let _ = paint2d_pointer_button_into(&scene, "law-window", bounds, x, y, true, 0, false, false, &mut input);
    let _ = paint2d_pointer_move_into(&scene, "law-window", bounds, x + 1.0, y + 1.0, &mut input);
    assert!(paint2d_marquee_overlay(surface_id, "selectMarquee").is_none(), "1 px of travel is under the 4 px threshold");
    let _ = drain(&mut input);
    assert!(paint2d_pointer_button_into(&scene, "law-window", bounds, x + 1.0, y + 1.0, false, 0, false, false, &mut input).expect("bounded"));
    let actions = drain(&mut input);
    assert!(actions.iter().any(|action| action.action == "interactionSelect"), "the release still publishes a point pick");

    drop_engine_surface(surface_id);
}

/// 🧭️ React `🖌️Paint2dHost/🟦️.tsx:275`: a navigator surface carrying a `compositeViewportJson` draws
/// the content viewport's "you are here" rectangle, mapped into navigator screen space by
/// `navigatorViewportOverlayJson`. Without that field there is no rectangle at all.
#[test]
fn paint2d_navigator_publishes_the_you_are_here_viewport_rectangle() {
    let _serialized = engine_surface_law_guard();
    let surface_id = "paint2d-navigator";
    drop_engine_surface(surface_id);
    let mut scene = paint2d_scene(surface_id, "select", &[]);
    if let Some(paint) = scene.paint_2d.as_mut() {
        paint.view_mode = "navigator".into();
    }
    let bounds = Rect { x: 0.0, y: 0.0, w: 320.0, h: 240.0 };
    assert!(sync_engine_scene(&scene, "law-window", bounds, &Theme::default()), "attach");
    assert!(paint2d_navigator_overlay_rect(&scene).is_none(), "no compositeViewportJson, no overlay — React renders null");

    if let Some(paint) = scene.paint_2d.as_mut() {
        paint.composite_viewport_json = Some(json!({ "width": 640.0, "height": 480.0 }).to_string());
        paint.composite_camera_json = Some(json!({ "x": 0.0, "y": 0.0, "zoom": 1.0 }).to_string());
    }
    let rect = paint2d_navigator_overlay_rect(&scene).expect("a navigator with a composite viewport draws the overlay");
    assert!(rect[2] > 0.0 && rect[3] > 0.0, "the overlay is a real rectangle, got {rect:?}");
    scene.paint_2d.as_mut().unwrap().composite_camera_json = Some(json!({"x":10.0,"y":0.0,"zoom":1.0}).to_string());
    let shifted = paint2d_navigator_overlay_rect(&scene).unwrap();
    assert!((shifted[0] - rect[0] - 10.0).abs() < 1e-6);

    drop_engine_surface(surface_id);
}

/// 🧭️ A middle-button Navigator drag pans its own camera and publishes `setCamera`.
#[test]
fn paint2d_navigator_middle_drag_pans_its_own_camera() {
    let _serialized = engine_surface_law_guard();
    let surface_id = "paint2d-navigator-pan";
    drop_engine_surface(surface_id);
    let mut scene = paint2d_scene(surface_id, "select", &[]);
    if let Some(paint) = scene.paint_2d.as_mut() {
        paint.view_mode = "navigator".into();
        paint.camera_json = json!({ "x": 10.0, "y": 20.0, "zoom": 2.0 }).to_string();
    }
    let bounds = Rect { x: 0.0, y: 0.0, w: 320.0, h: 240.0 };
    assert!(sync_engine_scene(&scene, "law-window", bounds, &Theme::default()), "attach");

    let mut input = InputState::<ActionDescriptor>::default();
    let _ = paint2d_pointer_move_into(&scene, "law-window", bounds, 100.0, 100.0, &mut input);
    assert!(drain(&mut input).is_empty(), "a navigator move with no armed pan publishes nothing");
    let _ = paint2d_pointer_button_into(&scene, "law-window", bounds, 100.0, 100.0, true, 1, false, false, &mut input);
    assert!(paint2d_pointer_move_into(&scene, "law-window", bounds, 120.0, 90.0, &mut input).expect("bounded"), "the armed pan consumes the move");
    assert!(drain(&mut input).is_empty(), "the move previews the camera inside Navigator");
    assert!(paint2d_pointer_button_into(&scene, "law-window", bounds, 120.0, 90.0, false, 1, false, false, &mut input).expect("bounded"));
    let actions = drain(&mut input);
    let camera = actions.iter().find(|action| action.action == "setCamera").expect("a navigator pan publishes setCamera");
    let args = camera.args.as_ref().and_then(semio_framework_value::DslValue::as_object).expect("setCamera args are an object");
    let nested = args.iter().find(|(key, _)| key == "camera").map(|(_, value)| value.clone()).expect("setCamera carries a nested camera object");
    let camera_fields = nested.as_object().expect("camera is an object");
    let read = |key: &str| camera_fields.iter().find(|(name, _)| name == key).and_then(|(_, value)| value.as_f64()).unwrap_or_else(|| panic!("camera.{key}"));
    assert!((read("x") - (10.0 - 20.0 / 2.0)).abs() < 1e-6, "x travels by the screen delta divided by the Navigator zoom, got {}", read("x"));
    assert!((read("y") - (20.0 - -10.0 / 2.0)).abs() < 1e-6, "y travels by the screen delta divided by the Navigator zoom, got {}", read("y"));
    assert!((read("zoom") - 2.0).abs() < 1e-6, "a pan never changes the zoom");

    let _ = paint2d_pointer_move_into(&scene, "law-window", bounds, 200.0, 200.0, &mut input);
    assert!(drain(&mut input).is_empty(), "the release disarms the pan");

    drop_engine_surface(surface_id);
}

#[test]
fn paint2d_navigator_wheel_updates_its_own_camera() {
    let _serialized = engine_surface_law_guard();
    let id = "navigator-wheel-own-camera";
    drop_engine_surface(id);
    let mut scene = paint2d_scene(id, "selectLayers", &[]);
    let paint = scene.paint_2d.as_mut().unwrap();
    paint.view_mode = "navigator".into();
    paint.camera_json = json!({"x":0.0,"y":0.0,"zoom":1.0}).to_string();
    paint.composite_camera_json = Some(json!({"x":100.0,"y":200.0,"zoom":2.0}).to_string());
    let bounds = Rect { x: 0.0, y: 0.0, w: 100.0, h: 100.0 };
    assert!(sync_engine_scene(&scene, "law-window", bounds, &Theme::default()));
    let before = with_raster_host_mut(id, |host| host.camera_json()).unwrap();
    let mut input = InputState::<ActionDescriptor>::default();
    assert!(paint2d_wheel_into(&scene, "navigator-background", bounds, 50.0, 50.0, -100.0, &mut input).unwrap());
    let after = with_raster_host_mut(id, |host| host.camera_json()).unwrap();
    assert_ne!(before, after);
    let actions = drain(&mut input);
    assert_eq!(actions[0].action, "setCamera");
    assert_eq!(actions[0].args.as_ref().unwrap().get("windowId").and_then(|v| v.as_str()), Some("navigator-background"));
    assert_eq!(scene.paint_2d.as_ref().unwrap().composite_camera_json.as_deref(), Some(json!({"x":100.0,"y":200.0,"zoom":2.0}).to_string().as_str()));
    drop_engine_surface(id);
}

#[test]
fn paint2d_selection_tools_allow_middle_pan_without_selecting() {
    let _serialized = engine_surface_law_guard();
    for utility in ["selectLayers", "selectMarquee", "selectEllipse", "selectLasso", "selectWand"] {
        let id = format!("selection-pan-{utility}");
        drop_engine_surface(&id);
        let scene = paint2d_scene(&id, utility, &["base"]);
        let bounds = Rect { x: 0.0, y: 0.0, w: 100.0, h: 100.0 };
        assert!(sync_engine_scene(&scene, "law-window", bounds, &Theme::default()));
        let mut input = InputState::<ActionDescriptor>::default();
        paint2d_pointer_button_into(&scene, "law-window", bounds, 20.0, 20.0, true, 1, false, false, &mut input).unwrap();
        paint2d_pointer_move_into(&scene, "law-window", bounds, 40.0, 30.0, &mut input).unwrap();
        let actions = drain(&mut input);
        assert!(actions.iter().any(|action| action.action == "setCamera"), "{utility}");
        assert!(actions.iter().all(|action| action.action != "interactionSelect"), "{utility}");
        paint2d_pointer_button_into(&scene, "law-window", bounds, 40.0, 30.0, false, 1, false, false, &mut input).unwrap();
        assert!(drain(&mut input).iter().all(|action| action.action != "interactionSelect"));
        assert!(paint2d_marquee_overlay(&id, utility).is_none());
        drop_engine_surface(&id);
    }
}


#[test]
fn paint2d_keyboard_samples_selected_layer_with_exact_window() {
    let _serialized = engine_surface_law_guard();
    let id = "paint2d-keyboard-sample";
    drop_engine_surface(id);
    let scene = paint2d_scene(id, "sampleColor", &["base"]);
    let bounds = Rect { x: 0.0, y: 0.0, w: 100.0, h: 100.0 };
    assert!(sync_engine_scene(&scene, "composite-instance-2", bounds, &Theme::default()));
    let mut input = InputState::<ActionDescriptor>::default();
    let cases: Value = serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/paint2d-sample-keyboard.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let key = semio_framework_surface::paint::PixelKeyInput { key: case["key"].as_str().unwrap(), repeat: case["repeat"].as_bool().unwrap(), alt: case["alt"].as_bool().unwrap(), ..Default::default() };
        let consumed = semio_renderer_wgpu_engine_board::paint2d::paint2d_key_into(&scene, "composite-instance-2", key, "en", &mut input).unwrap();
        assert_eq!(consumed, case["consumed"].as_bool().unwrap());
        let actions = drain(&mut input);
        if let Some(expected) = case["action"].as_str() {
            assert_eq!(actions.len(), 1);
            let fields = action_fields(&actions[0]);
            assert_eq!((actions[0].controller_id.as_str(), actions[0].action.as_str()), ("raster", expected));
            assert_eq!(fields.iter().find(|(key, _)| key == "windowId").map(|(_, value)| value.as_str()), Some("composite-instance-2"));
            assert_eq!(fields.iter().find(|(key, _)| key == "value").map(|(_, value)| value.as_str()), case["value"].as_str());
        } else {
            assert!(actions.is_empty());
        }
    }
    assert!(!semio_renderer_wgpu_engine_board::paint2d::paint2d_keyboard_announcement(id).is_empty());
    drop_engine_surface(id);
}

#[test]
fn paint2d_sample_color_publishes_selected_layer_color() {
    let _serialized = engine_surface_law_guard();
    let id = "paint2d-sample-color";
    drop_engine_surface(id);
    let scene = paint2d_scene(id, "sampleColor", &["base"]);
    let bounds = Rect { x: 0.0, y: 0.0, w: 100.0, h: 100.0 };
    assert!(sync_engine_scene(&scene, "law-window", bounds, &Theme::default()));
    let mut input = InputState::<ActionDescriptor>::default();
    assert!(paint2d_pointer_button_into(&scene, "law-window", bounds, 50.0, 50.0, true, 0, false, false, &mut input).unwrap());
    let actions = drain(&mut input);
    assert_eq!(actions.len(), 1);
    assert_eq!(actions[0].action, "setBrushColor");
    assert_eq!(action_fields(&actions[0]).iter().find(|(key, _)| key == "value").map(|(_, value)| value.as_str()), Some("#000000"));
    paint2d_pointer_button_into(&scene, "law-window", bounds, 50.0, 50.0, false, 0, false, false, &mut input).unwrap();
    assert!(drain(&mut input).is_empty());
    drop_engine_surface(id);
}


#[test]
fn paint2d_pixel_selection_uses_scene_merge_and_modifier_overrides() {
    let _serialized = engine_surface_law_guard();
    let cases: Value = serde_json::from_str(include_str!("pixel-merge.json")).unwrap();
    for (index, case) in cases.as_array().unwrap().iter().enumerate() {
        let fallback = case["fallback"].as_str().unwrap();
        let shift = case["shift"].as_bool().unwrap();
        let subtract = case["subtract"].as_bool().unwrap();
        let expected = case["expected"].as_str().unwrap();
        for utility in ["selectMarquee", "selectWand"] {
            let id = format!("pixel-merge-{index}-{utility}");
            drop_engine_surface(&id);
            let mut scene = paint2d_scene(&id, utility, &["base"]);
            scene.paint_2d.as_mut().unwrap().selection_merge = Some(fallback.into());
            let bounds = Rect { x: 0.0, y: 0.0, w: 100.0, h: 100.0 };
            assert!(sync_engine_scene(&scene, "law-window", bounds, &Theme::default()));
            let mut input = InputState::<ActionDescriptor>::default();
            paint2d_pointer_button_into(&scene, "law-window", bounds, 18.0, 18.0, true, 0, shift, subtract, &mut input).unwrap();
            if utility == "selectMarquee" { paint2d_pointer_move_into(&scene, "law-window", bounds, 50.0, 50.0, &mut input).unwrap(); }
            drain(&mut input);
            paint2d_pointer_button_into(&scene, "law-window", bounds, 50.0, 50.0, false, 0, shift, subtract, &mut input).unwrap();
            let mut actions = Vec::new();
            for _ in 0..100 {
                if let Some(action) = input.drive_retained_action_step().unwrap() { actions.push(action.descriptor); }
                if semio_renderer_wgpu_engine_board::paint2d::advance_paint2d_pixel_selection_into(&scene, "law-window", &mut input).unwrap().2 { break; }
            }
            let action = actions.iter().find(|action| action.action == "selectPixels").expect("pixel selection action");
            assert_eq!(action.args.as_ref().unwrap().get("mode").and_then(|value| value.as_str()), Some(expected), "{utility} case {index}");
            drop_engine_surface(&id);
        }
    }
}


#[test]
fn navigator_click_recenters_linked_composite_in_navigator_world_coordinates() {
    let _serialized = engine_surface_law_guard();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🖌️Paint2dHost/🧪️tests/🧫️fixtures/🧭️navigator-camera/🔣️.json")).unwrap();
    let target = fixture["linkedCompositeId"].as_str().unwrap();
    let id = "navigator-recenter";
    drop_engine_surface(id);
    let mut scene = paint2d_scene(id, "selectLayers", &[]);
    let paint = scene.paint_2d.as_mut().unwrap();
    paint.view_mode = "navigator".into();
    paint.camera_json = json!({"x":0.0,"y":0.0,"zoom":1.0}).to_string();
    paint.composite_camera_json = Some(json!({"x":100.0,"y":200.0,"zoom":2.0}).to_string());
    paint.composite_window_id = Some(target.into());
    let bounds = Rect { x: 0.0, y: 0.0, w: 100.0, h: 100.0 };
    assert!(sync_engine_scene(&scene, "law-window", bounds, &Theme::default()));
    let mut input = InputState::<ActionDescriptor>::default();
    assert!(paint2d_pointer_button_into(&scene, "law-window", bounds, 60.0, 40.0, true, 0, false, false, &mut input).unwrap());
    assert!(drain(&mut input).is_empty(), "the press only arms recentering");
    assert!(!paint2d_pointer_move_into(&scene, "law-window", bounds, 70.0, 50.0, &mut input).unwrap());
    assert!(drain(&mut input).is_empty());
    scene.paint_2d.as_mut().unwrap().composite_window_id = Some(fixture["relinkedCompositeId"].as_str().unwrap().into());
    assert!(paint2d_pointer_button_into(&scene, "law-window", bounds, 75.0, 55.0, false, 0, false, false, &mut input).unwrap());
    let actions = drain(&mut input);
    assert_eq!(actions.len(), 1);
    assert_eq!(actions[0].action, "recenterComposite");
    let args = actions[0].args.as_ref().unwrap();
    assert_eq!(args.get("targetWindowId").and_then(|v| v.as_str()), Some(target));
    assert_eq!(args.get("windowId").and_then(|v| v.as_str()), Some("law-window"));
    assert_eq!(args.get("x").and_then(|v| v.as_f64()), Some(25.0));
    assert_eq!(args.get("y").and_then(|v| v.as_f64()), Some(5.0));
    assert!(!paint2d_pointer_button_into(&scene, "law-window", bounds, 75.0, 55.0, false, 0, false, false, &mut input).unwrap());
    assert!(drain(&mut input).is_empty());
    drop_engine_surface(id);
}


#[test]
fn navigator_pan_utility_moves_only_its_camera() {
    let _serialized = engine_surface_law_guard();
    let id = "navigator-primary-pan";
    drop_engine_surface(id);
    let mut scene = paint2d_scene(id, "panCanvas", &[]);
    let paint = scene.paint_2d.as_mut().unwrap();
    paint.view_mode = "navigator".into();
    paint.camera_json = json!({"x":0.0,"y":0.0,"zoom":2.0}).to_string();
    paint.composite_window_id = Some("composite-1".into());
    let bounds = Rect { x: 0.0, y: 0.0, w: 100.0, h: 100.0 };
    assert!(sync_engine_scene(&scene, "law-window", bounds, &Theme::default()));
    let mut input = InputState::<ActionDescriptor>::default();
    paint2d_pointer_button_into(&scene, "law-window", bounds, 50.0, 50.0, true, 0, false, false, &mut input).unwrap();
    paint2d_pointer_move_into(&scene, "law-window", bounds, 70.0, 40.0, &mut input).unwrap();
    assert!(drain(&mut input).is_empty());
    paint2d_pointer_button_into(&scene, "law-window", bounds, 70.0, 40.0, false, 0, false, false, &mut input).unwrap();
    let actions = drain(&mut input);
    assert_eq!(actions.len(), 1);
    assert_eq!(actions[0].action, "setCamera");
    assert_eq!(actions[0].args.as_ref().unwrap().get("windowId").and_then(|v| v.as_str()), Some("law-window"));
    let camera = actions[0].args.as_ref().unwrap().get("camera").unwrap();
    assert_eq!(camera.get("x").and_then(|v| v.as_f64()), Some(-10.0));
    assert_eq!(camera.get("y").and_then(|v| v.as_f64()), Some(5.0));
    drop_engine_surface(id);
}


#[test]
fn navigator_uses_fitted_camera_until_its_camera_is_authored() {
    let _serialized = engine_surface_law_guard();
    let id = "navigator-fit-before-camera";
    drop_engine_surface(id);
    let mut scene = paint2d_scene(id, "selectLayers", &[]);
    let paint = scene.paint_2d.as_mut().unwrap();
    paint.view_mode = "navigator".into();
    paint.camera_json.clear();
    let bounds = Rect { x: 0.0, y: 0.0, w: 100.0, h: 100.0 };
    assert!(sync_engine_scene(&scene, "law-window", bounds, &Theme::default()));
    let (actual, expected) = with_raster_host_mut(id, |host| (host.camera_json(), host.navigator_fit_camera_json(100.0, 100.0))).unwrap();
    assert_eq!(actual, expected);
    drop_engine_surface(id);
}

//#endregion Paint2dMarqueeAndNavigatorTests

#[test]
fn paint2d_navigator_keyboard_keeps_camera_and_recenter_targets_distinct() {
    use semio_renderer_wgpu_engine_board::paint2d::{paint2d_key_into, PixelKeyInput};
    let _serialized = engine_surface_law_guard();
    let id = "navigator-keyboard";
    drop_engine_surface(id);
    let mut scene = paint2d_scene(id, "paintBrush", &[]);
    let paint = scene.paint_2d.as_mut().unwrap();
    paint.view_mode = "navigator".into();
    paint.camera_json = json!({"x":3.0,"y":4.0,"zoom":2.0}).to_string();
    paint.composite_window_id = Some("composite-right".into());
    let bounds = Rect { x: 0.0, y: 0.0, w: 100.0, h: 100.0 };
    assert!(sync_engine_scene(&scene, "navigator-left", bounds, &Theme::default()));
    let mut input = InputState::<ActionDescriptor>::default();
    for key in ["ArrowRight", "Enter"] {
        assert!(paint2d_key_into(&scene, "navigator-left", PixelKeyInput { key, ..Default::default() }, "en", &mut input).unwrap());
    }
    let actions = drain(&mut input);
    assert_eq!(actions.len(), 2);
    assert_eq!(actions[0].action, "setCamera");
    assert_eq!(actions[1].action, "recenterComposite");
    let camera = actions[0].args.as_ref().unwrap();
    assert_eq!(camera.get("windowId").and_then(|v| v.as_str()), Some("navigator-left"));
    let recenter = actions[1].args.as_ref().unwrap();
    assert_eq!(recenter.get("windowId").and_then(|v| v.as_str()), Some("navigator-left"));
    assert_eq!(recenter.get("targetWindowId").and_then(|v| v.as_str()), Some("composite-right"));
    assert_eq!(recenter.get("x").and_then(|value| value.as_f64()), Some(23.0));
    assert_eq!(recenter.get("y").and_then(|value| value.as_f64()), Some(4.0));
    drop_engine_surface(id);
}

#[test]
fn navigator_overlay_keeps_the_staged_scene_fresh() {
    let _serialized = engine_surface_law_guard();
    let fixture: Value = serde_json::from_str(include_str!("navigator-overlay.json")).unwrap();
    let id = "navigator-overlay-freshness";
    drop_engine_surface(id);
    let mut scene = paint2d_scene(id, "select", &[]);
    let paint = scene.paint_2d.as_mut().unwrap();
    paint.view_mode = "navigator".into();
    paint.camera_json = fixture["navigator"].to_string();
    paint.composite_camera_json = Some(fixture["composite"].to_string());
    paint.composite_viewport_json = Some(fixture["composite"].to_string());
    let bounds = Rect { x: 0.0, y: 0.0, w: fixture["navigator"]["width"].as_f64().unwrap() as f32, h: fixture["navigator"]["height"].as_f64().unwrap() as f32 };
    assert!(sync_engine_scene(&scene, "law-window", bounds, &Theme::default()));
    assert!(stage_engine_scene_paint(&scene, bounds, Theme::default().canvas_clear));
    let staged = semio_renderer_wgpu_engine_registry::prepared_engine_canvas::STAGED_ENGINE_SCENES.with(|cell| cell.borrow_mut().take_one()).unwrap();
    assert_eq!(staged.surface.identity.id.as_str(), id);
    let rect = paint2d_navigator_overlay_rect(&scene).unwrap();
    let expected: Vec<f32> = fixture["rect"].as_array().unwrap().iter().map(|n| n.as_f64().unwrap() as f32).collect();
    assert_eq!(rect.as_slice(), expected.as_slice());
    ENGINE_SURFACES.with(|cell| {
        let registry = cell.borrow();
        let live = registry.get(id).unwrap();
        assert_eq!(staged.scene_revision, live.scene_revision);
        assert_eq!(staged.document_generation, live.document_generation);
        assert_eq!(staged.surface.metrics_generation, live.metrics_generation);
    });
    with_raster_host_mut(id, |host| host.set_camera(10.0, 0.0, 1.0)).unwrap();
    ENGINE_SURFACES.with(|cell| assert_ne!(staged.scene_revision, cell.borrow().get(id).unwrap().scene_revision));
    drop_engine_surface(id);
}