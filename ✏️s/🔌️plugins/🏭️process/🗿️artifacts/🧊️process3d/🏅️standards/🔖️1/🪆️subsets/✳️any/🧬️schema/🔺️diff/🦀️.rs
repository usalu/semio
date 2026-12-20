//! 🧬️ Process3d diff schema — sparse field delta over the artifact. The machines and the step timeline are positional row
//! deltas (`removed`/`inserted`/`moved`/`modified`, see `protocol::list_delta`): a mutation names exactly the rows it creates, deletes, moves or patches. The `steps` flow
//! handle and the `tool_solids` handles are derived from the step rows by `apply`, never carried.

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;

//#region 🧩️Modules
#[path = "."]
pub mod standards {
    #[path = "."]
    pub mod v1 {
        #[path = "."]
        pub mod subsets {
            #[path = "."]
            pub mod any {
                #[path = "."]
                pub mod io {
                    #[path = "."]
                    pub mod component {
                        #[path = "."]
                        pub mod binary {
                            #[path = "../../🚪️io/💾️binary/🔺️diff/🦀️.rs"]
                            pub mod diff;
                        }
                        #[path = "."]
                        pub mod text {
                            #[path = "../../🚪️io/📝️text/🔺️diff/🦀️.rs"]
                            pub mod diff;
                        }
                    }
                    pub use component::*;
                }
            }
        }
    }
}
//#endregion 🧩️Modules

use semio_s_artifact_process_process3d_model::{snapshot::Capability, snapshot::CatalogText, snapshot::Pose, snapshot::ProcessMeasure, snapshot::ProcessStep, snapshot::Process3dSnapshot, snapshot::Stock, snapshot::StepOrigin, snapshot::Workshop, snapshot::WorkshopMachine};
use framework_schema::ArtifactSchema;
use protocol::MutationDiff;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot;

type BrepChild = store::os_store::artifact_child::ArtifactChild<SemioBrepSnapshot>;

//#region 🔖️Diff
/// 🔺️ Sparse field delta for the process3d artifact.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, ArtifactSchema, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default)]
#[artifact_schema(id = "s.process.process3d")]
pub struct Process3dDiff {
    #[state(artifact)]
    pub workshop: Option<Process3dMachinesDelta>,
    #[state(artifact)]
    pub stock_id: Option<String>,
    #[state(artifact)]
    pub stock_label: Option<String>,
    #[state(artifact)]
    pub stock_pose: Option<Pose>,
    #[state(artifact)]
    pub stock_payload: Option<Stock>,
    #[state(artifact)]
    #[child(kind = "s.stdio.semio")]
    pub stock_solid: Option<BrepChild>,
    #[state(artifact)]
    pub step_payloads: Option<Process3dStepsDelta>,
}
//#endregion 🔖️Diff

//#region 🔖️DeltaHelpers
protocol::list_delta! {
    pub Process3dMachinesDelta { removal: Process3dMachinesRemoval, insertion: Process3dMachinesInsertion, relocation: Process3dMachinesRelocation, modification: Process3dMachinesModification, row: WorkshopMachine, patch: Process3dMachinePatch, list: Vec<WorkshopMachine>, key: String = by Process3dMachineKeys, values_only }
}

/// 🔑️ Keys the foreign `WorkshopMachine` rows of their list delta by `id`.
pub(crate) struct Process3dMachineKeys;

impl protocol::list_delta::KeyOf<WorkshopMachine> for Process3dMachineKeys {
    type Key = String;
    fn key_of(row: &WorkshopMachine) -> String { row.id.clone() }
}

/// 🩹 Field patch of one machine; every present slot is the new value of exactly that field.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default)]
pub struct Process3dMachinePatch {
    pub label: Option<CatalogText>,
    pub icon_id: Option<String>,
    pub capabilities: Option<Vec<Capability>>,
}

protocol::list_delta! {
    pub Process3dStepsDelta { removal: Process3dStepsRemoval, insertion: Process3dStepsInsertion, relocation: Process3dStepsRelocation, modification: Process3dStepsModification, row: ProcessStep, patch: Process3dStepPatch, list: Vec<ProcessStep>, key: String = by Process3dStepKeys, values_only }
}

/// 🔑️ Keys the foreign `ProcessStep` rows of their list delta by `id`.
pub(crate) struct Process3dStepKeys;

impl protocol::list_delta::KeyOf<ProcessStep> for Process3dStepKeys {
    type Key = String;
    fn key_of(row: &ProcessStep) -> String { row.id.clone() }
}

/// 🧱️ Carries the optional step origin as a present slot, so clearing it stays distinct from leaving it untouched on every wire.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default)]
pub struct Process3dOptionalOrigin {
    pub value: Option<StepOrigin>,
}

/// 🩹 Field patch of one step; every present slot is the new value of exactly that field.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default)]
pub struct Process3dStepPatch {
    pub label: Option<String>,
    pub input: Option<String>,
    pub enabled: Option<bool>,
    pub measure: Option<ProcessMeasure>,
    pub origin: Option<Process3dOptionalOrigin>,
}

//#endregion 🔖️DeltaHelpers


impl protocol::list_delta::RowPatch<WorkshopMachine> for Process3dMachinePatch {
    fn commit_into(&self, row: &mut WorkshopMachine, _capability: protocol::ApplyCapability) -> Result<(), protocol::MutationApplyError> {
        let patch = self;
        if let Some(label) = &patch.label {
            row.label = label.clone();
        }
        if let Some(icon_id) = &patch.icon_id {
            row.icon_id = icon_id.clone();
        }
        if let Some(capabilities) = &patch.capabilities {
            row.capabilities = capabilities.clone();
        }
        Ok(())
    }
    fn absorb(&mut self, later: Self) {
        let earlier = self.clone();
        let first = &earlier;
        let later = &later;
        *self = {
        Process3dMachinePatch {
            label: later.label.clone().or_else(|| first.label.clone()),
            icon_id: later.icon_id.clone().or_else(|| first.icon_id.clone()),
            capabilities: later.capabilities.clone().or_else(|| first.capabilities.clone()),
        }
        };
    }
    fn inverse(&self, row: &WorkshopMachine) -> Self {
        let patch = self;
        let base = row;
        Process3dMachinePatch {
                        label: patch.label.as_ref().map(|_| base.label.clone()),
            icon_id: patch.icon_id.as_ref().map(|_| base.icon_id.clone()),
            capabilities: patch.capabilities.as_ref().map(|_| base.capabilities.clone()),
        }
    }
    fn is_empty(&self) -> bool {
        let patch = self;
        patch.label.is_none() && patch.icon_id.is_none() && patch.capabilities.is_none()
    }
}

impl protocol::list_delta::RowPatch<ProcessStep> for Process3dStepPatch {
    fn commit_into(&self, row: &mut ProcessStep, _capability: protocol::ApplyCapability) -> Result<(), protocol::MutationApplyError> {
        let patch = self;
        if let Some(label) = &patch.label {
            row.label = label.clone();
        }
        if let Some(input) = &patch.input {
            row.input = input.clone();
        }
        if let Some(enabled) = patch.enabled {
            row.enabled = enabled;
        }
        if let Some(measure) = &patch.measure {
            row.measure = measure.clone();
        }
        if let Some(origin) = &patch.origin {
            row.origin = origin.value.clone();
        }
        Ok(())
    }
    fn absorb(&mut self, later: Self) {
        let earlier = self.clone();
        let first = &earlier;
        let later = &later;
        *self = {
        Process3dStepPatch {
            label: later.label.clone().or_else(|| first.label.clone()),
            input: later.input.clone().or_else(|| first.input.clone()),
            enabled: later.enabled.or(first.enabled),
            measure: later.measure.clone().or_else(|| first.measure.clone()),
            origin: later.origin.clone().or_else(|| first.origin.clone()),
        }
        };
    }
    fn inverse(&self, row: &ProcessStep) -> Self {
        let patch = self;
        let base = row;
        Process3dStepPatch {
                        label: patch.label.as_ref().map(|_| base.label.clone()),
            input: patch.input.as_ref().map(|_| base.input.clone()),
            enabled: patch.enabled.map(|_| base.enabled),
            measure: patch.measure.as_ref().map(|_| base.measure.clone()),
            origin: patch.origin.as_ref().map(|_| Process3dOptionalOrigin { value: base.origin.clone() }),
        }
    }
    fn is_empty(&self) -> bool {
        let patch = self;
        patch.label.is_none() && patch.input.is_none() && patch.enabled.is_none() && patch.measure.is_none() && patch.origin.is_none()
    }
}

//#region 🔖️Apply
impl MutationDiff<Process3dSnapshot> for Process3dDiff {}

impl protocol::ColdMutationDiff<Process3dSnapshot> for Process3dDiff {
    fn absorb(&mut self, other: Self) {
        macro_rules! take {
            ($field:ident) => {
                if other.$field.is_some() {
                    self.$field = other.$field;
                }
            };
        }
        macro_rules! compose {
            ($field:ident) => {
                self.$field = match (self.$field.take(), other.$field) {
                    (Some(mut first), Some(later)) => {
                        first.absorb(later);
                        Some(first)
                    }
                    (first, later) => later.or(first),
                };
            };
        }
        compose!(workshop);
        take!(stock_id);
        take!(stock_label);
        take!(stock_pose);
        take!(stock_payload);
        take!(stock_solid);
        compose!(step_payloads);
    }

    fn apply(&self, unpublished: &mut Process3dSnapshot, capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        let snapshot = &*unpublished;
        let mut next = snapshot.clone();
        if let Some(delta) = &self.workshop {
            next.workshop = Workshop { machines: delta.commit_onto(&next.workshop.machines, capability).map_err(|error| error.under(["workshop"]))? };
        }
        if let Some(value) = &self.stock_id {
            next.stock_id = value.clone();
        }
        if let Some(value) = &self.stock_label {
            next.stock_label = value.clone();
        }
        if let Some(value) = &self.stock_pose {
            next.stock_pose = value.clone();
        }
        if let Some(value) = &self.stock_payload {
            next.stock_payload = value.clone();
        }
        if let Some(value) = &self.stock_solid {
            next.stock_solid = value.clone();
        }
        if let Some(delta) = &self.step_payloads {
            next.step_payloads = delta.commit_onto(&next.step_payloads, capability).map_err(|error| error.under(["stepPayloads"]))?;
            let derived = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_to_snapshot(&semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(&next), next.workshop.clone());
            next.steps = derived.steps;
            next.tool_solids = derived.tool_solids;
        }
        *unpublished = next;
        Ok(())
    }
}

impl protocol::DiffAlgebra<Process3dSnapshot> for Process3dDiff {
    fn is_empty(&self) -> bool {
        self.workshop.as_ref().is_none_or(Process3dMachinesDelta::is_empty)
            && self.stock_id.is_none()
            && self.stock_label.is_none()
            && self.stock_pose.is_none()
            && self.stock_payload.is_none()
            && self.stock_solid.is_none()
            && self.step_payloads.as_ref().is_none_or(Process3dStepsDelta::is_empty)
    }
}

impl protocol::ColdDiffAlgebra<Process3dSnapshot> for Process3dDiff {
    fn inverse(&self, base: &Process3dSnapshot) -> Self {
        Self {
            workshop: self.workshop.as_ref().map(|delta| delta.inverse(&base.workshop.machines)),
            stock_id: self.stock_id.as_ref().map(|_| base.stock_id.clone()),
            stock_label: self.stock_label.as_ref().map(|_| base.stock_label.clone()),
            stock_pose: self.stock_pose.as_ref().map(|_| base.stock_pose.clone()),
            stock_payload: self.stock_payload.as_ref().map(|_| base.stock_payload.clone()),
            stock_solid: self.stock_solid.as_ref().map(|_| base.stock_solid.clone()),
            step_payloads: self.step_payloads.as_ref().map(|delta| delta.inverse(&base.step_payloads)),
        }
    }
}
//#endregion 🔖️Apply

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

/// 🔺️ The diff facet's schema leaves (rust, typescript, graphql, json schema, proto).
pub const DIFF_LEAVES: semio_framework_schema_registry::FacetLeaves = semio_framework_schema_registry::FacetLeaves { rust: include_str!("🦀️.rs"), typescript: include_str!("🟦️.ts"), graphql: include_str!("🔗️.graphql"), json_schema: include_str!("🔣️.json"), proto: include_str!("🛰️.proto"), };
