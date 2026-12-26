//! 🧲️ Vertex snapping payload and sparse configuration change.

use crate::editor::gis2d::modes::edit::windows::map::config::component::{MapWindowConfig, MapWindowConfigDelta, MapWindowConfigDiff};
use protocol::{MutationKind, MutationOutcome, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🧬️Payload
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, dsl::MutationLeaf, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
#[dsl(keyword = "set-free-placement")]
pub struct SetFreePlacement {
    pub value: bool,
}
//#endregion 🧬️Payload

//#region ⚙️Behavior
impl<Op> MutationKind<MapWindowConfig, Op> for SetFreePlacement
where
    Op: protocol::Mutation<MapWindowConfig, Diff = MapWindowConfigDiff> + From<SetFreePlacement>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "set", entity: "free-placement", kind: "set-free-placement", record: "SetFreePlacement" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Set vertex snapping", "Einrasten festlegen")
    }
    fn target(&self) -> Vec<String> {
        vec!["freePlacement".into()]
    }
}

impl<Op> protocol::ColdMutationKind<MapWindowConfig, Op> for SetFreePlacement
where
    Op: protocol::ColdMutation<MapWindowConfig, ReferenceDiff = MapWindowConfigDiff> + From<SetFreePlacement>,
{
    fn diff(&self, base: &MapWindowConfig) -> MutationOutcome<MapWindowConfigDiff> {
        if base.free_placement == self.value {
            return MutationOutcome::empty().warning("mutation.no-op", "Vertex snapping is already set.");
        }
        MutationOutcome::new(MapWindowConfigDelta { free_placement: Some(self.value), ..Default::default() }.into())
    }
    fn inverse(&self, base: &MapWindowConfig) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok((|| {
        vec![Self { value: base.free_placement }.into()]
    
    })())
}
}
//#endregion ⚙️Behavior

//#region 🧪️Contracts
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Contracts
