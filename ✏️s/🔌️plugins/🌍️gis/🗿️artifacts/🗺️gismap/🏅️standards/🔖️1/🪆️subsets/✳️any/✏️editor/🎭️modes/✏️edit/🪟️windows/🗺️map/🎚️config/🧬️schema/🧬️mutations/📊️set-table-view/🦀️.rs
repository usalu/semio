//! 📊️ Feature table view payload and sparse configuration change.

use crate::editor::gis2d::modes::edit::windows::map::config::component::{MapWindowConfig, MapWindowConfigDelta, MapWindowConfigDiff};
use protocol::{MutationKind, MutationOutcome, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🧬️Payload
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, dsl::MutationLeaf, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
#[dsl(keyword = "set-table-view")]
pub struct SetTableView {
    pub value: String,
}
//#endregion 🧬️Payload

//#region ⚙️Behavior
impl<Op> MutationKind<MapWindowConfig, Op> for SetTableView
where
    Op: protocol::Mutation<MapWindowConfig, Diff = MapWindowConfigDiff> + From<SetTableView>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "set", entity: "table-view", kind: "set-table-view", record: "SetTableView" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Set table view", "Tabellenansicht setzen")
    }
    fn target(&self) -> Vec<String> {
        vec!["tableView".into()]
    }
}

impl<Op> protocol::ColdMutationKind<MapWindowConfig, Op> for SetTableView
where
    Op: protocol::ColdMutation<MapWindowConfig, ReferenceDiff = MapWindowConfigDiff> + From<SetTableView>,
{
    fn diff(&self, base: &MapWindowConfig) -> MutationOutcome<MapWindowConfigDiff> {
        if base.table_view == self.value {
            return MutationOutcome::empty().warning("mutation.no-op", "The table already shows this view.");
        }
        MutationOutcome::new(MapWindowConfigDelta { table_view: Some(self.value.clone()), ..Default::default() }.into())
    }
    fn inverse(&self, base: &MapWindowConfig) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok((|| {
        vec![Self { value: base.table_view.clone() }.into()]
    
    })())
}
}
//#endregion ⚙️Behavior

//#region 🧪️Contracts
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Contracts
