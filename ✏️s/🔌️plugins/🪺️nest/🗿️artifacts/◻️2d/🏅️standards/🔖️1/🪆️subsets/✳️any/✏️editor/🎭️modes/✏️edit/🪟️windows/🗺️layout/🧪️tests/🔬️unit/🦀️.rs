//! 🧪️ The canvas surface.

use super::*;

#[test]
fn the_canvas_renders_every_bundled_example() {
    for document in crate::examples::documents() {
        let tree = render(&document, &Nest2dConfig::default(), &Marks { labels: true, ..Marks::default() }, Locale::En).expect("canvas surface");
        semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::ComponentTree::new(tree)).expect("projects");
    }
}

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("host input fixture")
}

/// 🖱️ The canvas host wires pointers, drops and the camera only for actions, never for commands, and a release that drops writes the document.
#[test]
fn the_layout_window_owns_every_action_its_host_sends() {
    let fixture = fixture();
    let app = crate::editor::nest2d::create_nest2d_editor();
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
    let fixture = fixture();
    let args = semio_framework_pack_json::parse(&fixture["setCamera"]["args"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("args");
    let mut args = Some(semio_framework_pack_json::to_dsl_value(&args));
    let command = crate::editor::nest2d::Nest2dEditor::command_from_action("setCamera", &mut args, &mut None).expect("command");
    let camera: Vec<f64> = fixture["setCamera"]["camera"].as_array().expect("camera").iter().filter_map(serde_json::Value::as_f64).collect();
    assert_eq!(command, crate::editor::nest2d::Nest2dEditorCommand::ChangeCamera { x: camera[0], y: camera[1], zoom: camera[2] });
}
