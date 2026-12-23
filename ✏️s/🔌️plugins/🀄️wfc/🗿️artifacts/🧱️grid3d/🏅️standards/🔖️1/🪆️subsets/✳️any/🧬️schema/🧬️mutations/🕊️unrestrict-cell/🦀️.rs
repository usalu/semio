//! 🕊️ `s.wfc.grid3d` mutation — `UnrestrictCell`: gives one cell back the full tile domain.

use crate::diff::Grid3dDiff;
use crate::schema::snapshot::*;
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️UnrestrictCell
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::NativeReceive, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct UnrestrictCell {
    pub x: u32,
    pub y: u32,
    pub z: u32,
}

/// 🏗️ Builder — wraps the payload in its dispatch variant.
pub fn unrestrict_cell<Op>(x: u32, y: u32, z: u32) -> Op
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::unrestrict_cell::UnrestrictCell>,
{
    Op::from(UnrestrictCell { x, y, z })
}

impl<Op> MutationKind<Grid3dSnapshot, Op> for UnrestrictCell
where
    Op: protocol::Mutation<Grid3dSnapshot, Diff = Grid3dDiff> + From<UnrestrictCell> + From<crate::standards::v1::subsets::any::schema::mutations::restrict_cell::RestrictCell>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "clear", entity: "cell-domain", kind: "unrestrict-cell", record: "ClearedCellDomain" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Lift the restriction of cell {}", cell_key(self.x, self.y, self.z)), &format!("Einschränkung von Zelle {} aufheben", cell_key(self.x, self.y, self.z)))
    }
    fn target(&self) -> Vec<String> {
        vec![cell_key(self.x, self.y, self.z)]
    }
}

impl<Op> protocol::ColdMutationKind<Grid3dSnapshot, Op> for UnrestrictCell
where
    Op: protocol::ColdMutation<Grid3dSnapshot, ReferenceDiff = Grid3dDiff> + From<UnrestrictCell> + From<crate::standards::v1::subsets::any::schema::mutations::restrict_cell::RestrictCell>,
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
//#endregion 🔖️UnrestrictCell
