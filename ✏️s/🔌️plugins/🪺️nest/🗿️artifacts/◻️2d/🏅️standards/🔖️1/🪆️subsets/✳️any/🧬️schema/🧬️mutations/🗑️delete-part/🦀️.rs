//! 🗑️ `delete-part`: Deletes one part together with its placements.

use crate::diff::Nest2dDiff;
use crate::schema::snapshot::{Nest2dSnapshot, Nest2dPlacement, Nest2dPart, Nest2dInstanceKey};
use crate::mutations::{create_part::CreatePart, kind_restore::admit, support::outcome};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️DeletePart
/// 🗑️ Deletes one part together with its placements.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct DeletePart {
    pub id: String,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub expected: Option<Nest2dPart>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub expected_placements: Option<Vec<Nest2dPlacement>>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub expected_reservations: Option<Vec<Nest2dInstanceKey>>,
}

impl DeletePart {
    /// 🛡️ Captures the authored kind and the rows this deletion removes.
    pub fn from_snapshot(base: &Nest2dSnapshot, id: String) -> Result<Self, crate::schema::snapshot::Nest2dRefusal> {
        use crate::mutations::{kind_restore::Owner, support::missing_part};
        use crate::schema::snapshot::part;
        let expected = part(base, &id).ok_or_else(|| missing_part(&id))?.clone();
        let expected_placements = Owner::Part(&id).rows(base);
        let expected_reservations = base.waiting_reservations.iter().filter(|key| key.part_id == id).cloned().collect();
        Ok(Self { id, expected: Some(expected), expected_placements: Some(expected_placements), expected_reservations: Some(expected_reservations) })
    }
}

impl<Op> MutationKind<Nest2dSnapshot, Op> for DeletePart
where
    Op: protocol::Mutation<Nest2dSnapshot, Diff = Nest2dDiff> + From<DeletePart>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "delete", entity: "part", kind: "delete-part", record: "DeletedPart" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Delete part \"{}\"", self.id), &format!("Teil \"{}\" löschen", self.id))
    }

    fn target(&self) -> Vec<String> {
        vec![self.id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<Nest2dSnapshot, Op> for DeletePart
where
    Op: protocol::ColdMutation<Nest2dSnapshot, ReferenceDiff = Nest2dDiff>
        + protocol::Mutation<Nest2dSnapshot, Diff = Nest2dDiff> + protocol::OpBinary + From<DeletePart> + From<CreatePart>,
{
    fn diff(&self, base: &Nest2dSnapshot) -> protocol::MutationOutcome<Nest2dDiff> {
        outcome(base, super::diff::successor(self, base).and_then(|next| {
            let inverse = super::inverse::leaf(self, base)?;
            admit::<Op>(self.clone().into(), inverse.into())?;
            Ok(next)
        }))
    }

    fn inverse(&self, base: &Nest2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        if super::diff::successor(self, base).is_err() { return Ok(Vec::new()); }
        let Ok(inverse) = super::inverse::leaf(self, base) else { return Ok(Vec::new()) };
        if admit::<Op>(self.clone().into(), inverse.clone().into()).is_err() { return Ok(Vec::new()); }
        Ok(vec![inverse.into()])
    }
}
//#endregion 🔖️DeletePart
