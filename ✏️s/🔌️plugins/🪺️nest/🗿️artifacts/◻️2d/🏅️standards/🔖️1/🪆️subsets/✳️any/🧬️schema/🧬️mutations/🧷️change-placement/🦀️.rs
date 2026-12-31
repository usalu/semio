//! 🧷️ Atomic compare-and-swap of one placement.
use crate::diff::Nest2dDiff;
use crate::schema::snapshot::{placement, validate_placement, Nest2dPlacement, Nest2dRefusal, Nest2dSnapshot};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

/// 🧷️ Replaces one placement only while it matches the expected placement; absence means unplaced.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct ChangePlacement {
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub expected: Option<Nest2dPlacement>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub replacement: Option<Nest2dPlacement>,
}

/// 🔮️ Applies the guard without changing other placements.
pub fn successor(payload: &ChangePlacement, base: &Nest2dSnapshot) -> Result<Nest2dSnapshot, Nest2dRefusal> {
    let row = payload.expected.as_ref().or(payload.replacement.as_ref()).ok_or_else(|| Nest2dRefusal::new("mutation.conflict", "placement is missing", "Platzierung fehlt", "placement"))?;
    let key = row.key();
    if crate::schema::snapshot::is_waiting_reserved(base, &key) { return Err(Nest2dRefusal::new("mutation.conflict", "copy is reserved", "Stück ist reserviert", key.to_string())); }
    if payload.expected.as_ref().is_some_and(|row| row.key() != key) || payload.replacement.as_ref().is_some_and(|row| row.key() != key) || placement(base, &key.part_id, key.copy) != payload.expected.as_ref() {
        return Err(Nest2dRefusal::new("mutation.conflict", "placement changed", "Platzierung wurde geändert", key.to_string()));
    }
    let mut next = base.clone();
    if let Some(replacement) = &payload.replacement {
        validate_placement(base, replacement)?;
        crate::schema::mutations::support::upsert(&mut next, replacement.clone());
    } else {
        next.placements.retain(|row| row.key() != key);
    }
    Ok(next)
}

impl<Op> MutationKind<Nest2dSnapshot, Op> for ChangePlacement
where Op: protocol::Mutation<Nest2dSnapshot, Diff = Nest2dDiff> + From<ChangePlacement> {
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "change", entity: "placement", kind: "change-placement", record: "ChangedPlacement" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&"Change placement".to_string(), &"Platzierung ändern".to_string())
    }
    fn target(&self) -> Vec<String> { self.expected.as_ref().or(self.replacement.as_ref()).map(|row| vec![row.key().to_string()]).unwrap_or_default() }
}

impl<Op> protocol::ColdMutationKind<Nest2dSnapshot, Op> for ChangePlacement
where Op: protocol::ColdMutation<Nest2dSnapshot, ReferenceDiff = Nest2dDiff> + From<ChangePlacement> {
    fn diff(&self, base: &Nest2dSnapshot) -> protocol::MutationOutcome<Nest2dDiff> {
        crate::schema::mutations::support::outcome(base, successor(self, base))
    }
    fn inverse(&self, base: &Nest2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        if successor(self, base).map_or(true, |next| next == *base) { return Ok(Vec::new()); }
        Ok(vec![ChangePlacement { expected: self.replacement.clone(), replacement: self.expected.clone() }.into()])
    }
}
