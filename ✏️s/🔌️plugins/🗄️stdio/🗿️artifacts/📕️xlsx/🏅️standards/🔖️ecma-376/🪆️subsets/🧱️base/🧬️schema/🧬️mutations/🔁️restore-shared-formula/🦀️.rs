//! 🔁️ Atomic restoration of a shared formula group.

use super::*;

/// 📍️ A follower position recorded when the original group is materialized.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct SharedFormulaMember {
    pub row: u32,
    pub column: u32,
}

/// 🔁️ Restores an anchor and its materialized followers together.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct RestoreSharedFormula {
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub set_anchor: Option<set_cell::SetCell>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub insert_anchor: Option<insert_cell::InsertCell>,
    pub followers: Vec<set_cell::SetCell>,
    pub members: Vec<SharedFormulaMember>,
}

impl protocol::MutationKind<XlsxSnapshot, XlsxMutation> for RestoreSharedFormula {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "restore", entity: "shared-formula", kind: "restore-shared-formula", record: "RestoreSharedFormula" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native("Restore shared formula", "Gemeinsame Formel wiederherstellen") }
    fn target(&self) -> Vec<String> {
        let part = self.set_anchor.as_ref().map(|anchor| &anchor.address.part_path).or_else(|| self.insert_anchor.as_ref().map(|anchor| &anchor.address.worksheet.part_path));
        part.map_or_else(Vec::new, |part| vec!["xmlParts".into(), part.clone(), "document".into(), "root".into()])
    }
}

impl protocol::ColdMutationKind<XlsxSnapshot, XlsxMutation> for RestoreSharedFormula {
    fn diff(&self, base: &XlsxSnapshot) -> protocol::MutationOutcome<XlsxDiff> { plan_outcome(canonical_edit::restore_shared_formula_plan(base, self)) }
    fn inverse(&self, base: &XlsxSnapshot) -> Result<Vec<XlsxMutation>, semio_framework_value::ValueError> { Ok(plan_inverse(canonical_edit::restore_shared_formula_plan(base, self))) }
}
