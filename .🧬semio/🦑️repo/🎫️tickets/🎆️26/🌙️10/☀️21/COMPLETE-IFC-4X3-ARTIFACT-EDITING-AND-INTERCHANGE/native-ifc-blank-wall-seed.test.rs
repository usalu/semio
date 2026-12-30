// Ticket-only test splice for the existing IFC4x3 editor tests module.
// This invokes the cold planner and mutation algebra, not the mounted Hub actor.
#[test]
fn blank_reference_can_plan_a_persisted_wall_from_details_controls() {
    use semio_s_artifact_stdio_contract::editing::{SnapshotEditEvent, SnapshotEditingEditor, SnapshotDetailsProvider, SnapshotDetailPathSegment as P};
    use semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::IfcValue;
    let mut snapshot = Ifc4x3AnyEditor::reference_birth().unwrap()().unwrap();
    assert!(snapshot.entities.is_empty());
    let provider = crate::details::Ifc4x3DetailsProvider::new(&snapshot);
    let entities = vec![P::Key("entities".into())];
    assert!(provider.allows_collection_insert(&entities));
    let template = provider.creation_template(&entities, true).expect("real details template");
    let insert = SnapshotEditEvent::InsertValue { path: "/entities/-".into(), value: template };
    assert!(<Ifc4x3AnyEditor as SnapshotEditingEditor>::snapshot_edit_is_admitted(&insert, &snapshot));
    let emit = <Ifc4x3AnyEditor as SnapshotEditingEditor>::snapshot_edit_emit(&insert, &snapshot).unwrap();
    assert!(!emit.artifact_mutations.is_empty());
    for mutation in emit.artifact_mutations { let diff = protocol::ColdMutation::diff(&mutation, &snapshot); snapshot = protocol::apply_diff_cold(diff.diff(), &snapshot).unwrap(); }
    assert_eq!(snapshot.entities.len(), 1);
    let id = snapshot.entities[0].id;
    assert_eq!(id, 1);
    assert_eq!(snapshot.entities[0].name, "IFCCARTESIANPOINT");
    let provider = crate::details::Ifc4x3DetailsProvider::new(&snapshot);
    let path = vec![P::Key("entities".into()), P::Index(0)];
    let wall = (0..provider.variant_count(&path, semio_ui_locale::Locale::En)).filter_map(|index| provider.variant(&path, semio_ui_locale::Locale::En, index)).find(|variant| variant.label == "IFCWALL").expect("catalogued wall variant");
    let switch = SnapshotEditEvent::SetValue { path: "/entities/0".into(), value: wall.value };
    assert!(<Ifc4x3AnyEditor as SnapshotEditingEditor>::snapshot_edit_is_admitted(&switch, &snapshot));
    let emit = <Ifc4x3AnyEditor as SnapshotEditingEditor>::snapshot_edit_emit(&switch, &snapshot).unwrap();
    assert!(!emit.artifact_mutations.is_empty());
    for mutation in emit.artifact_mutations { let diff = protocol::ColdMutation::diff(&mutation, &snapshot); snapshot = protocol::apply_diff_cold(diff.diff(), &snapshot).unwrap(); }
    let wall = &snapshot.entities[0];
    assert_eq!(wall.id, id);
    assert_eq!(wall.name, "IFCWALL");
    let Some(IfcValue::String(global_id)) = wall.args.first() else { panic!("wall needs GlobalId") };
    assert_eq!(global_id.len(), 22);
}
