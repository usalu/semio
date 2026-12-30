
#[test]
fn cached_scene_tracks_reordered_objects_from_an_actual_diff() {
    use semio_s_artifact_stdio_dwg_snapshot_objects::{DwgLogicalObject, DwgLogicalObjectBody};
    use semio_s_artifact_stdio_dwg_snapshot_objects_entities::{DwgEntityBody, DwgEntityCommon, DwgLineEntity};
    use semio_s_artifact_stdio_dwg_mutations::standards::v_ac1024::subsets::any::schema::mutations::edit_objects::EditObjects;
    use semio_s_artifact_stdio_dwg_scene::DwgSpace;
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let mut snapshot = super::super::DwgSnapshot::default();
    for handle in 1..=3u64 {
        let line = DwgLineEntity { common: DwgEntityCommon::default(), start: vec![0.0, 0.0, 0.0], end: vec![handle as f64, 4.0, 0.0], thickness: 0.0, extrusion: vec![0.0, 0.0, 1.0] };
        snapshot.drawing.objects.push(DwgLogicalObject { handle, body: Some(DwgLogicalObjectBody::Entity(DwgEntityBody::Line(line))), ..Default::default() });
    }
    let before = super::super::pinned(Some([51; 32]), || super::super::scene(&snapshot, 0));
    assert_eq!(before.items().iter().map(|item| item.handle).collect::<Vec<_>>(), vec![1, 2, 3]);
    let moved = snapshot.drawing.objects[0].clone();
    let mut change = EditObjects::default().change();
    change.removed.push(1);
    change.put.resize_with(1, Default::default);
    change.put[0].at = Some(1);
    change.put[0].object = moved;
    change.apply_to_drawing(&mut snapshot.drawing);
    assert_eq!(snapshot.drawing.objects.iter().map(|object| object.handle).collect::<Vec<_>>(), vec![2, 1, 3]);
    let after = super::super::pinned(Some([52; 32]), || super::super::scene(&snapshot, 0));
    let fresh = Rc::new(DwgScene::build(&snapshot.drawing, &snapshot.header, DwgSpace::Model));
    assert_eq!(fresh.items().iter().map(|item| item.handle).collect::<Vec<_>>(), vec![2, 1, 3]);
    assert_eq!(after.items().iter().map(|item| item.handle).collect::<Vec<_>>(), fresh.items().iter().map(|item| item.handle).collect::<Vec<_>>());
    let style = DwgCanvasStyle { dark: Some(false), lineweights: false, zoom: 1.0, detail: false };
    let mut actual = DwgPicture::default();
    let mut expected = DwgPicture::default();
    actual.update(&after, style, &[], "{\"id\":\"meta\"}".into(), &[]).unwrap();
    expected.update(&fresh, style, &[], "{\"id\":\"meta\"}".into(), &[]).unwrap();
    assert_eq!(actual.manifest().inline(), expected.manifest().inline());
}

#[test]
fn a_later_edit_keeps_a_reordered_layer_dependency() {
    use semio_s_artifact_stdio_dwg_snapshot_objects::{DwgLogicalObject, DwgLogicalObjectBody};
    use semio_s_artifact_stdio_dwg_snapshot_objects_entities::{DwgEntityBody, DwgEntityCommon, DwgLineEntity};
    use semio_s_artifact_stdio_dwg_snapshot_objects_tables::{DwgComplexColor, DwgComplexColorValue, DwgLayerTableRecord, DwgTableRecordBody};
    use semio_s_artifact_stdio_dwg_mutations::standards::v_ac1024::subsets::any::schema::mutations::edit_objects::EditObjects;
    use semio_s_artifact_stdio_dwg_scene::DwgSpace;
    let mut snapshot = super::super::DwgSnapshot::default();
    let color = DwgComplexColor { value: DwgComplexColorValue::ByColor { red: 255, green: 0, blue: 0 }, ..Default::default() };
    let layer = DwgLayerTableRecord { color, plottable: true, ..Default::default() };
    snapshot.drawing.objects.push(DwgLogicalObject { handle: 1, body: Some(DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::Layer(layer))), ..Default::default() });
    for handle in 2..=3u64 {
        let line = DwgLineEntity { common: DwgEntityCommon { layer_handle: 1, ..Default::default() }, start: vec![0.0, 0.0, 0.0], end: vec![handle as f64, 4.0, 0.0], thickness: 0.0, extrusion: vec![0.0, 0.0, 1.0] };
        snapshot.drawing.objects.push(DwgLogicalObject { handle, body: Some(DwgLogicalObjectBody::Entity(DwgEntityBody::Line(line))), ..Default::default() });
    }
    let initial = super::super::pinned(Some([61; 32]), || super::super::scene(&snapshot, 0));
    assert!(!initial.items_of(3).is_empty());
    let moved = snapshot.drawing.objects[0].clone();
    let mut change = EditObjects::default().change();
    change.removed.push(1);
    change.put.resize_with(1, Default::default);
    change.put[0].at = Some(1);
    change.put[0].object = moved;
    change.apply_to_drawing(&mut snapshot.drawing);
    let reordered = super::super::pinned(Some([62; 32]), || super::super::scene(&snapshot, 0));
    assert!(!reordered.items_of(3).is_empty());
    let Some(DwgLogicalObjectBody::Entity(DwgEntityBody::Line(line))) = snapshot.drawing.objects[2].body.as_mut() else { panic!("expected line") };
    line.end[0] += 1.0;
    let after = super::super::pinned(Some([63; 32]), || super::super::scene(&snapshot, 0));
    let fresh = DwgScene::build(&snapshot.drawing, &snapshot.header, DwgSpace::Model);
    assert_eq!(after.items_of(3).len(), 1);
    assert_eq!(fresh.items_of(3).len(), 1);
    assert_eq!(after.items_of(3)[0].color, fresh.items_of(3)[0].color);
    assert_eq!(after.items_of(3)[0].foreground, fresh.items_of(3)[0].foreground);
}

#[test]
fn scene_order_admission_matches_neutral_cases() {
    use semio_s_artifact_stdio_dwg_snapshot_objects::DwgLogicalObject;
    fn objects(text: &str) -> Vec<DwgLogicalObject> {
        text.split("|").filter(|value| !value.is_empty()).map(|value| DwgLogicalObject { handle: value.parse().unwrap(), ..Default::default() }).collect()
    }
    for row in include_str!("\u{1f9eb}\uFE0Ffixtures/scene-order.csv").lines().skip(1) {
        let fields: Vec<_> = row.split(",").collect();
        assert_eq!(fields.len(), 4);
        assert_eq!(super::super::can_increment_scene_order(&objects(fields[1]), &objects(fields[2])), fields[3] == "true", "{}", fields[0]);
    }
}

#[test]
fn empty_cache_startup_and_unchanged_revision_reuse_the_scene() {
    let snapshot = super::super::DwgSnapshot::default();
    let first = super::super::pinned(Some([71; 32]), || super::super::scene(&snapshot, 0));
    assert!(first.items().is_empty());
    let next = super::super::pinned(Some([72; 32]), || super::super::scene(&snapshot, 0));
    assert!(next.items().is_empty());
    assert!(Rc::ptr_eq(&first, &next));
}
