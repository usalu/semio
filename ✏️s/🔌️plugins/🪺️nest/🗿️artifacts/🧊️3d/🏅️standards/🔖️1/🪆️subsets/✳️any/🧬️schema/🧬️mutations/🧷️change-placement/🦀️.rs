//! 🧷️ Atomic conditional placement change.
use crate::diff::Nest3dDiff;
use crate::schema::snapshot::{Nest3dSnapshot, Placement3d};
use crate::schema::mutations::{invalid, no_op, placement_outcome, sort_placements};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

/// 🧷️ Replaces a placement only while it matches the expected value; absence means unplaced.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
#[mutation_leaf(contract = ::protocol)]
pub struct ChangePlacement {
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub expected: Option<Placement3d>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub replacement: Option<Placement3d>,
}

impl ChangePlacement {
    fn successor(&self, base: &Nest3dSnapshot) -> Result<Vec<Placement3d>, String> {
        let row = self.expected.as_ref().or(self.replacement.as_ref()).ok_or("placement is missing")?;
        let key = row.placement_key();
        if self.expected.as_ref().is_some_and(|row| row.placement_key() != key) || self.replacement.as_ref().is_some_and(|row| row.placement_key() != key) || base.placements.iter().find(|row| row.placement_key() == key) != self.expected.as_ref() { return Err("placement changed".into()); }
        if let Some(row) = &self.replacement {
            if base.is_waiting_reserved(&key) { return Err("copy is reserved".into()); }
            row.pose.validate()?;
            if !base.admits(row) { return Err("placement target is missing".into()); }
        }
        if self.expected == self.replacement { return Ok(base.placements.clone()); }
        let mut rows = base.placements.clone();
        rows.retain(|row| row.placement_key() != key);
        if let Some(row) = &self.replacement { rows.push(row.clone()); }
        sort_placements(&mut rows);
        Ok(rows)
    }
}
impl<Op> MutationKind<Nest3dSnapshot, Op> for ChangePlacement
where Op: protocol::Mutation<Nest3dSnapshot, Diff = Nest3dDiff> + From<ChangePlacement> {
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "change", entity: "placement", kind: "change-placement", record: "ChangedPlacement" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native(&"Change placement".to_string(), &"Platzierung ändern".to_string()) }
    fn target(&self) -> Vec<String> { self.expected.as_ref().or(self.replacement.as_ref()).map(|row| vec![format!("{}#{}", row.part_id, row.copy)]).unwrap_or_default() }
}
impl<Op> protocol::ColdMutationKind<Nest3dSnapshot, Op> for ChangePlacement
where Op: protocol::ColdMutation<Nest3dSnapshot, ReferenceDiff = Nest3dDiff> + From<ChangePlacement> {
    fn diff(&self, base: &Nest3dSnapshot) -> protocol::MutationOutcome<Nest3dDiff> {
        match self.successor(base) { Ok(rows) if rows == base.placements => no_op("The placement already is as requested.".into()), Ok(rows) => placement_outcome(base, rows, 0), Err(reason) => invalid(reason, "placement") }
    }
    fn inverse(&self, base: &Nest3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        if self.successor(base).map_or(true, |rows| rows == base.placements) { return Ok(Vec::new()); }
        Ok(vec![ChangePlacement { expected: self.replacement.clone(), replacement: self.expected.clone() }.into()])
    }
}
