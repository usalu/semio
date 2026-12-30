use super::*;
use semio_s_artifact_stdio_dwg_snapshot_objects::DwgLogicalObjectBody;
use semio_s_artifact_stdio_dwg_snapshot_objects_entities::DwgEntityBody;
use semio_s_artifact_stdio_dwg_examples::examples::demo;
use semio_s_artifact_stdio_dwg_snapshot::standards::v_ac1024::subsets::any::schema::snapshot::DwgSnapshot as Snapshot;
use semio_s_artifact_stdio_dwg_geometry::standards::v_ac1024::subsets::any::schema::geometry::{DwgColor, DwgDrawing, DwgEntity, DwgGeometry, DwgLayer};

fn grid(count: usize) -> Snapshot {
    let entities = (0..count).map(|index| {
        let (x, y) = ((index % 200) as f64 * 10.0, (index / 200) as f64 * 10.0);
        DwgEntity { layer: 0, color: DwgColor::ByLayer, geometry: DwgGeometry::Line { start: [x, y, 0.0], end: [x + 8.0, y + 8.0, 0.0] } }
    }).collect();
    Snapshot::from_drawing(&DwgDrawing { layers: vec![DwgLayer::default()], entities, ..DwgDrawing::default() }).unwrap()
}

#[test]
fn the_window_declares_only_window_utilities() {
    let definition = definition();
    assert_eq!(definition.id, WINDOW_KIND_ID);
    assert_eq!(definition.utilities.len(), commands::UTILITY_IDS.len());
    assert!(definition.initial_utility_id.is_none());
}

#[test]
fn a_gesture_changes_only_the_overlay_lane() {
    let snapshot = demo::snapshot();
    let mut session = DwgSession { tool: "rectangle".into(), points: vec![[0.0, 0.0]], ..DwgSession::default() };
    session.cursor = Some([100.0, 50.0]);
    let first = scene_payload(&snapshot, &session, &[], Locale::En);
    session.cursor = Some([120.0, 70.0]);
    let second = scene_payload(&snapshot, &session, &[], Locale::En);
    assert_eq!(first.layers_json.split("},{").count(), second.layers_json.split("},{").count());
    assert_ne!(first.overlay_layers_json, second.overlay_layers_json);
    assert!(second.overlay_layers_json.unwrap().contains("120, 70"));
}

#[test]
fn selection_marks_grips_and_the_crossing_window_is_dashed() {
    let snapshot = demo::snapshot();
    let scene = canvas::scene(&snapshot, 0);
    let handle = interaction::selectable(&scene)[0];
    let session = DwgSession { press: Some([50.0, 50.0]), cursor: Some([10.0, 10.0]), ..DwgSession::default() };
    let marks = overlay(&scene, &session, &[handle], Locale::De);
    assert!(marks.contains("accent") && marks.contains("success") && marks.contains("\"dash\""));
}

#[test]
fn the_meta_record_offers_the_entry_line_only_when_opened() {
    let snapshot = demo::snapshot();
    let scene = canvas::scene(&snapshot, 0);
    let mut session = DwgSession::default();
    assert!(!meta(&scene, &session, Locale::En).contains("textEntry"));
    session.input_open = true;
    assert!(meta(&scene, &session, Locale::De).contains("Koordinate oder Wert"));
}

#[test]
fn ghost_transforms_move_and_mirror_in_canvas_coordinates() {
    assert_eq!(ghost_transform([0.0, 0.0], "move", &[[0.0, 0.0]], [5.0, 5.0]), Some([1.0, 0.0, 0.0, 1.0, 5.0, -5.0]));
    let mirror = ghost_transform([0.0, 0.0], "mirror", &[[0.0, 0.0]], [1.0, 0.0]).unwrap();
    assert!((mirror[0] - 1.0).abs() < 1e-12 && (mirror[3] + 1.0).abs() < 1e-12);
}

/// ⚖️ Performance law: with 20 000 objects, a pointer move repaints only the overlay from the cached scene, and one edit
/// updates the scene without rebuilding it.
#[test]
fn a_large_drawing_stays_interactive() {
    let snapshot = grid(20_000);
    let session = DwgSession { camera: [1000.0, -500.0, 0.5], ..DwgSession::default() };
    let cold = std::time::Instant::now();
    scene_payload(&snapshot, &session, &[], Locale::En);
    let cold = cold.elapsed();
    let mut moving = session.clone();
    moving.tool = "line".into();
    moving.points = vec![[0.0, 0.0]];
    let warm = std::time::Instant::now();
    for step in 0..10 {
        moving.cursor = Some([f64::from(step), 1.0]);
        scene_payload(&snapshot, &moving, &[], Locale::En);
    }
    let warm = warm.elapsed() / 10;
    assert!(warm * 4 < cold, "a move ({warm:?}) must cost far less than the first paint ({cold:?})");
    assert!(warm < std::time::Duration::from_millis(250), "{warm:?}");
}

/// 🧾️ What one repaint put on the canvas lanes.
struct Published {
    manifest: String,
    overlay: String,
    painted: u64,
}

fn publish(snapshot: &Snapshot, session: &DwgSession, selection: &[u64]) -> Published {
    present("laws", snapshot, session, selection, Locale::En, |_, payload, picture| Published { manifest: picture.manifest().lane().to_owned(), overlay: payload.overlay_layers_json.unwrap_or_default(), painted: picture.painted() }).unwrap()
}

fn entries(manifest: &str) -> std::collections::BTreeSet<&str> {
    manifest.trim_start_matches('[').trim_end_matches(']').split_inclusive('}').map(|entry| entry.trim_start_matches(',')).collect()
}

fn contents(manifest: &str) -> std::collections::BTreeMap<&str, usize> {
    manifest.split("\"content\":\"").skip(1).flat_map(|tail| tail.split('"').next().unwrap().split('+')).map(|part| (part, part.split_once('.').unwrap().1.parse().unwrap())).collect()
}

/// 🧮️ Bytes a receiver of `before` still has to be sent for `after`: a changed overlay, new manifest entries and new chunks.
fn sent(before: &Published, after: &Published) -> usize {
    let held = contents(&before.manifest);
    let listed = entries(&before.manifest);
    let overlay = if before.overlay == after.overlay { 0 } else { after.overlay.len() };
    overlay + entries(&after.manifest).difference(&listed).map(|entry| entry.len()).sum::<usize>() + contents(&after.manifest).iter().filter(|(key, _)| !held.contains_key(*key)).map(|(_, bytes)| bytes).sum::<usize>()
}

/// ⚖️ Publication law: on 100 000 objects hover, selection, a camera change and a one-object move send a bounded number of
/// bytes, far below the whole picture.
#[test]
fn a_repaint_of_100_000_objects_sends_only_what_changed() {
    let snapshot = grid(100_000);
    let handle = canvas::scene(&snapshot, 0).items()[50_000].handle;
    let mut session = DwgSession { camera: [1000.0, -2500.0, 0.5], ..DwgSession::default() };
    let first = publish(&snapshot, &session, &[]);
    let whole: usize = contents(&first.manifest).values().sum();
    assert!(whole > 10_000_000, "{whole}");
    assert!(first.manifest.len() < 256 * 1024, "{}", first.manifest.len());

    session.hover = handle;
    let hovered = publish(&snapshot, &session, &[]);
    assert_eq!(hovered.manifest, first.manifest);
    assert!(sent(&first, &hovered) < 2_000, "{}", sent(&first, &hovered));

    let selected = publish(&snapshot, &session, &[handle]);
    assert!(sent(&hovered, &selected) < 4_000, "{}", sent(&hovered, &selected));

    session.camera = [1200.0, -2400.0, 0.6];
    let panned = publish(&snapshot, &session, &[handle]);
    session.camera = [1200.0, -2400.0, 2.0];
    let zoomed = publish(&snapshot, &session, &[handle]);
    assert!(sent(&selected, &panned) < 4_000, "{}", sent(&selected, &panned));
    assert!(sent(&panned, &zoomed) < 4_000, "{}", sent(&panned, &zoomed));

    let mut moved = snapshot.clone();
    let object = moved.drawing.objects.iter_mut().find(|object| object.handle == handle).unwrap();
    let Some(DwgLogicalObjectBody::Entity(DwgEntityBody::Line(line))) = object.body.as_mut() else { panic!("a line") };
    line.start[0] += 1.0;
    line.end[0] += 1.0;
    let edited = publish(&moved, &session, &[handle]);
    assert!(edited.painted - zoomed.painted <= 2, "{}", edited.painted - zoomed.painted);
    assert!(sent(&zoomed, &edited) < 48 * 1024, "{}", sent(&zoomed, &edited));

    session.camera[2] = 0.01;
    let far = publish(&moved, &session, &[handle]);
    assert!(contents(&far.manifest).values().sum::<usize>() * 100 < whole, "sub-pixel objects are not sent");
}
