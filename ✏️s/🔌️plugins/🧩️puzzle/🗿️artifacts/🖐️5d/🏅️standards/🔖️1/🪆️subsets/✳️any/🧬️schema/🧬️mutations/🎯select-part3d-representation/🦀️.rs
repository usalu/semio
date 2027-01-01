//! 🧩️ Puzzle5d mutation — `SelectPart3dRepresentation`: chooses a catalog representation by ID.
use crate::standards::v1::subsets::any::schema::diff::Puzzle5dDiff;
use crate::Puzzle5dSnapshot;

//#region 🔖️Mutation
/// 🔩️ `select-part3d-representation` payload.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_dsl_record_derive::DslReceiving)]
#[canonical_json(owner=semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "testkit"), serde(rename_all = "camelCase"))]
#[dsl(keyword = "select-part3d-representation")]
pub struct SelectPart3dRepresentation {
    pub id: String,
    pub new_representation_id: Option<String>,
}

impl<Op> protocol::MutationKind<Puzzle5dSnapshot, Op> for SelectPart3dRepresentation
where
    Op: protocol::Mutation<Puzzle5dSnapshot, Diff = Puzzle5dDiff> + From<SelectPart3dRepresentation>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "select", entity: "part", kind: "select-part3d-representation", record: "SelectedPart3dRepresentation" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Select representation for part \"{}\"", self.id), &format!("Darstellung für Teil \"{}\" auswählen", self.id))
    }
    fn target(&self) -> Vec<String> {
        vec![self.id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<Puzzle5dSnapshot, Op> for SelectPart3dRepresentation
where
    Op: protocol::ColdMutation<Puzzle5dSnapshot, ReferenceDiff = Puzzle5dDiff> + From<SelectPart3dRepresentation>,
{
    fn diff(&self, base: &Puzzle5dSnapshot) -> protocol::MutationOutcome<Puzzle5dDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &Puzzle5dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok({
        super::inverse::inverse(self, base)?
    
    })
}
}
//#endregion 🔖️Mutation

/// 🏗️ Builder — wraps the payload in its dispatch variant.
pub fn select_part_3d_representation<Op>(id: String, new_representation_id: Option<String>) -> Op
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::select_part_3d_representation::SelectPart3dRepresentation>,
{
    Op::from(SelectPart3dRepresentation { id, new_representation_id })
}
