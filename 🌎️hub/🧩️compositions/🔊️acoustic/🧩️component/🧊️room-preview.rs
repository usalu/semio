//! 🧊️ Native room viewport using the shared world scene contract.

use semio_acoustic_simulation::{Position, Scene};
use semio_framework_pack_json::{json, to_json_string};
use semio_plugin::{BuiltNode, Locale, LocalizedLabel, UiAssemblyResult, WindowKindDefinition, WindowOptions, WorldProjectionConfig, WorldSunConfig};
use semio_ui_contract::SurfaceKind;

pub(super) const KEY: &str = "acoustic.room.preview";

/// 🪟️ Registers the native room preview and its host-owned viewport.
pub(super) fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        id: KEY.into(),
        label: LocalizedLabel::native("Room preview", "Raumvorschau"),
        body_key: KEY.into(),
        surface_kind: semio_plugin::SurfaceKind::World3d,
        icon_id: "box".into(),
        options: WindowOptions::default(),
        actions: Vec::new(),
        initial_utility_id: None,
        utilities: Vec::new(),
        interactions: Vec::new(),
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
    }
}

fn coordinates(position: Position) -> [f64; 3] {
    [position.x, position.y, position.z]
}


fn path_segment(id: &str, from: Position, to: Position, width: f64, color: &str, label: Option<&str>) -> Option<semio_framework_pack_json::Value> {
    let path = super::room_bounds::segment_box(coordinates(from), coordinates(to), width)?;
    Some(json!({
        "id": id, "meshId": "box", "position": path.centre, "rotation": path.rotation,
        "scale": path.scale, "color": color, "label": label, "selected": false, "hovered": false,
    }))
}


fn reflection_label(wall: &str, locale: Locale) -> &'static str {
    let (english, german) = match wall {
        "left" => ("Left wall reflection", "Reflexion an der linken Wand"),
        "right" => ("Right wall reflection", "Reflexion an der rechten Wand"),
        "front" => ("Front wall reflection", "Reflexion an der vorderen Wand"),
        "back" => ("Back wall reflection", "Reflexion an der hinteren Wand"),
        "floor" => ("Floor reflection", "Bodenreflexion"),
        "ceiling" => ("Ceiling reflection", "Deckenreflexion"),
        _ => ("First reflection", "Erstreflexion"),
    };
    semio_plugin::surface_name(locale, english, german)
}

fn append_propagation(instances: &mut Vec<semio_framework_pack_json::Value>, scene: &Scene, locale: Locale, width: f64) {
    let Some((source, receiver)) = scene.sources.first().zip(scene.receivers.first()) else { return; };
    let direct = semio_plugin::surface_name(locale, "Direct sound", "Direktschall");
    instances.extend(path_segment("acoustic-direct", source.position, receiver.position, width, "#0284c7", Some(direct)));
    for path in semio_acoustic_simulation::first_order_reflections(&scene.room, source, receiver) {
        if path.energy <= 0.0 { continue; }
        let bounce = path.points[0];
        let wall = path.boundaries[0];
        instances.extend(path_segment(
            &format!("acoustic-reflection-{wall}-out"), source.position, bounce, width * 0.5,
            "#d97706", Some(reflection_label(wall, locale)),
        ));
        instances.extend(path_segment(
            &format!("acoustic-reflection-{wall}-in"), bounce, receiver.position, width * 0.5,
            "#d97706", None,
        ));
    }
}

fn fixtures(scene: &Scene, locale: Locale) -> Vec<semio_framework_pack_json::Value> {
    let dimensions = [scene.room.width, scene.room.depth, scene.room.height];
    let thickness = super::room_bounds::edge_thickness(dimensions);
    let mut instances = Vec::with_capacity(25 + scene.sources.len() + scene.receivers.len());
    for (index, (position, scale)) in super::room_bounds::edge_boxes(dimensions).into_iter().enumerate() {
        instances.push(json!({
            "id": format!("edge-{index}"), "meshId": "box", "position": position,
            "rotation": [0.0, 0.0, 0.0, 1.0], "scale": scale,
            "selected": false, "hovered": false,
        }));
    }
    let marker_scale = [thickness * 5.0; 3];
    let source_label = semio_plugin::surface_name(locale, "Source", "Quelle");
    let listener_label = semio_plugin::surface_name(locale, "Listener", "Hörposition");
    let sources = scene.sources.iter().enumerate().map(|(index, point)| {
        let mesh = match point.directivity {
            semio_acoustic_simulation::Directivity::Omni => "sphere",
            semio_acoustic_simulation::Directivity::Cardioid => "cone",
        };
        ("source", mesh, source_label, index, point.id.as_str(), point.position, point.heading)
    });
    let listeners = scene.receivers.iter().enumerate().map(|(index, point)| {
        ("listener", "cone", listener_label, index, point.id.as_str(), point.position, point.heading)
    });
    for (role, kind, label, index, id, position, heading) in sources.chain(listeners) {
        let half = -heading.to_radians() * 0.5;
        let rotation = [0.0, 0.0, half.sin(), half.cos()];
        instances.push(json!({
            "id": format!("{role}-{index}"), "meshId": kind, "position": coordinates(position),
            "rotation": rotation, "scale": marker_scale,
            "label": format!("{label} {id}"), "selected": false, "hovered": false,
        }));
    }
    append_propagation(&mut instances, scene, locale, thickness);
    instances
}

/// 🧭️ Renders the room bounds and the current source and listener positions in metres.
pub(super) fn render(room: &Scene, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let dimensions = [room.room.width, room.room.depth, room.room.height];
    let centre = dimensions.map(|length| length * 0.5);
    let extent = dimensions.into_iter().fold(0.0, f64::max);
    let camera = [centre[0] + extent * 1.45, centre[1] - extent * 1.7, centre[2] + extent * 1.15];
    let scene = semio_plugin::world3d_scene(
        semio_plugin::world3d_camera_projection_json(camera, centre, Some([0.0, 0.0, 1.0]), 1.0, &WorldProjectionConfig::default()),
        to_json_string(&json!([{"id":"box","kind":"box"},{"id":"sphere","kind":"sphere"},{"id":"cone","kind":"cone"}])),
        to_json_string(&semio_framework_pack_json::Value::Array(fixtures(room, locale))),
        semio_plugin::world3d_selection_json("single", &[], None),
        &WorldSunConfig::default(),
    );
    let title = semio_plugin::surface_name(locale, "Room and sound paths", "Raum und Schallwege");
    let description = semio_plugin::surface_name(locale,
        "Sound paths for the first source and listener. A thick blue line shows direct sound. Thin amber lines show first reflections.",
        "Schallwege für die erste Quelle und Hörposition. Eine dicke blaue Linie zeigt den Direktschall. Dünne orange Linien zeigen Erstreflexionen.",
    );
    semio_plugin::scene_surface_owned(KEY, SurfaceKind::World3d, scene, title, Some(description))
}

#[cfg(test)]
mod tests {
    use super::*;


    #[test]
    fn preview_shows_direct_and_first_reflections_for_the_first_pair() {
        let mut scene = semio_acoustic_simulation::default_scene();
        let initial = fixtures(&scene, Locale::En);
        let id = |item: &semio_framework_pack_json::Value| item.get("id").and_then(semio_framework_pack_json::Value::as_str).unwrap_or_default().to_owned();
        assert_eq!(initial.iter().filter(|item| id(item) == "acoustic-direct").count(), 1);
        assert_eq!(initial.iter().filter(|item| id(item).starts_with("acoustic-reflection-")).count(), 12);
        scene.room.boundaries[4] = [1.0; 6];
        let treated = fixtures(&scene, Locale::De);
        assert!(!treated.iter().any(|item| id(item).starts_with("acoustic-reflection-floor-")));
        assert_eq!(treated.iter().filter(|item| id(item).starts_with("acoustic-reflection-")).count(), 10);
    }

    #[test]
    fn preview_admits_the_largest_room_with_long_unicode_names() {
        let mut scene = semio_acoustic_simulation::default_scene();
        let source = scene.sources[0].clone();
        let receiver = scene.receivers[0].clone();
        scene.sources = (0..semio_acoustic_simulation::MAX_POINTS).map(|index| {
            let mut item = source.clone();
            item.id = format!("{}-{index}", "🎧".repeat(126));
            item
        }).collect();
        scene.receivers = (0..semio_acoustic_simulation::MAX_POINTS).map(|index| {
            let mut item = receiver.clone();
            item.id = format!("{}-{index}", "🔊".repeat(126));
            item
        }).collect();
        assert!(semio_acoustic_simulation::validate_scene(&scene).is_empty());
        let instances = fixtures(&scene, Locale::En);
        assert_eq!(instances.len(), 12 + 2 * semio_acoustic_simulation::MAX_POINTS + 13);
        assert!(instances.iter().all(|item| item.get("id").and_then(semio_framework_pack_json::Value::as_str).is_some_and(|id| id.len() < 32)));
        assert!(render(&scene, Locale::En).is_ok());
    }

    #[test]
    fn preview_builds_twelve_edges_and_tracks_current_endpoints() {
        let mut room = semio_acoustic_simulation::default_scene();
        room.room.width = 9.0;
        room.sources[0].position.x = 2.5;
        room.receivers[0].heading = 90.0;
        let instances = fixtures(&room, Locale::De);
        let edges: Vec<_> = instances.iter().filter(|value| value.get("id").and_then(semio_framework_pack_json::Value::as_str).is_some_and(|id| id.starts_with("edge-"))).collect();
        assert_eq!(edges.len(), 12);
        assert!(edges.iter().any(|value| value.get("position").and_then(semio_framework_pack_json::Value::as_array).and_then(|values| values.first()).and_then(semio_framework_pack_json::Value::as_f64) == Some(9.0)));
        let source = instances.iter().find(|value| value.get("meshId").and_then(semio_framework_pack_json::Value::as_str) == Some("sphere")).unwrap();
        assert_eq!(source.get("position").and_then(semio_framework_pack_json::Value::as_array).and_then(|values| values.first()).and_then(semio_framework_pack_json::Value::as_f64), Some(2.5));
        assert!(source.get("label").and_then(semio_framework_pack_json::Value::as_str).unwrap().starts_with("Quelle "));
        let listener = instances.iter().find(|value| value.get("meshId").and_then(semio_framework_pack_json::Value::as_str) == Some("cone")).unwrap();
        let rotation = listener.get("rotation").and_then(semio_framework_pack_json::Value::as_array).unwrap();
        assert!((rotation[2].as_f64().unwrap() + std::f64::consts::FRAC_1_SQRT_2).abs() < 1e-12);
        let markers = instances.iter().filter(|item| matches!(
            item.get("meshId").and_then(semio_framework_pack_json::Value::as_str),
            Some("sphere" | "cone")
        ));
        assert_eq!(markers.count(), room.sources.len() + room.receivers.len());
    }
}
