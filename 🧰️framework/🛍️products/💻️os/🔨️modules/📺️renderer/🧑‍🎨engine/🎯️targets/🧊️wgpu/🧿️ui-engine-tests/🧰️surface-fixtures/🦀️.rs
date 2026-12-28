//! 🧰️ Retained-surface helpers of the EngineCanvas laws: paint a scene through the retained document and the Interpreter admission seam, then close it through the production ladder. Shared by the engine-surfaces, node-graph and paint2d laws, which live in two bins.

use infinite_world::world::World3dBuildContext;
use infinite_world::world::World3dState;
use infinite_world::world::WorldCursorWakeAuthority;
use infinite_world::world::begin_world3d_dynamic_retirement;
use infinite_world::world::step_world3d_dynamic_retirement;
use infinite_world::world::world3d_dynamic_retirement_terminal_is_empty;
use semio_framework_job::RetainedCloneGrant;
use semio_renderer_wgpu_contracts::AdmittedSurfaceMap;
use semio_renderer_wgpu_contracts::ScenePointerTarget;
use semio_renderer_wgpu_engine_registry::with_engine_close_context;
use semio_renderer_wgpu_host_winit::os_host;
use semio_renderer_wgpu_scene_canvas2d::ui_image_loading::framework_widget_context;
use semio_renderer_wgpu_scene_canvas2d::ui_image_loading;
use semio_renderer_wgpu_scene_state::SceneChromeLabels;
use semio_renderer_wgpu_scene_state::SceneEngineHosts;
use semio_renderer_wgpu_ui_engine::retained_document_consumer::UiDocumentFrameCursor;
use semio_renderer_wgpu_ui_engine::retained_document_consumer::render_ui_document_step;
use semio_renderer_wgpu_ui_engine::retained_document_consumer;
use semio_renderer_wgpu_ui_engine::retained_ui_engine::close_ui_document_one;
use semio_renderer_wgpu_ui_engine::retained_ui_engine::request_ui_document_close;
use semio_renderer_wgpu_ui_engine::retained_ui_engine::retained_scene_target_at;
use semio_renderer_wgpu_ui_engine::retained_ui_engine::ui_document_close_pending;
use semio_renderer_wgpu_ui_engine::retained_ui_engine;
use semio_ui_declaration::ui::SurfaceKind;
use semio_ui_declaration::ui::UiComponentSceneNode;
use semio_ui_draw_contract::DrawList;
use semio_ui_draw_contract::IconAtlas;
use semio_ui_layout::layout::ActionDescriptor;
use semio_ui_text::FontAtlas;
use semio_ui_theme::Theme;
use semio_ui_theme::geometry::Rect;
use std::collections::HashMap;
use ui_contract::SurfaceId;
use ui_contract::UiDocumentLease;
use ui_contract::UiText;
use semio_ui_wgpu_input::InputState;
use semio_renderer_wgpu_engine_attach::drop_engine_surface;

pub fn retained_surface_record(scene: &UiComponentSceneNode) -> ui_contract::UiNodeRecord {
    let component = match scene.component_kind {
        SurfaceKind::NodeGraph => ui_contract::Component::Surface(semio_ui_scene_surface::encode(ui_contract::SurfaceKind::NodeGraph, scene.node_graph.as_ref().expect("NodeGraph scene payload")).expect("bounded NodeGraph scene encodes")),
        SurfaceKind::TiledMap => ui_contract::Component::Surface(semio_ui_scene_surface::encode(ui_contract::SurfaceKind::TiledMap, scene.tiled_map.as_ref().expect("TiledMap scene payload")).expect("bounded TiledMap scene encodes")),
        SurfaceKind::Board2d => ui_contract::Component::Surface(semio_ui_scene_surface::encode(ui_contract::SurfaceKind::Board2d, scene.board2d.as_ref().expect("Board2d scene payload")).expect("bounded Board2d scene encodes")),
        SurfaceKind::Paint2d => ui_contract::Component::Surface(semio_ui_scene_surface::encode(ui_contract::SurfaceKind::Paint2d, scene.paint_2d.as_ref().expect("Paint2d scene payload")).expect("bounded Paint2d scene encodes")),
        SurfaceKind::TextEditor => ui_contract::Component::Surface(semio_ui_scene_surface::encode(ui_contract::SurfaceKind::TextEditor, scene.text_editor.as_ref().expect("TextEditor scene payload")).expect("bounded TextEditor scene encodes")),
        kind => panic!("retained EngineCanvas fixture does not support {kind:?}"),
    };
    let mut record = ui_contract::UiNodeRecord {
        id: ui_contract::UiNodeId(1),
        key: ui_contract::UiText::try_from_str("engine-surface").expect("bounded engine-surface node key"),
        component,
        layout: Default::default(),
        style: Default::default(),
        activity: Default::default(),
        disabled: false,
        transition: None,
        accessibility: Default::default(),
        bindings: Default::default(),
        menu: None,
        children: Default::default(),
    };
    record.layout = ui_contract::LayoutSpec::Stack(ui_contract::StackLayout { grow: true, ..Default::default() });
    record
}

pub fn retained_document(surface_id: &str, generation: u64, root: u64, records: Vec<ui_contract::UiNodeRecord>) -> ui_contract::UiDocumentLease {
    let identity = ui_contract::UiDocumentAssemblyIdentity { generation, revision: ui_contract::UiRevision(generation), root: Some(ui_contract::UiNodeId(root)), layout_epoch: 0 };
    ui_contract::UiDocumentLease::try_publish(ui_contract::SurfaceId::try_from(surface_id).expect("bounded Map surface id"), identity, records).expect("Map lifecycle document publishes")
}

/// 🌐️ Serves the component close request a retired CPU-only scene (map, node graph, board, text editor) hands its host, exactly as the host frame loop does; a no-op while no request is pending.
pub fn serve_cpu_only_component_close() {
    semio_renderer_wgpu_host_winit::os_host::finish_cpu_only_fixture_component_close(|owner| drop_engine_surface(&owner.host_id));
}

thread_local! {
    static SURFACE_GENERATIONS: std::cell::RefCell<HashMap<String, (u64, String)>> = std::cell::RefCell::new(HashMap::new());
    static SURFACE_CALLER: std::cell::RefCell<Option<SurfaceCaller>> = const { std::cell::RefCell::new(None) };
}

/// 🎟️ The one long-lived wide caller of a law at generation 1, as every native frame caller is in production: it mounts each surface the law paints and pays the close of each, because a layout session can only be driven and retired by the caller that birthed it.
struct SurfaceCaller(Option<crate::fixture_original_turn::FixtureTurnV1>);

impl Drop for SurfaceCaller {
    fn drop(&mut self) {
        if let Some(caller) = self.0.take() {
            if caller.owns_surfaces() {
                eprintln!("surface fixture caller left its thread while it still owns surfaces: the law did not close them");
                std::mem::forget(caller);
            } else {
                caller.finish();
            }
        }
    }
}

/// 🔢️ The ingress generation of `window_id` for `scene`: the same scene repainted stays the same published document, a scene whose content changed (its mounting host id aside, which the law echoes back from the first paint) is the successor document of the same surface, so the generation only grows.
fn surface_generation(window_id: &str, scene: &UiComponentSceneNode) -> u64 {
    let mut content = scene.clone();
    content.host_id = String::new();
    let fingerprint = format!("{content:?}");
    SURFACE_GENERATIONS.with(|generations| {
        let mut generations = generations.borrow_mut();
        let (generation, last) = generations.entry(window_id.to_owned()).or_insert((0, String::new()));
        if *last != fingerprint {
            *generation += 1;
            *last = fingerprint;
        }
        *generation
    })
}

/// 🎟️ Takes the law's one surface caller, born on first use; the law hands it back with [`keep_surface_caller`].
pub fn take_surface_caller() -> crate::fixture_original_turn::FixtureTurnV1 {
    SURFACE_CALLER.with(|slot| slot.borrow_mut().take()).and_then(|mut held| held.0.take()).unwrap_or_else(|| crate::fixture_original_turn::FixtureTurnV1::wide(ui_contract::UI_WORKER_RETIREMENT_POLICY, 1))
}

/// 🎟️ Hands the law's surface caller back for the next paint or close.
pub fn keep_surface_caller(caller: crate::fixture_original_turn::FixtureTurnV1) {
    SURFACE_CALLER.with(|slot| *slot.borrow_mut() = Some(SurfaceCaller(Some(caller))));
}

/// 🎟️ Runs `advance` on the law's one surface caller.
pub fn with_surface_caller<R>(advance: impl FnOnce(&mut crate::fixture_original_turn::FixtureTurnV1) -> R) -> R {
    let mut caller = take_surface_caller();
    let result = advance(&mut caller);
    keep_surface_caller(caller);
    result
}

/// 🪦 Pays the close of `window_id` on the law's surface caller, running `host` after every close turn to serve the component close requests, then retires the caller once it owns no further surface.
pub fn retire_surface_caller_window(window_id: &str, mut host: impl FnMut()) {
    assert!(semio_renderer_wgpu_ui_engine::retained_ui_engine::request_ui_document_close(window_id));
    with_surface_caller(|caller| {
        for _ in 0..262_144 {
            if !semio_renderer_wgpu_ui_engine::retained_ui_engine::ui_document_close_pending() {
                break;
            }
            caller.turn_funded(1 << 20, |cx| semio_renderer_wgpu_ui_engine::retained_ui_engine::close_ui_document_one(cx)).expect("original fixture caller turn");
            host();
        }
        caller.disown_surface(window_id);
    });
    SURFACE_GENERATIONS.with(|generations| generations.borrow_mut().remove(window_id));
    assert!(!semio_renderer_wgpu_ui_engine::retained_ui_engine::ui_document_close_pending(), "the EngineCanvas fixture returns every retained owner");
    let caller = take_surface_caller();
    if caller.owns_surfaces() {
        keep_surface_caller(caller);
    } else {
        caller.finish();
    }
}

pub fn close_retained_surface_fixture(window_id: &str) {
    retire_surface_caller_window(window_id, || semio_renderer_wgpu_host_winit::os_host::finish_cpu_only_fixture_component_close(|owner| drop_engine_surface(&owner.host_id)));
}

/// 🧹️ Drains every attached `World3dState` through its OWN dynamic retirement ladder. The state's
/// `WorldDynamicRegistry`s refuse to drop unretired, so letting the map fall out of scope aborts the
/// whole test binary in a destructor — the ladder is the only correct teardown, exactly as
/// `close_engine_surface_step` is for the vello-composited kinds.
pub fn drop_world3d_states(mut states: semio_renderer_wgpu_contracts::AdmittedSurfaceMap<World3dState>) {
    while let Some(owner) = states.close_step() {
        let mut state = owner.value;
        begin_world3d_dynamic_retirement(&mut state.session, &mut state.camera, &mut state.retirement, &mut state.scene, &mut state.assets);
        let mut turns = 0usize;
        while !world3d_dynamic_retirement_terminal_is_empty(&state) {
            with_world_step(64, |context| {
                let terrain_grant=semio_framework_value::retained_clone::RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:65536,maximum_release_bytes:16*1024*1024,maximum_depth:64};
                let terrain=infinite_world::world::step_world3d_terrain_retirement(&mut state.session, &mut state.terrain,terrain_grant,context);
                assert!(terrain.ownership.fits(terrain_grant));
                assert!(!matches!(terrain.step,infinite_world::world::WorldTerrainMeshPublicationStep::Fault(_)));
                if terrain.step==infinite_world::world::WorldTerrainMeshPublicationStep::Idle {step_world3d_dynamic_retirement(&mut state,context).expect("funded world retirement");}
                true
            });
            turns += 1;
            assert!(turns < 262_144, "the attached world state reaches a fixed terminal witness");
        }
    }
}

pub struct RetainedSurfacePaint {
    pub draw: DrawList,
    pub owner: semio_renderer_wgpu_contracts::ScenePointerTarget,
    pub actions:Vec<ActionDescriptor>,
}

/// 🪟️ Drives an EngineCanvas scene through the retained document and Interpreter admission seam.
pub fn paint_retained_surface_scene(scene: &UiComponentSceneNode, bounds: Rect) -> RetainedSurfacePaint {
    paint_retained_surface_in_window(scene, bounds, &scene.surface_id)
}

pub fn paint_retained_surface_in_window(scene: &UiComponentSceneNode, bounds: Rect, window_id: &str) -> RetainedSurfacePaint {
    let mut caller=take_surface_caller();
    caller.own_surface(window_id);
    let document = retained_document(window_id, surface_generation(window_id, scene), 1, vec![retained_surface_record(scene)]);
    let mut draw = DrawList::default();
    let mut atlas = FontAtlas::builtin();
    let icons = IconAtlas::default();
    let mut input = InputState::<ActionDescriptor>::default();
    let theme = Theme::default();
    let (mut scroll, mut collapsed, mut selects) = (HashMap::new(), HashMap::new(), HashMap::new());
    let mut world3d_states = semio_renderer_wgpu_contracts::AdmittedSurfaceMap::default();
    let mut world_resources = World3dBuildContext::new(WorldCursorWakeAuthority::new());
    let mut cursor = semio_renderer_wgpu_ui_engine::retained_document_consumer::UiDocumentFrameCursor::default();
    let complete = (0..(1 << 20)).any(|_| {
        let mut ctx = semio_renderer_wgpu_scene_canvas2d::ui_image_loading::framework_widget_context(&mut draw, None, &mut atlas, Some(&icons), &mut input, &theme, &mut scroll, &mut collapsed, &mut selects, None, bounds.h);
        let mut hosts = semio_renderer_wgpu_scene_state::SceneEngineHosts { chrome_labels: semio_renderer_wgpu_scene_state::SceneChromeLabels::english(), world3d_states: &mut world3d_states, world_resources: &mut world_resources, window_id };
        let done = caller.turn_funded(1<<20,|cx|semio_renderer_wgpu_ui_engine::retained_document_consumer::render_ui_document_step(&mut cursor, &document, bounds, semio_ui_theme::Level::Window, &mut ctx, window_id, &scene.controller_id, semio_ui_wgpu_layout::chrome::UiDriverDrag::Handle, &mut hosts, cx));
        semio_renderer_wgpu_host_winit::os_host::finish_cpu_only_fixture_component_close(|owner| drop_engine_surface(&owner.host_id));
        assert!(done || !cursor.terminal_is_fault(), "retained EngineCanvas document faulted in phase {}", cursor.phase_name());
        done
    });
    assert!(complete, "retained EngineCanvas document painted within its opportunity ceiling");
    drop_world3d_states(world3d_states);
    let owner = semio_renderer_wgpu_ui_engine::retained_ui_engine::retained_scene_target_at(window_id, bounds.x + 1.0, bounds.y + 1.0).expect("retained EngineCanvas surface exposes its exact mounted target");
    assert_eq!(owner.surface_id, window_id);
    assert_eq!(owner.kind, scene.component_kind);
    caller.retire_world(&mut world_resources);
    keep_surface_caller(caller);
    let mut actions=semio_renderer_wgpu_frame_actions::collect_fixture_actions(&mut input);
    if let Some(action)=input.drive_retained_action_step().expect("one retained fixture page"){actions.push(action.descriptor);}
    RetainedSurfacePaint { draw, owner,actions }
}

pub fn with_world_step(fuel: u64, apply: impl FnOnce(&mut semio_framework_job::StepContext<'_>) -> bool) -> bool {
    with_engine_close_context(fuel, apply)
}

#[cfg(test)]
mod selection_tests {
    use super::*;
    use semio_renderer_wgpu_engine_board::paint2d::*;
    #[test]
    fn unchanged_production_frames_advance_selection_intent_and_released_capture_cancels(){
        let _guard=semio_renderer_wgpu_engine_registry::engine_surface_law_guard();
        let window="paint-selection-production-frames";let bounds=Rect::new(0.0,0.0,100.0,100.0);
        let paint=semio_ui_scene_plane::Paint2dScene {
            document_sync_json:serde_json::json!({"schema":"raster.document","layers":[{"kind":"pixel","id":"p","visible":true,"mask":null,"width":64,"height":64,"transform":{"x":0,"y":0,"a":1,"b":0,"c":0,"d":1}}]}).to_string(),
            assets_json:"{}".into(),camera_json:r#"{"x":0,"y":0,"zoom":1}"#.into(),selection_json:r#"["p"]"#.into(),hovered_id:None,active_utility:"selectMarquee".into(),brush_size:12.0,brush_opacity:1.0,brush_color:"#000000".into(),brush_hardness:1.0,paint_target:"pixels".into(),mask_value:255,fill_tolerance:0,pixel_selection_json:None,view_mode:"composite".into(),composite_viewport_json:None,lanes:Vec::new(),
            editing_options: semio_ui_scene_plane::Paint2dEditingOptions { filter_kind: "brightness".into(), filter_amount: 0.0, image_grid: semio_ui_scene_plane::Paint2dImageGrid { x: 0, y: 0, width: 512, height: 512, bilinear: true }, view_aids: Default::default(), paint_tools: Default::default() },selection_cancellation:None, selection_merge: None, composite_window_id: None, composite_camera_json: None, text_edit: None,
        };
        let mut scene=UiComponentSceneNode {host_id:window.into(),surface_id:window.into(),controller_id:"raster".into(),component_kind:SurfaceKind::Paint2d,pane_id:None,binding_id:None,presence:Default::default(),menu:None,canvas_2d:None,world_3d:None,node_graph:None,text_editor:None,table:None,paint_2d:Some(paint),virtual_file_system:None,tiled_map:None,board2d:None,icon_render:None,ink_canvas:None,graph_timeline:None,block_list:None,diff_view:None,event_feed:None};
        scene.paint_2d.as_mut().unwrap().active_utility="selectLasso".into();
        let first=paint_retained_surface_in_window(&scene,bounds,window);scene.host_id=first.owner.host_id.clone();
        let mut input=InputState::<ActionDescriptor>::default();
        let start=|input:&mut InputState<ActionDescriptor>|{
            paint2d_pointer_button_into(&scene, "law-window",bounds,18.0,18.0,true,0,false,false,input).unwrap();
            for index in 0..200{paint2d_pointer_move_into(&scene, "law-window",bounds,18.0+(index%32) as f32,18.0+(index/32) as f32,input).unwrap();semio_renderer_wgpu_frame_actions::collect_fixture_actions(input);}
            semio_renderer_wgpu_frame_actions::collect_fixture_actions(input);
            paint2d_pointer_button_into(&scene, "law-window",bounds,50.0,50.0,false,0,false,false,input).unwrap();
        };
        start(&mut input);assert!(paint2d_pixel_selection_work_pending());
        paint_retained_surface_in_window(&scene,bounds,window);let progress=paint2d_pixel_selection_progress(&scene.host_id).unwrap();assert!(progress.0>0);
        paint_retained_surface_in_window(&scene,bounds,window);assert!(paint2d_pixel_selection_progress(&scene.host_id).unwrap().0>progress.0);
        let mut published=false;
        for _ in 0..100{let frame=paint_retained_surface_in_window(&scene,bounds,window);if frame.actions.iter().any(|action|action.action=="selectPixels"){published=true;break;}}
        paint_retained_surface_in_window(&scene,bounds,window);
        assert!(published);assert!(!paint2d_pixel_selection_work_pending());
        start(&mut input);assert!(paint2d_pixel_selection_work_pending());
        let target=retained_ui_engine::retained_scene_target(window,first.owner.node).unwrap();assert_eq!(target.host_id,scene.host_id);
        assert!(cancel_paint2d_pixel_selection(&target.host_id));assert!(!paint2d_pixel_selection_work_pending());
        assert!(paint_retained_surface_in_window(&scene,bounds,window).actions.iter().all(|action|action.action!="selectPixels"));
        let authority=semio_ui_scene_plane::Paint2dSelectionCancellation{actor:"user:fixture#client-a".into(),app_instance_id:7,window_id:window.into(),operation_id:"0020000000000001".into(),generation:"fffffffffffffffd".into()};
        scene.paint_2d.as_mut().unwrap().selection_cancellation=Some(authority);
        let admitted=paint_retained_surface_in_window(&scene,bounds,window);
        let cancel=retained_ui_engine::retained_selection_cancellation(&admitted.owner,"user:fixture#client-a",7).unwrap();
        assert_eq!(cancel.action,"cancelTypedOperation");assert_eq!(cancel.controller_id,"raster");
        assert_eq!(cancel.args.as_ref().unwrap().get("operationId").and_then(|value|value.as_str()),Some("0020000000000001"));
        assert_eq!(cancel.args.as_ref().unwrap().get("generation").and_then(|value|value.as_str()),Some("fffffffffffffffd"));
        assert!(retained_ui_engine::retained_selection_cancellation(&admitted.owner,"user:fixture#client-b",7).is_none());
        assert!(retained_ui_engine::retained_selection_cancellation(&admitted.owner,"user:fixture#client-a",8).is_none());
        scene.paint_2d.as_mut().unwrap().selection_cancellation.as_mut().unwrap().window_id="other-window".into();
        let foreign=paint_retained_surface_in_window(&scene,bounds,window);
        assert!(retained_ui_engine::retained_selection_cancellation(&foreign.owner,"user:fixture#client-a",7).is_none());
        close_retained_surface_fixture(window);
        assert!(retained_ui_engine::retained_selection_cancellation(&admitted.owner,"user:fixture#client-a",7).is_none());
    }
}
