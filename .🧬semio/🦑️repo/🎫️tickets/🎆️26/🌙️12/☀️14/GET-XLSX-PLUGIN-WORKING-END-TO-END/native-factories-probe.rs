mod semio_plugin {
    use std::marker::PhantomData;
    pub struct ArtifactBoundedFirstStepProof(pub &'static str);
    impl ArtifactBoundedFirstStepProof {
        pub fn new<A>(_: &str, _: &str, _: &str, action: &'static str, _: &str, _: ()) -> Self { Self(action) }
        pub fn with_factory_type<A, F>(self) -> Self { self }
    }
    pub struct EditorApp<A>(PhantomData<A>);
    pub struct ArtifactToolFactoryRegistry<'a, A>(pub Vec<&'static str>, pub PhantomData<&'a A>);
    impl<A> ArtifactToolFactoryRegistry<'_, A> {
        pub fn controller_id(&self) -> &str { "fixture" }
        pub fn register<F: ArtifactOwnedToolJobFactory>(&mut self, _: F) -> Result<(), Fault> {
            for id in F::TOOL_IDS {
                if self.0.contains(id) { return Err(Fault); }
                self.0.push(id);
            }
            Ok(())
        }
    }
    #[derive(Debug)]
    pub struct Fault;
    pub trait ArtifactOwnedToolJobFactory { const TOOL_IDS: &'static [&'static str]; }
    pub struct ArtifactOwnedToolJobRequest<A> { pub tool_id: String, pub marker: PhantomData<A> }
    pub type ErasedToolJob = &'static str;
    pub mod __job {
        pub type OriginalConstructionAdmission = ();
        pub type OriginalTurnFailure = &'static str;
        pub type StepContext<'a> = &'a ();
    }
    pub mod __value {
        pub struct ValueError;
        pub enum ValueRefusalKind { InvariantViolated }
        impl ValueError { pub fn literal(_: ValueRefusalKind, reason: &'static str) -> &'static str { reason } }
    }
    pub mod plugin_app_close_prelude {
        pub mod protocol {
            pub struct Description { pub entity: (), pub kind: () }
            pub trait SemanticMutation { fn semantics(&self) -> Description; }
        }
        pub mod store {
            use super::protocol::SemanticMutation;
            use std::sync::Arc;
            use os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory as Factory;
            pub mod os_store {
                pub mod one_item_publication {
                    pub trait ArtifactStoreOneItemPreparationFactory<S, M> {}
                    impl<S, M> ArtifactStoreOneItemPreparationFactory<S, M> for () {}
                }
            }
            pub fn cold_mutation_apply_preparation_factory<S, M>() -> Arc<dyn Factory<S, M>> { Arc::new(()) }
            pub fn operation_wire_preparation_factory<S, M: SemanticMutation>(factory: Arc<dyn Factory<S, M>>, _: fn(), _: impl Fn(&M) -> Option<((), ())>) -> Arc<dyn Factory<S, M>> { factory }
        }
    }
}

use semio_plugin::*;
use semio_plugin::__job::StepContext;
use semio_plugin::plugin_app_close_prelude::{protocol::{Description, SemanticMutation}, store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory};
use std::{marker::PhantomData, sync::Arc};
type AppRequest<A> = Option<ArtifactOwnedToolJobRequest<EditorApp<A>>>;
type FactoryResult = Result<bool, &'static str>;

struct Mutation;
impl SemanticMutation for Mutation { fn semantics(&self) -> Description { Description { entity: (), kind: () } } }
trait SnapshotEditingEditor { fn snapshot_operation_wire_source() {} }
trait BoundedNativeEditingEditor { fn native_edit_preparation_route(_: &str) {} }
impl<T: SnapshotEditingEditor> BoundedNativeEditingEditor for T {}
fn routed_native_edit_preparation_factory<S, M>(_: (), factory: Arc<dyn ArtifactStoreOneItemPreparationFactory<S,M>>) -> Arc<dyn ArtifactStoreOneItemPreparationFactory<S,M>> { factory }

trait Editor: SnapshotEditingEditor + Sized {
    type Snapshot;
    type Mutation: SemanticMutation;
    fn bounded_first_step_tool_proofs() -> Vec<ArtifactBoundedFirstStepProof>;
    fn register_tool_job_factories(registry: &mut ArtifactToolFactoryRegistry<'_, EditorApp<Self>>) -> Result<(), Fault>;
    fn build_tool_job(request: &mut AppRequest<Self>, output: &mut Option<ErasedToolJob>, construction: &mut (), cx: &mut StepContext<'_>) -> FactoryResult;
    fn build_artifact_store_one_item_preparation_factory() -> Option<Arc<dyn ArtifactStoreOneItemPreparationFactory<Self::Snapshot, Self::Mutation>>>;
}

fn is_snapshot_edit_action(action: &str) -> bool { action == "snapshot" }
fn snapshot_edit_bounded_first_step_proofs<A>(_: &str, _: &str, _: &str) -> Vec<ArtifactBoundedFirstStepProof> { vec![ArtifactBoundedFirstStepProof("snapshot")] }
fn bounded_native_edit_bounded_first_step_proofs<A>(_: &str, _: &str, _: &str) -> Vec<ArtifactBoundedFirstStepProof> { vec![ArtifactBoundedFirstStepProof("bounded")] }
fn build_snapshot_edit_tool_job<A>(_: &mut AppRequest<A>, output: &mut Option<ErasedToolJob>, _: &mut StepContext<'_>) -> FactoryResult { *output = Some("snapshot"); Ok(true) }
fn build_bounded_native_edit_tool_job<A>(_: &mut AppRequest<A>, output: &mut Option<ErasedToolJob>, _: &mut StepContext<'_>) -> FactoryResult { *output = Some("bounded"); Ok(true) }
fn register_bounded_native_edit_tool_factory<A>(registry: &mut ArtifactToolFactoryRegistry<'_, EditorApp<A>>) -> Result<(), Fault> { registry.register(BoundedNativeEditToolJobFactory::<A>(PhantomData)) }
fn register_snapshot_edit_tool_factory<A>(registry: &mut ArtifactToolFactoryRegistry<'_, EditorApp<A>>) -> Result<(), Fault> { registry.register(SnapshotFactory) }

struct SnapshotFactory;
impl ArtifactOwnedToolJobFactory for SnapshotFactory { const TOOL_IDS: &'static [&'static str] = &["snapshot"]; }
struct BoundedNativeEditToolJobFactory<A>(PhantomData<A>);
impl<A> ArtifactOwnedToolJobFactory for BoundedNativeEditToolJobFactory<A> { const TOOL_IDS: &'static [&'static str] = &["bounded"]; }

struct Pin;
impl Pin { fn new(_: &str) -> Self { Self } }
impl ArtifactOwnedToolJobFactory for Pin { const TOOL_IDS: &'static [&'static str] = &["pin", "unpin"]; }
fn pin<A>(_: &mut AppRequest<A>, output: &mut Option<ErasedToolJob>, _: &mut StepContext<'_>) -> FactoryResult { *output = Some("pin"); Ok(true) }
struct Find;
impl Find { fn new(_: &str) -> Self { Self } }
impl ArtifactOwnedToolJobFactory for Find { const TOOL_IDS: &'static [&'static str] = &["find"]; }
fn find<A>(_: &mut AppRequest<A>, output: &mut Option<ErasedToolJob>, _: &mut StepContext<'_>) -> FactoryResult { *output = Some("find"); Ok(true) }

struct Zero;
impl SnapshotEditingEditor for Zero {}
impl Editor for Zero {
    type Snapshot = ();
    type Mutation = Mutation;
    snapshot_details_editor_support!(owner_file: "fixture", controller: "fixture", artifact_schema: "fixture", preparation: "fixture");
}
struct One;
impl SnapshotEditingEditor for One {}
impl Editor for One {
    type Snapshot = ();
    type Mutation = Mutation;
    snapshot_details_editor_support!(
        owner_file: "fixture", controller: "fixture", artifact_schema: "fixture", preparation: "fixture",
        native: { factory_name: "pin", factory_type: Pin, contract: (), build: pin, tools: ["pin", "unpin"] },
    );
}
struct Two;
impl SnapshotEditingEditor for Two {}
impl Editor for Two {
    type Snapshot = ();
    type Mutation = Mutation;
    snapshot_details_editor_support!(
        owner_file: "fixture", controller: "fixture", artifact_schema: "fixture", preparation: "fixture", bounded_native: true,
        native: { factory_name: "pin", factory_type: Pin, contract: (), build: pin, tools: ["pin", "unpin"] },
        native: { factory_name: "find", factory_type: Find, contract: (), build: find, tools: ["find"] },
    );
}

fn route<A: Editor>(tool: &str) -> Option<&'static str> {
    let mut request = Some(ArtifactOwnedToolJobRequest { tool_id: tool.to_owned(), marker: PhantomData });
    let mut output = None;
    let handled = A::build_tool_job(&mut request, &mut output, &mut (), &mut &()).unwrap();
    assert_eq!(handled, output.is_some());
    output
}

#[test]
fn routes_only_declared_tool_ids() {
    assert_eq!(route::<Zero>("snapshot"), Some("snapshot"));
    assert_eq!(route::<Zero>("find"), None);
    assert_eq!(route::<One>("pin"), Some("pin"));
    assert_eq!(route::<One>("unpin"), Some("pin"));
    assert_eq!(route::<One>("find"), None);
    assert_eq!(route::<Two>("bounded"), Some("bounded"));
    assert_eq!(route::<Two>("pin"), Some("pin"));
    assert_eq!(route::<Two>("find"), Some("find"));
    assert_eq!(route::<Two>("unknown"), None);
}
#[test]
fn registers_and_proves_all_native_actions() {
    let mut registry = ArtifactToolFactoryRegistry::<EditorApp<Two>>(Vec::new(), PhantomData);
    Two::register_tool_job_factories(&mut registry).unwrap();
    assert_eq!(registry.0, ["bounded", "pin", "unpin", "find", "snapshot"]);
    assert_eq!(Two::bounded_first_step_tool_proofs().iter().map(|proof| proof.0).collect::<Vec<_>>(), ["snapshot", "bounded", "pin", "unpin", "find"]);
}
