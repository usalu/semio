//! 🎚️ `s.wfc.grid3d` mutation — `RestrictCell`: narrows one cell to a subset of tiles before the solve runs.

use crate::diff::Grid3dDiff;
use crate::schema::snapshot::*;
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️RestrictCell
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::NativeReceive, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct RestrictCell {
    pub restricted: Grid3dRestrictedCell,
}

/// 🏗️ Builder — wraps the payload in its dispatch variant.
pub fn restrict_cell<Op>(restricted: Grid3dRestrictedCell) -> Op
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::restrict_cell::RestrictCell>,
{
    Op::from(RestrictCell { restricted })
}

impl<Op> MutationKind<Grid3dSnapshot, Op> for RestrictCell
where
    Op: protocol::Mutation<Grid3dSnapshot, Diff = Grid3dDiff> + From<RestrictCell> + From<crate::standards::v1::subsets::any::schema::mutations::unrestrict_cell::UnrestrictCell>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "change", entity: "cell-domain", kind: "restrict-cell", record: "ChangedCellDomain" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Restrict cell {} to {}", cell_key(self.restricted.x, self.restricted.y, self.restricted.z), self.restricted.tile_ids.join(", ")), &format!("Zelle {} auf {} einschränken", cell_key(self.restricted.x, self.restricted.y, self.restricted.z), self.restricted.tile_ids.join(", ")))
    }
    fn target(&self) -> Vec<String> {
        vec![cell_key(self.restricted.x, self.restricted.y, self.restricted.z)]
    }
}

impl<Op> protocol::ColdMutationKind<Grid3dSnapshot, Op> for RestrictCell
where
    Op: protocol::ColdMutation<Grid3dSnapshot, ReferenceDiff = Grid3dDiff> + From<RestrictCell> + From<crate::standards::v1::subsets::any::schema::mutations::unrestrict_cell::UnrestrictCell>,
{
    fn diff(&self, base: &Grid3dSnapshot) -> protocol::MutationOutcome<Grid3dDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &Grid3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok({
        super::inverse::inverse(self, base)?
    
    })
}
}
//#endregion 🔖️RestrictCell
