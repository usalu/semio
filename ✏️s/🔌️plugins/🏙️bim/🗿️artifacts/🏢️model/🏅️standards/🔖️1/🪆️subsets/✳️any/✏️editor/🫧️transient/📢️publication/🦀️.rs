//! 📢️ The window-transient owners of the BIM windows: a publication lands on whatever root the window holds by then and merges with it ([`BimWindowTransient::over`]).

use super::{BimWindowTransient, BimWindowTransientMutation};
use semio_framework_value::{retained_clone::{RetainedCloneProgress, RetainedCloneStep}, ValueError};
use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::{plan, section, sheet, world};
use std::sync::Arc;
use store::{os_store::one_item::ArtifactStoreOneItemCheckpoint, os_store::one_item::ArtifactStoreOneItemFootprint, os_store::one_item::ArtifactStoreOneItemGrant, ArtifactEphemeralPreparationTask, ArtifactEphemeralPreparationTaskStep, ErasedSnapshotRetirement};

fn footprint(mutation: &BimWindowTransientMutation) -> Result<ArtifactStoreOneItemFootprint, String> {
    let BimWindowTransientMutation::Snapshot { transient } = mutation;
    let footprint = ArtifactStoreOneItemFootprint::for_ephemeral_item(semio_framework_pack_json::to_json_string(transient).len());
    footprint.is_admissible().then_some(footprint).ok_or_else(|| "BimWindowTransient exceeds its retained publication envelope".to_string())
}

fn create_task(_: &BimWindowTransient, _: &BimWindowTransientMutation) -> Result<Box<dyn ArtifactEphemeralPreparationTask<BimWindowTransient, BimWindowTransientMutation>>, String> {
    Ok(Box::new(Merge))
}

struct Merge;

impl ArtifactEphemeralPreparationTask<BimWindowTransient, BimWindowTransientMutation> for Merge {
    fn advance(&mut self, base: &BimWindowTransient, mutation: &mut Option<BimWindowTransientMutation>, grant: ArtifactStoreOneItemGrant, _receiving: &mut store::MemberNativeDecodeControl<'_>) -> Result<ArtifactEphemeralPreparationTaskStep<BimWindowTransient>, ValueError> {
        let capacity = semio_framework_value::shared_retirement_allocation_bytes::<BimWindowTransient>();
        let copy = size_of::<BimWindowTransient>() + size_of::<BimWindowTransientMutation>();
        if !grant.permits_one() || grant.maximum_capacity_bytes < capacity || grant.maximum_copy_bytes < copy {
            return Ok(ArtifactEphemeralPreparationTaskStep::Blocked);
        }
        let Some(BimWindowTransientMutation::Snapshot { transient }) = mutation.take() else { return Ok(ArtifactEphemeralPreparationTaskStep::Blocked) };
        Ok(ArtifactEphemeralPreparationTaskStep::Prepared {
            root: Arc::new(transient.over(base)),
            checkpoint: ArtifactStoreOneItemCheckpoint { cursor: 1, completed_items: 1, completed_bytes: copy as u64, ..Default::default() },
            ownership: RetainedCloneProgress { copied_items: 1, copied_bytes: copy, retained_capacity_bytes: capacity, released_bytes: 0 },
        })
    }

    fn begin_close(&mut self) {}
}

impl ErasedSnapshotRetirement for Merge {
    fn close_step(&mut self, _body: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll {
        semio_framework_value::RetirementPollExit::settle(effect, Ok(RetainedCloneStep::Complete(Default::default())))
    }
    fn terminal_is_empty(&self) -> bool { true }
    fn next_copy_byte_demand(&self) -> Result<usize, ValueError> { Ok(0) }
    fn next_capacity_byte_demand(&self, _maximum_body_bytes: usize) -> Result<usize, ValueError> { Ok(0) }
    fn next_release_byte_demand(&self) -> Result<usize, ValueError> { Ok(0) }
    fn next_depth_demand(&self) -> Result<usize, ValueError> { Ok(0) }
}

fn owners() -> semio_plugin::WindowTransientOwnerBundle<BimWindowTransient, BimWindowTransientMutation> {
    let state: Arc<dyn store::ArtifactOwnedValueRetirementFactory<BimWindowTransient>> = Arc::new(semio_framework_value::OwnedValueRetirementFactory::default());
    let mutation: Arc<dyn store::ArtifactOwnedValueRetirementFactory<BimWindowTransientMutation>> = Arc::new(semio_framework_value::OwnedValueRetirementFactory::default());
    let preparation = Arc::new(store::ArtifactEphemeralTaskPreparationFactory::new(footprint, create_task, state.clone(), mutation.clone()));
    semio_plugin::WindowTransientOwnerBundle::new(preparation, state, mutation)
}

macro_rules! window_owners {
    ($($owner:ident => $window:expr),+ $(,)?) => {
        $(
            #[doc = concat!("🪟️ The BIM window-transient owner of window kind `", stringify!($window), "`.")]
            pub struct $owner;

            impl semio_plugin::WindowTransientOwner for $owner {
                const WINDOW_KIND_ID: &'static str = $window;
                type State = BimWindowTransient;
                type Mutation = BimWindowTransientMutation;
                fn owners_birth_demands() -> semio_framework_value::RetirementDemand {
                    semio_plugin::owners_factory_birth_demands::<Self::State, Self::Mutation, store::ArtifactEphemeralTaskPreparationFactory<Self::State, Self::Mutation>>()
                }
                fn build_owners() -> semio_plugin::WindowTransientOwnerBundle<Self::State, Self::Mutation> {
                    owners()
                }
            }
        )+

        #[doc = "🪟️ Whether windows of `kind` hold a transient; schedule and family windows hold none, so what a command writes there is dropped."]
        pub fn holds(kind: &str) -> bool {
            [$($window),+].contains(&kind)
        }

        #[doc = "🗂️ Registers every BIM window-transient owner."]
        pub fn register(registry: &mut semio_plugin::WindowTransientOwnerRegistry) -> Result<(), semio_plugin::Fault> {
            $(registry.register::<$owner>()?;)+
            Ok(())
        }

        #[doc = "📖️ The root a window-transient snapshot holds, else the default root."]
        pub fn from_snapshot(snapshot: Option<&semio_plugin::WindowTransientSnapshot>) -> BimWindowTransient {
            snapshot.and_then(|snapshot| None $(.or_else(|| snapshot.get::<$owner>()))+).cloned().unwrap_or_default()
        }

        #[doc = "📖️ The root of the window a transient view reads, else the default root."]
        pub fn current<T>(view: &semio_plugin::TransientView<'_, T>) -> BimWindowTransient {
            from_snapshot(view.window)
        }

        #[doc = "📬️ The mutation publishing `transient` into the view's own window."]
        pub fn addressed(view: &semio_plugin::ViewModel, transient: BimWindowTransient) -> Result<semio_plugin::WindowTransientMutation, semio_plugin::Fault> {
            let refuse = |code: &str, message: &str| semio_plugin::Fault::new(semio_plugin::FaultOrigin::Framework, semio_plugin::FaultCode::new(code), message);
            let id = view.window_id.as_deref().ok_or_else(|| refuse("window-transient.window-required", "a window transient needs the view's own window"))?;
            let kind = view.window_instances.iter().find(|window| window.id == id).map(|window| window.window_kind_id.as_str()).ok_or_else(|| refuse("window-transient.window-stale", "the view's window is absent from its window roster"))?;
            let mutation = BimWindowTransientMutation::Snapshot { transient };
            $(
                if kind == <$owner as semio_plugin::WindowTransientOwner>::WINDOW_KIND_ID {
                    return Ok(semio_plugin::WindowTransientMutation::of::<$owner>(id, mutation));
                }
            )+
            Err(refuse("window-transient.kind-unknown", "the view's window kind holds no BIM transient"))
        }
    };
}

window_owners! {
    BimPlanTransientOwner => plan::WINDOW_KIND_ID,
    BimWorldTransientOwner => world::WINDOW_KIND_ID,
    BimSectionTransientOwner => section::WINDOW_KIND_ID,
    BimSheetTransientOwner => sheet::WINDOW_KIND_ID,
}
