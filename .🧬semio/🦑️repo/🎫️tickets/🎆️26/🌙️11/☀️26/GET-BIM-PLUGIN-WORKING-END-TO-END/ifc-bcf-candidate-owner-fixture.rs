#[test]
fn bcf_selection_resolves_to_the_emitted_wall_in_both_ifc_schemas() {
    use semio_s_artifact_bim_model_authored::standards::v1::subsets::any::io::bcf::{export_bcf_with_registry, read_document, resolver_for_registry};
    use semio_s_artifact_bim_model_ifc::standards::v1::subsets::any::io::export::ifc::model_to_artifact;
    use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::Issue;
    use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{IssuePriority, IssueStatus};
    let mut model = house();
    let id = "w-south";
    assert!(model.walls.contains_key(id));
    model.issues.cold_insert("identity-issue".into(), Issue {
        title: "Wall".into(), description: String::new(), status: IssueStatus::Open,
        priority: IssuePriority::Normal, assignee: String::new(), author: "author".into(),
        created: "2026-01-01".into(), labels: Vec::new(), elements: vec![id.into()], clash: None, viewpoint: None,
    });
    for schema in [Schema::Ifc2x3, Schema::Ifc4] {
        let artifact = model_to_artifact(schema, &model).expect("IFC export");
        let document = match schema {
            Schema::Ifc2x3 => codec::decode_document(artifact.bytes()).expect("IFC2X3 decode"),
            Schema::Ifc4 => codec::decode_ifc4(artifact.bytes()).expect("IFC4 decode"),
        };
        let products: Vec<_> = ["IFCWALL", "IFCWALLSTANDARDCASE"].into_iter()
            .flat_map(|entity| rows(&document, entity))
            .filter(|(_, args)| string(args, 7).as_deref() == Some(id))
            .map(|(_, args)| string(args, 0).expect("IFC GlobalId"))
            .collect();
        assert_eq!(products.len(), 1, "{schema:?}: one emitted wall");
        let registry = artifact.authored_guids();
        assert_eq!(registry.get(id), Some(&products[0]));
        let bytes = export_bcf_with_registry(&model, registry).expect("BCF export");
        let bcf = read_document(&bytes).expect("BCF read");
        let selection = &bcf.topics.iter().find(|topic| topic.title == "Wall").expect("issue").viewpoints[0].selection;
        assert_eq!(selection.as_slice(), products.as_slice());
        assert_eq!(resolver_for_registry(registry).expect("resolver")(&selection[0]), Some(id.to_string()));
        let mut missing = (*registry).clone();
        missing.remove(id);
        assert!(export_bcf_with_registry(&model, &missing).is_err());
        let mut duplicate = (*registry).clone();
        duplicate.insert("different-id".into(), products[0].clone());
        assert!(export_bcf_with_registry(&model, &duplicate).is_err());
    }
}
