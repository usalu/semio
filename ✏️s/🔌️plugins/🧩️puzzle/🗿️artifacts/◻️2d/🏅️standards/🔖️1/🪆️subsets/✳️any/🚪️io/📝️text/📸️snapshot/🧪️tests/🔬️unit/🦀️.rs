use crate::standards::v1::subsets::any::schema::snapshot::Puzzle2dSnapshot;
use crate::standards::v1::subsets::any::io::text::snapshot::*;
use {crate::standards::v1::subsets::any::schema::records::Puzzle2dCamera, crate::standards::v1::subsets::any::schema::records::Puzzle2dCompatSpecificity, crate::standards::v1::subsets::any::schema::records::Puzzle2dEdge, crate::standards::v1::subsets::any::schema::records::Puzzle2dHandle, crate::standards::v1::subsets::any::schema::records::Puzzle2dKindCompatibility, crate::standards::v1::subsets::any::schema::records::Puzzle2dMeta, crate::standards::v1::subsets::any::schema::records::Puzzle2dNode};

/// 📜️ Both real example fixtures (migrated from the legacy `.2d.json` shape — see ticket
/// 🎫️convertpuzzle2d3d5dtotypeddslderiveengine) parse as `.puzzle2d` DSL text and round-trip
/// through `print_dsl`/`parse_dsl` exactly.
#[test]
fn puzzle2d_example_fixtures_parse_and_round_trip_as_dsl() {
    for dsl_text in [PUZZLE2D_CONCRETE_FOREST_EXAMPLE_TEXT, PUZZLE2D_NAKAGIN_EXAMPLE_TEXT] {
        let projection = parse_dsl(dsl_text).expect("example snapshot parses as dsl");
        semio_os_store_test_support::assert_dsl_round_trip(&projection);
        semio_os_store_test_support::assert_dsl_pack_equivalence(&projection);
    }
}

#[test]
fn puzzle2d_projection_dsl_round_trips() {
    let empty = Puzzle2dSnapshot::default();
    semio_os_store_test_support::assert_dsl_round_trip(&empty);
    semio_os_store_test_support::assert_dsl_pack_equivalence(&empty);
    let mut with_content = Puzzle2dSnapshot { camera: Puzzle2dCamera { x: 12.0, y: -4.0, zoom: 2.5 }, ..Puzzle2dSnapshot::default() };
    with_content.nodes.push(Puzzle2dNode {
        id: "n1".into(),
        node_kind: Some("seed".into()),
        shape: Some("circle".into()),
        x: 1.0,
        y: 2.0,
        radius: Some(24.0),
        width: None,
        height: None,
        text: Some("Seed".into()),
        icon_kind: None,
        root: None,
        scale: None,
        visible: None,
        locked: None,
        anchor: Default::default(),
        handles: vec![Puzzle2dHandle { id: "n1:v0".into(), handle_kind: Some("b-l".into()), angle: 0.0, radius: Some(3.0), color: None, icon_kind: None, scale: None, visible: None, locked: None }].into(),
    });
    with_content.nodes.push(Puzzle2dNode {
        id: "n2".into(),
        node_kind: Some("seed".into()),
        shape: Some("rectangle".into()),
        x: 30.0,
        y: 40.0,
        radius: None,
        width: Some(48.0),
        height: Some(24.0),
        text: None,
        icon_kind: Some("door".into()),
        root: Some(true),
        scale: Some(1.5),
        visible: Some(false),
        locked: Some(true),
        anchor: Default::default(),
        handles: Default::default(),
    });
    with_content.edges.push(Puzzle2dEdge { id: "e1".into(), source: "n1:v0".into(), target: "n2".into(), edge_kind: Some("edge.link".into()), source_tip: None, target_tip: Some("arrow".into()), visible: None, locked: None, ..Default::default() });
    with_content.meta = Puzzle2dMeta {
        manifest_id: Some("concrete-forest".into()),
        kind_compatibility: vec![Puzzle2dKindCompatibility { source: "b-l".into(), target: "b-l".into(), bidirectional: true, important: false, specificity: Puzzle2dCompatSpecificity::Vortex, id: None, catalog_id: None }].into(),
        kind_catalogs: None,
    };
    semio_os_store_test_support::assert_dsl_round_trip(&with_content);
    semio_os_store_test_support::assert_dsl_pack_equivalence(&with_content);
}

//#region 🔖️CommandEnvelopeTests
/// 🎫️ CW7 command-envelope law (`POLICY_COMMAND_ENVELOPE_COMPLETENESS_ALLOWLIST`): proves
/// `Puzzle2dMutation`'s `Edit` round-trips through `protocol::MutationEnvelope`s beside this
/// file's existing dsl/pack round-trip laws (same pattern as `dag`'s own
/// `command_envelope_round_trip_holds_for_an_applied_operation`).
#[test]
fn command_envelope_round_trip_holds_for_an_applied_operation() {
    use crate::host::owned::close_puzzle2d_store;
    use crate::host::owned::puzzle2d_store;

    use crate::standards::v1::subsets::any::schema::mutations::Puzzle2dMutation;
    use crate::standards::v1::subsets::any::schema::records::PUZZLE_2D_SCHEMA;
    use protocol::ArtifactId;
    use protocol::Edit;
    use protocol::SchemaId;
    use store::os_store::document_materialize::create_document_envelope;
    use store::os_store::store_schema::ArtifactCommand;

    let mut store = ::semio_framework_async::poll::resolve_ready(puzzle2d_store(create_document_envelope(PUZZLE_2D_SCHEMA, "puzzle2d", Puzzle2dSnapshot::default(), None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer), protocol::ActorId(protocol::LOCAL_ACTOR_ID.into()))).expect("store");
    let node = Puzzle2dNode { id: "n1".into(), ..Default::default() };
    ::semio_framework_async::poll::resolve_ready(store.dispatch(ArtifactCommand::Apply { mutations: vec![crate::standards::v1::subsets::any::schema::mutations::create_node(node, None)], transaction: None }, &mut semio_plugin::artifact_app_laws::fixture_identity())).expect("apply");
    let envelope = store.envelope();
    let edit: &Edit<Puzzle2dMutation> = envelope.vcs.edits.last().expect("dispatch must have recorded an edit");
    ::semio_framework_async::poll::resolve_ready(semio_os_store_test_support::assert_command_envelope_round_trip::<Puzzle2dSnapshot, Puzzle2dMutation>(edit, &ArtifactId(envelope.id.clone()), &SchemaId(envelope.schema.clone())));
    close_puzzle2d_store(&mut store).expect("the standalone store retires to its terminal-empty shell");
}
//#endregion 🔖️CommandEnvelopeTests

#[test]
fn puzzle2d_dsl_parses_edge_with_all_connection_params() {
    use {crate::standards::v1::subsets::any::schema::records::Puzzle2dEdge, crate::standards::v1::subsets::any::schema::records::Puzzle2dNode, crate::Puzzle2dSnapshot};
    let snapshot = Puzzle2dSnapshot {
        nodes: vec![Puzzle2dNode { id: "n1".into(), x: 0.0, y: 0.0, ..Puzzle2dNode::default() }, Puzzle2dNode { id: "n2".into(), x: 10.0, y: 0.0, ..Puzzle2dNode::default() }].into(),
        edges: vec![Puzzle2dEdge { id: "e1".into(), source: "n1".into(), target: "n2".into(), gap: 1.0, shift: 2.0, rise: 3.0, rotation: 10.0, turn: 20.0, tilt: 30.0, x: 4.0, y: 5.0, ..Puzzle2dEdge::default() }].into(),
        ..Puzzle2dSnapshot::default()
    };
    let text = print_dsl(&snapshot);
    let parsed = parse_dsl(&text).expect("edge with 8 params round-trips");
    assert_eq!(parsed.edges.len(), 1);
    let edge = &parsed.edges[0];
    assert_eq!(edge.gap, 1.0);
    assert_eq!(edge.shift, 2.0);
    assert_eq!(edge.rise, 3.0);
    assert_eq!(edge.rotation, 10.0);
    assert_eq!(edge.turn, 20.0);
    assert_eq!(edge.tilt, 30.0);
    assert_eq!(edge.x, 4.0);
    assert_eq!(edge.y, 5.0);
}

/// 🗂️ The text snapshot retains independently owned definitions of the same handle kind.
#[test]
fn puzzle2d_owned_handle_kind_catalogs_round_trip_as_dsl() {
    use crate::standards::v1::subsets::any::schema::records::{Puzzle2dCatalogHandleKind, Puzzle2dKindCatalogs};
    let mut snapshot = Puzzle2dSnapshot::default();
    let handles = [
        Puzzle2dCatalogHandleKind { id: "shared.port".into(), catalog_id: Some("Catalog.α".into()), label: Some("Blue socket".into()), color: "#328aff".into(), ..Default::default() },
        Puzzle2dCatalogHandleKind { id: "shared.port".into(), catalog_id: Some("Catalog.β".into()), label: Some("Gold socket".into()), color: "#dd9944".into(), ..Default::default() },
    ].into_iter().collect();
    snapshot.meta.kind_catalogs = Some(Puzzle2dKindCatalogs { handles, ..Default::default() });
    assert_eq!(parse_dsl(&print_dsl(&snapshot)).expect("owned handle kinds parse"), snapshot);
}
