//! 🧪️ The GIS Map binding decodes the canonical proposal preview, refuses every substitution by kind, and answers the default Map's fixed-three members.

use super::*;

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🗳️gis-map-proposal-approval-v1/🔣️.json")).expect("proposal fixture")
}

#[test]
fn the_gis_map_preview_decodes_the_canonical_proposal_into_its_exact_region() {
    let fixture = fixture();
    let job_id = fixture["sampleJobId"].as_str().expect("sample job");
    let preview = GisMapInferenceBindingV1.preview(job_id, fixture["proposalCanonical"].as_str().expect("canonical proposal").as_bytes()).expect("canonical preview");
    assert_eq!(serde_json::json!(preview.region_id), fixture["preview"]["regionId"]);
    assert_eq!(serde_json::json!(preview.ring), fixture["preview"]["ring"]);
}

#[test]
fn the_gis_map_preview_refuses_each_substitution_by_kind() {
    let fixture = fixture();
    let job_id = fixture["sampleJobId"].as_str().expect("sample job");
    let proposal = || serde_json::from_str::<serde_json::Value>(fixture["proposalCanonical"].as_str().expect("proposal")).expect("proposal value");
    assert_eq!(gis_map_region_preview(job_id, b"{\"DeleteRegion\":{\"id\":\"inference-11111111111111111111111111111111\"}}").err(), Some(MapBindingRefusalV1::Composition));
    for (name, value, pointer, expected) in [
        ("wrong-region-id", serde_json::json!("substituted"), "/CreateRegion/item/id", MapBindingRefusalV1::Composition),
        ("wrong-kind", serde_json::json!("route"), "/CreateRegion/item/data/kind", MapBindingRefusalV1::Composition),
        ("short-ring", serde_json::json!([[7, 46], [9, 46], [9, 48], [7, 46]]), "/CreateRegion/item/data/ring", MapBindingRefusalV1::Bounds),
        ("reordered-ring", serde_json::json!([[7, 46], [7, 48], [9, 48], [9, 46], [7, 46]]), "/CreateRegion/item/data/ring", MapBindingRefusalV1::Composition),
        ("out-of-range-ring", serde_json::json!([[-181, 46], [9, 46], [9, 48], [-181, 48], [-181, 46]]), "/CreateRegion/item/data/ring", MapBindingRefusalV1::Composition),
    ] {
        let mut candidate = proposal();
        *candidate.pointer_mut(pointer).unwrap_or_else(|| panic!("{name} pointer")) = value;
        assert_eq!(gis_map_region_preview(job_id, &serde_json::to_vec(&candidate).expect("candidate bytes")).err(), Some(expected), "{name}");
    }
    assert_eq!(gis_map_region_preview(job_id, b"{").err(), Some(MapBindingRefusalV1::Undecodable));
}

#[test]
fn the_default_gis_map_owns_exactly_the_fixed_three_commit_members() {
    let pack = semio_s_artifact_gis_gismap::standards::v1::subsets::any::io::text::snapshot::default_document().encode_pack();
    let members = GisMapInferenceBindingV1.composed_children(&pack).expect("default Map members");
    assert_eq!(members.as_slice(), GisMapInferenceBindingV1.commit_members());
    assert_eq!(GisMapInferenceBindingV1.commit_members(), <GisMapInferenceBindingV1 as ComposedMapCommitBindingV1>::COMMIT_MEMBERS);
    let parent = <GisMapInferenceBindingV1 as ComposedMapCommitBindingV1>::decode_parent(&pack).expect("default Map parent");
    let (drawing, value) = <GisMapInferenceBindingV1 as ComposedMapCommitBindingV1>::derived_members(&parent);
    assert_eq!(drawing, semio_s_artifact_gis_gismap::schema::gis_map_snapshot_to_drawing(&parent));
    assert_eq!(value, semio_s_artifact_gis_gismap::gis_map_value_from_descriptor_json(&semio_s_artifact_gis_gismap::standards::v1::subsets::any::io::text::snapshot::gis_map_descriptor_json(&parent)));
    assert_eq!(GisMapInferenceBindingV1.composed_children(&[0xff]), Err(MapBindingRefusalV1::Undecodable));
}

#[test]
fn the_gis_map_inference_runs_on_its_work_budget_and_cancels_through_its_checkpoint() {
    let pack = semio_s_artifact_gis_gismap::standards::v1::subsets::any::io::text::snapshot::default_document().encode_pack();
    let budget = WireArtifactInferenceBudget { allocation_bytes: 1 << 20, work_units: 1 << 12, recursion_depth: 64 };
    assert!(deterministic_map_inference(&pack, "job-bounded", &budget).is_ok(), "an ample budget completes");
    let cancelled = run_controlled(&pack, "job-cancelled", &budget, &mut |_| Err(ArtifactInferenceExecutionError::new("gis.gismap.inference.cancelled", "cancelled by the hub job")));
    assert_eq!(cancelled.err(), Some(MapBindingRefusalV1::Execution), "a refusing checkpoint cancels the run before any result");
}

/// 🌿️ A checkpoint pair with one earlier edit: its current parent is the replayed head, and the member Stores mounted over it
/// print a pair that still lists that edit.
#[test]
fn an_edited_checkpoint_pair_is_read_at_its_head_and_keeps_its_history() {
    use semio_os_kernel::os_store::text_format::{parse_document_pack, print_document_pack};
    let producer = semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer;
    let genesis = semio_s_artifact_gis_gismap::standards::v1::subsets::any::io::text::snapshot::default_document();
    let schema = semio_s_artifact_gis_gismap::GIS_MAP_SCHEMA;
    let envelope = semio_os_kernel::os_store::document_materialize::create_document_envelope::<GisMapSnapshot, GisMapMutation>(schema, "map", genesis.clone(), None, &producer);
    let baseline = ::semio_framework_async::poll::resolve_ready(print_document_pack(&envelope)).expect("genesis pair");
    drop(envelope.into_owners());
    let work = <GisMapInferenceBindingV1 as ComposedMapCommitBindingV1>::approval_work(&genesis, "earlier").expect("one Map mutation");
    let edit = semio_os_kernel::os_spr::Edit { line: None, id: "edit-earlier".into(), actor: Some("author".into()), forwards: vec![work.parent], inverse: work.parent_inverse.into(), mutation_meta: Vec::new(), verb: None, sequence_number: 1, started_at: "0".into(), finished_at: None };
    let events = semio_os_kernel::os_spr::mutation_envelope_from_edit::<GisMapSnapshot, GisMapMutation>(&edit, &semio_os_kernel::os_spr::ArtifactId("map".into()), &semio_os_kernel::os_spr::SchemaId(schema.into())).expect("ledger envelopes");
    let owners = semio_os_kernel::os_store::document_store_owners::funded_bounded_artifact_store_owners::<GisMapSnapshot, GisMapMutation>;
    let edited = ::semio_framework_async::poll::resolve_ready(semio_os_kernel::os_store::replay_envelopes_onto_pair::<GisMapSnapshot, GisMapMutation>(&baseline.pack, &baseline.spr, &semio_os_kernel::os_spr::encode_envelopes(&events), owners)).expect("edited pair");
    assert_eq!(edited.pack, baseline.pack, "the pack half stays the genesis");

    let head_pack = GisMapInferenceBindingV1.current_parent(&edited.pack, &edited.spr, &|| false).expect("current parent");
    assert_ne!(head_pack, genesis.encode_pack(), "the edit is replayed");
    let head = <GisMapInferenceBindingV1 as ComposedMapCommitBindingV1>::decode_parent(&head_pack).expect("head parent");
    assert_eq!(head.regions.len(), genesis.regions.len() + 1);

    let members = <GisMapInferenceBindingV1 as ComposedMapCommitBindingV1>::member_stores("map", head, Some((&edited.pack, &edited.spr)), "user:approver#session:one", &|| false).expect("member Stores over the history");
    let published = ::semio_framework_async::poll::resolve_ready(members.parent.snapshot_pack()).expect("published pair");
    let parsed = ::semio_framework_async::poll::resolve_ready(parse_document_pack::<GisMapSnapshot, GisMapMutation>(&published.pack, &published.spr, &producer)).expect("published pair parses");
    assert!(parsed.into_envelope().vcs.edits.iter().any(|edit| edit.id == "edit-earlier"), "the earlier edit is still listed");
}

/// 🛑️ Reading a head parent asks its owner between stages and publishes nothing once that owner has cancelled.
#[test]
fn a_cancelled_current_parent_read_stops_at_the_next_stage() {
    use semio_os_kernel::os_store::text_format::print_document_pack;
    let control: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/💡️inference-control/🔣️.json")).expect("control fixture");
    let producer = semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer;
    let genesis = semio_s_artifact_gis_gismap::standards::v1::subsets::any::io::text::snapshot::default_document();
    let envelope = semio_os_kernel::os_store::document_materialize::create_document_envelope::<GisMapSnapshot, GisMapMutation>(semio_s_artifact_gis_gismap::GIS_MAP_SCHEMA, "map", genesis.clone(), None, &producer);
    let pair = ::semio_framework_async::poll::resolve_ready(print_document_pack(&envelope)).expect("genesis pair");
    drop(envelope.into_owners());
    let read = |cancel_at: u64| {
        let polls = std::cell::Cell::new(0_u64);
        let parent = GisMapInferenceBindingV1.current_parent(&pair.pack, &pair.spr, &|| {
            polls.set(polls.get() + 1);
            polls.get() >= cancel_at
        });
        (parent, polls.get())
    };
    assert_eq!(read(u64::MAX), (Ok(genesis.encode_pack()), control["currentParent"]["polls"].as_u64().expect("polls")));
    for row in control["currentParent"]["cancellations"].as_array().expect("cancellations") {
        let at = row["at"].as_u64().expect("poll");
        assert_eq!(read(at), (Err(MapBindingRefusalV1::Execution), at), "{}", row["name"]);
    }
}
