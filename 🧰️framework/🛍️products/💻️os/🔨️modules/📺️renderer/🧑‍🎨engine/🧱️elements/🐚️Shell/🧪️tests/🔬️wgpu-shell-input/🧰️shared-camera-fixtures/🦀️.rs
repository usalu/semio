/// 🎟️ The fuel one pointer-test turn is quoted: a paint or document-close turn posts one unit per node, which the one-unit default turn cannot hold.
const TEST_TURN_WORK: u64 = 1 << 20;


fn canvas_pointer_record(id: u64, key: &str, scene: &semio_ui_scene_plane::Canvas2dScene) -> ui_contract::UiNodeRecord {
    let surface = semio_ui_scene_surface::encode(ui_contract::SurfaceKind::Canvas2d, scene).expect("bounded Canvas2d scene encodes");
    tree_pointer_record(id, key, ui_contract::Component::Surface(surface), &[], None)
}


fn canvas_action_args(action: &ActionDescriptor) -> Value {
    dsl_value_as_json(action.args.as_ref().expect("Canvas2d action args"))
}
