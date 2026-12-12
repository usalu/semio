#[test]
fn bcf_selection_names_the_emitted_wall_in_both_ifc_schemas() {
    use semio_s_artifact_bim_model_authored::standards::v1::subsets::any::io::bcf::{export_bcf, read_document};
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
    let bcf = read_document(&export_bcf(&model).expect("BCF export")).expect("BCF read");
    let selection = &bcf.topics.iter().find(|topic| topic.title == "Wall").expect("issue").viewpoints[0].selection;
    assert_eq!(selection.len(), 1);
    for schema in [Schema::Ifc2x3, Schema::Ifc4] {
        let document = document_in(schema, &model);
        let products: Vec<_> = ["IFCWALL", "IFCWALLSTANDARDCASE"].into_iter()
            .flat_map(|entity| rows(&document, entity))
            .filter(|(_, args)| string(args, 7).as_deref() == Some(id))
            .map(|(_, args)| string(args, 0).expect("IFC GlobalId"))
            .collect();
        assert_eq!(products.len(), 1, "{schema:?}: one emitted wall");
        assert_eq!(selection[0], products[0], "{schema:?}: BCF selection resolves to the emitted wall");
    }
}
