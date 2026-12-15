//! 🧷 Reclassifies one adjacency edge — its endpoints stay, only the relation class changes.

use crate::diff::Wfc2dDiff;
use crate::schema::snapshot::Wfc2dSnapshot;
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️ChangeEdgeRelation
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct ChangeEdgeRelation {
    pub id: String,
    pub relation: String,
}

/// 🏗️ Builder — wraps the payload in its dispatch variant.
pub fn change_edge_relation<Op>(id: String, relation: String) -> Op
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::change_edge_relation::ChangeEdgeRelation>,
{
    Op::from(ChangeEdgeRelation { id, relation })
}

impl<Op> MutationKind<Wfc2dSnapshot, Op> for ChangeEdgeRelation
where
    Op: protocol::Mutation<Wfc2dSnapshot, Diff = Wfc2dDiff> + From<ChangeEdgeRelation>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "change", entity: "edge-relation", kind: "change-edge-relation", record: "ChangedEdgeRelation" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Set relation of edge \"{}\" to \"{}\"", self.id, self.relation), &format!("Beziehung der Kante \"{}\" auf \"{}\" setzen", self.id, self.relation))
    }
    fn target(&self) -> Vec<String> {
        vec![self.id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<Wfc2dSnapshot, Op> for ChangeEdgeRelation
where
    Op: protocol::ColdMutation<Wfc2dSnapshot, ReferenceDiff = Wfc2dDiff> + From<ChangeEdgeRelation>,
{
    fn diff(&self, base: &Wfc2dSnapshot) -> protocol::MutationOutcome<Wfc2dDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &Wfc2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️ChangeEdgeRelation
