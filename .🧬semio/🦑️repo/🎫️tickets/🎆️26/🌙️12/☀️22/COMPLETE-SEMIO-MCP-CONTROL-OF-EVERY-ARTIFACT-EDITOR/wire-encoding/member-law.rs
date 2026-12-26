//! 🧪️ Laws of the typed graph member store, on the normal dependencies of the crate only. The original caller comes from the job
//! `testkit` feature: run it together with `-p semio-s-artifact-stdio-contract-testing`, which turns that feature on.

use super::SemioGraphMember;
use dsl::os_vcs::io::binary::entity_identity::control::{EntityIdentityAuthority, IdentityWorkLender, Observer};
use dsl::{ArtifactPack, FromValue, OpBinary, ReferenceSpaceMember, SpaceMember};
use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneStep};
use semio_s_artifact_stdio_semio_graph::schema::mutations::{change_node_label::ChangeNodeLabel, move_node::MoveNode, SemioGraphMutation};
use semio_s_artifact_stdio_semio_graph::schema::snapshot::{GraphNodeId, SemioGraphNode, SemioGraphSnapshot, STDIO_SEMIOGRAPH_DOCUMENT_SCHEMA};

fn block_on<F: std::future::Future>(future: F) -> F::Output {
    let mut future = std::pin::pin!(future);
    let mut context = std::task::Context::from_waker(std::task::Waker::noop());
    loop {
        if let std::task::Poll::Ready(value) = future.as_mut().poll(&mut context) {
            return value;
        }
    }
}

/// 🎟️ Lends one original caller's Work to every native hop of an authoring identity, as the production reserved-commit route does.
struct CallerIdentityWork<'w>(&'w mut semio_framework_job::NativeEncoderWork);

impl IdentityWorkLender for CallerIdentityWork<'_> {
    fn lend(&mut self, control: &mut semio_framework_value::NativeEncodeControl<'_>, operation: &mut dyn FnMut(&mut semio_framework_value::NativeEncodeControl<'_>) -> Result<(), semio_framework_value::ValueError>) -> Result<(), semio_framework_value::ValueError> {
        self.0.lend(control, |control| operation(control))
    }
}

/// 🧪️ Runs one operation inside a funded original turn of an original job fixture caller, lending its Work to the authoring identity,
/// as the store's own test support does.
fn with_original_identity<R>(operation: impl FnOnce(&mut EntityIdentityAuthority<'_>) -> R) -> R {
    const CEILING: usize = 1 << 26;
    const DEADLINE_US: u64 = 1 << 40;
    const FUEL: u64 = 1 << 40;
    let stock = RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 30, maximum_capacity_bytes: 1 << 31, maximum_release_bytes: 1 << 31, maximum_depth: 256 };
    let mut caller = semio_framework_job::OriginalJobFixtureCaller::admit(semio_framework_job::OperationId(1), semio_framework_job::Generation(1), stock, || Some(0), DEADLINE_US, FUEL);
    let mut operation = Some(operation);
    let mut output = None;
    let turn = caller.turn(stock, |cx| {
        let (fuel, deadline) = (cx.fuel_remaining().min(FUEL), cx.original_absolute_deadline_us());
        cx.with_original_work_loan(fuel, deadline, |loaned| {
            let mut work = loaned.native_encoder_work();
            let mut observer = |_: semio_framework_value::native_encoding::NativeEncodeProgress| true;
            let observer: &mut Observer<'_> = &mut observer;
            let mut identity: EntityIdentityAuthority<'_> = EntityIdentityAuthority::new(CEILING, observer).expect("declared test identity").with_work_lender(Box::new(CallerIdentityWork(&mut work)));
            output = Some(operation.take().expect("one operation per original turn")(&mut identity));
            drop(identity.pause().expect("original cumulative identity receipt"));
            loaned.consume_fuel(work.performed());
            Ok(())
        })
    });
    turn.expect("the operation runs inside its funded original turn");
    caller.retire(stock);
    output.expect("the operation ran inside its original caller loan")
}

fn quoted(demand: semio_framework_value::RetirementDemand) -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth.max(1) }
}

macro_rules! close {
    ($owner:expr) => {{
        let mut closed = false;
        for _ in 0..100_000 {
            let grant = quoted($owner.close_owned_demands(4096).expect("quoted close demand"));
            if matches!($owner.close_owned_step_cold(grant).expect("bounded close"), RetainedCloneStep::Complete(_)) {
                closed = true;
                break;
            }
        }
        assert!(closed, "close must converge");
    }};
}

/// 🔌️ A graph member born as a composed document bears one opens again; its installed wire, which a history preview re-encodes a
/// replacement with, writes the bytes its receiver decodes; a superseded edit is replayed, read before a later edit and opened again.
#[test]
fn a_graph_member_edit_is_superseded_replayed_and_opened_again() {
    let law = dsl::__pack_json::from_json_str::<dsl::DslValue>(include_str!("../🧫️fixtures/graph-member-supersede/🔣️.json"), dsl::__pack_json::JsonMemberPolicy::Reject).expect("graph member law");
    let field = |name: &str| match &law {
        dsl::DslValue::Object(members) => members.iter().find(|(key, _)| key.as_str() == name).expect("graph member law field").1.clone(),
        _ => panic!("the graph member law is an object"),
    };
    let text = |name: &str| String::from_value(field(name)).expect("text field");
    let point = |name: &str| {
        let pair = Vec::<f64>::from_value(field(name)).expect("point field");
        semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2 { x: pair[0], y: pair[1] }
    };
    let document = text("document");
    let dialect = semio_framework_artifact_reference::ArtifactDialect { artifact_kind: semio_s_artifact_stdio_semio_base::SEMIO_ARTIFACT_SCHEMA_ID.into(), standard: "v1".into(), subset: "graph".into() };
    let node = GraphNodeId::new(text("node"));
    let seed = SemioGraphSnapshot { schema: STDIO_SEMIOGRAPH_DOCUMENT_SCHEMA.into(), nodes: vec![SemioGraphNode { id: node.clone(), kind: String::new(), label: String::new(), position: point("replacement"), width: 0.0, height: 0.0, ports: Vec::new(), properties: Vec::new() }], edges: Vec::new() };
    let actor = || dsl::ActorId(dsl::LOCAL_ACTOR_ID.into());
    let expected = semio_framework_artifact_reference::ArtifactRef { artifact_id: document.clone(), dialect: dialect.clone() };
    let open = |pack: &[u8]| block_on(<SemioGraphMember as dsl::MemberFactory>::open(&expected, None, pack, actor()));
    let SemioGraphMember::Graph(mut store) = block_on(<SemioGraphMember as dsl::MemberFactory>::create(&document, &dialect, &seed.encode_pack(), actor())).expect("a composed graph member is born");
    let mutations = [SemioGraphMutation::MoveNode(MoveNode { id: node.clone(), new_position: point("moved") }), SemioGraphMutation::ChangeNodeLabel(ChangeNodeLabel { id: node.clone(), new_label: text("later") })];
    for mutation in mutations.clone() {
        let generation = store.generation();
        with_original_identity(|identity| block_on(store.apply_one(generation, mutation, dsl::os_store::store_schema::HistoryLane::Document, identity))).expect("registered graph operation");
    }
    let authored = with_original_identity(|identity| store.authored_operation_bytes(&mutations, identity)).expect("the installed wire encodes the authored operations");
    let received: Vec<Vec<u8>> = mutations.iter().map(|mutation| mutation.encode_op().expect("binary operation")).collect();
    assert_eq!(authored, received, "the installed wire encodes exactly what its receiver decodes");
    let written = block_on(store.document_pack_bytes()).expect("head pack");
    let mut plain = open(&block_on(store.envelope_pack_bytes()).expect("envelope pack")).unwrap_or_else(|error| panic!("the member opens again before any supersession: {error}"));
    assert_eq!(block_on(plain.document_pack_bytes()).expect("head pack"), written, "the reopened member holds the authored state");
    close!(plain);
    let ids: Vec<_> = store.mutation_ops().expect("authored operation identities").into_iter().map(|operation| operation.mutation_id).collect();
    let replacement = SemioGraphMutation::MoveNode(MoveNode { id: node.clone(), new_position: point("replacement") });
    let supersede = dsl::os_store::store_schema::ArtifactCommand::Supersede { scope: None, inputs: vec![dsl::os_store::store_schema::SupersedeInput { target: ids[0].clone(), replacement: Some(replacement) }] };
    with_original_identity(|identity| block_on(store.dispatch(supersede, identity))).expect("the move is superseded");
    assert_eq!(store.supersessions().len(), 1);
    let before = store.state_before(&ids[1], &dsl::HistoryInputDrafts::default()).expect("the state before the later edit");
    assert_eq!(before.nodes[0].position, point("replacement"), "the replay uses the replacement");
    drop(before);
    let saved = block_on(store.document_pack_bytes()).expect("head pack");
    let mut reopened = open(&block_on(store.envelope_pack_bytes()).expect("envelope pack")).unwrap_or_else(|error| panic!("the superseded member opens again: {error}"));
    assert_eq!(block_on(reopened.document_pack_bytes()).expect("head pack"), saved, "the reopened member holds the superseded state");
    close!(reopened);
    close!(store);
}
