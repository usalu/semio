use super::*;

#[test]
fn export_targets_only_5d_representations() {
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in rows {
        let selection = row["selection"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_string()).collect::<Vec<_>>();
        let got = match target(&selection) {
            Target::Unique => "unique",
            Target::Exact(id) => id,
            Target::Choose => "choose",
        };
        assert_eq!(got, row["target"].as_str().unwrap());
    }
}

#[test]
fn export_declares_its_retained_transport_and_host_only_work() {
    let definition = create_block5d_app();
    let action = definition.commands.iter().find(|action| action.id == COMMAND).unwrap();
    assert!(action.args.iter().any(|arg| arg.id == "retainedByteRangeTransport"));
    assert_eq!(ExportFactory::TOOL_IDS, &[COMMAND]);
    assert_eq!(ExportFactory::PUBLICATION_CONTRACTS[0].lanes, &[ArtifactToolPublicationLane::HostOnly]);
}
