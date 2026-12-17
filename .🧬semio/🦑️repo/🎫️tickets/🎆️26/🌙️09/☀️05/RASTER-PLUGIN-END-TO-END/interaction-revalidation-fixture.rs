use std::{collections::{BTreeMap, HashSet}, future::Future, pin::pin, task::{Context, Poll, Waker}};

mod semio_os_kernel { pub mod os_vcs { pub mod io { pub mod binary { pub mod entity_identity { pub mod control {
    pub struct EntityIdentityAuthority<'a>(pub std::marker::PhantomData<&'a ()>);
} } } } } }
use semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority;

mod protocol {
    use super::BTreeMap;
    #[derive(Clone, Debug, Default, PartialEq)]
    pub struct Selection { pub ids: Vec<String> }
    #[derive(Clone, Debug, Default, PartialEq)]
    pub struct InteractionState {
        pub selection: BTreeMap<String, Selection>,
        pub hover: BTreeMap<String, Selection>,
        pub active_mode: BTreeMap<String, u8>,
        pub active_granularity: BTreeMap<String, String>,
    }

    pub async fn validate_state(_: &[Definition], present: &bool, input: &InteractionState) -> InteractionState {
        let mut state = input.clone();
        if !present { state.selection.clear(); }
        state
    }

    #[derive(Clone)]
    pub struct Definition { pub id: String }
    pub type InteractionOutline = Definition;
    impl Definition { pub async fn outline(&self) -> Self { self.clone() } }
}

use protocol::{Definition, InteractionState, Selection};

#[derive(Clone, Copy, PartialEq)]
enum InteractionRevalidateOrigin { DocumentChange, Pick }
#[derive(Debug)]
struct Fault;
impl Fault { fn into_fault(self) -> Self { self } }

struct Registry(Definition);
impl Registry { async fn interactions(&self) -> std::iter::Once<&Definition> { std::iter::once(&self.0) } }
struct Tools { registry: Registry }

enum HistoryLane { Interaction }
enum ArtifactCommand {
    ApplyInLane { mutations: Vec<InteractionState>, lane: HistoryLane, transaction: Option<()> },
}
struct InteractionConfigMutation;
impl InteractionConfigMutation { fn set_state(state: InteractionState) -> InteractionState { state } }

struct Store { current: InteractionState, refuse: bool }
impl Store {
    fn snapshot(&self) -> Option<InteractionState> { Some(self.current.clone()) }
    async fn dispatch(&mut self, command: ArtifactCommand, _: &mut EntityIdentityAuthority<'_>) -> Result<(), Fault> {
        if self.refuse { return Err(Fault); }
        let ArtifactCommand::ApplyInLane { mut mutations, .. } = command;
        self.current = mutations.pop().unwrap();
        Ok(())
    }
}
struct Stores { interaction_store: Store }

struct Interaction {
    interaction_pruned_selection: Option<BTreeMap<String, Selection>>,
    interaction_leftover_selection: Option<InteractionState>,
    interaction_leftover_ids: Vec<String>,
    interaction_hover_owners: BTreeMap<String, ()>,
    interaction_hover: BTreeMap<String, Selection>,
}
impl Interaction {
    fn interaction_selection_snapshot(&self, stores: &Stores) -> InteractionState { stores.interaction_store.current.clone() }
}
struct FixtureApp { tools: Tools, interaction: Interaction, stores: Box<Stores>, topology_failure: bool, present: bool }
impl FixtureApp {
    async fn build_full_interaction_topology(&mut self, _: &InteractionState, _: InteractionRevalidateOrigin) -> Result<bool, Fault> {
        if self.topology_failure { Err(Fault) } else { Ok(self.present) }
    }

    __EXACT_REVALIDATION__
}

fn interaction_without_undeclared_domains_v1(state: InteractionState, _: &[String]) -> InteractionState { state }
fn interaction_after_document_change_v1(state: &InteractionState, _: &[String], _: Option<&InteractionState>, _: &[String]) -> (InteractionState, Option<InteractionState>, Vec<String>) {
    (state.clone(), Some(state.clone()), vec!["updated".into()])
}
fn interaction_selection_witness(state: &InteractionState) -> String { first(&state.selection).to_owned() }
fn interaction_readback_of_dispatched_domains_v1(state: InteractionState, _: &InteractionState) -> InteractionState { state }
fn interaction_selection_loss_v1(_: &str, _: &str, _: &str, _: bool) -> Option<()> { None }
fn report_interaction_selection_loss(_: (), _: &str, _: &str, _: &str, _: &bool) {}

fn first(state: &BTreeMap<String, Selection>) -> &str {
    state.get("items").and_then(|row| row.ids.first()).map(String::as_str).unwrap_or("-")
}
fn records(id: &str) -> BTreeMap<String, Selection> {
    BTreeMap::from([("items".into(), Selection { ids: vec![id.into()] })])
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let origin = if args[0] == "document" { InteractionRevalidateOrigin::DocumentChange } else { InteractionRevalidateOrigin::Pick };
    let mut app = FixtureApp {
        tools: Tools { registry: Registry(Definition { id: "items".into() }) },
        interaction: Interaction {
            interaction_pruned_selection: Some(records("pruned")),
            interaction_leftover_selection: Some(InteractionState::default()),
            interaction_leftover_ids: vec!["old-overlay".into()],
            interaction_hover_owners: BTreeMap::from([("items".into(), ())]),
            interaction_hover: records("old-hover"),
        },
        stores: Box::new(Stores { interaction_store: Store { current: InteractionState::default(), refuse: args[1] == "store" } }),
        topology_failure: args[1] == "topology",
        present: args[2] == "true",
    };
    let mut proposed = InteractionState { hover: records("new-hover"), ..InteractionState::default() };
    if origin == InteractionRevalidateOrigin::Pick { proposed.selection = records("new-selection"); }
    let mut identity = EntityIdentityAuthority(std::marker::PhantomData);
    let status = {
        let mut future = pin!(app.revalidate_and_persist_interaction_state(proposed, origin, __OPTIONAL_OVERLAY__ &mut identity));
        match future.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(value) => if value.is_ok() { "ok" } else { "error" },
            Poll::Pending => panic!("Fixture hooks must complete synchronously"),
        }
    };
    let pruned = app.interaction.interaction_pruned_selection.as_ref().map(first).unwrap_or("-");
    let overlay = app.interaction.interaction_leftover_ids.first().map(String::as_str).unwrap_or("-");
    let hover = first(&app.interaction.interaction_hover);
    let persisted = first(&app.stores.interaction_store.current.selection);
    println!("{status},{pruned},{overlay},{hover},{persisted}");
}
