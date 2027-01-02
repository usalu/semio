//! 🔢️ Compact guarded Curve inventory edits with exact reversible row runs.
use crate::diff::Nest2dDiff;
use crate::schema::snapshot::{validate_snapshot, Nest2dLinearElement, Nest2dPoint, Nest2dRefusal, Nest2dSnapshot};
use crate::schema::mutations::support;
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};
use std::collections::BTreeSet;

/// 🧮️ Consecutive equal source rows at their positions in the larger plan.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct LinearQuantityRun {
    pub index: u32,
    pub first_copy: u32,
    pub count: u32,
    pub start: Nest2dPoint,
    pub end: Nest2dPoint,
}

/// 🔢️ Changes one Curve inventory group while preserving each unaffected authored row.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct SetLinearGroupQuantity {
    pub id: String,
    pub expected: u32,
    pub quantity: u32,
    pub expected_total: u32,
    pub template: Nest2dLinearElement,
    pub runs: Vec<LinearQuantityRun>,
}

impl SetLinearGroupQuantity {
    fn conflict(&self) -> Nest2dRefusal { Nest2dRefusal::new("mutation.conflict", "Curve quantity or authored rows changed", "Kurvenanzahl oder bearbeitete Zeilen wurden geändert", self.id.clone()) }
    fn limit(&self, detail: String) -> Nest2dRefusal { Nest2dRefusal::new("mutation.limit", format!("Curve quantity edit cannot be recorded: {detail}"), format!("Kurvenanzahl kann nicht gespeichert werden: {detail}"), self.id.clone()) }
    fn push_run(runs: &mut Vec<LinearQuantityRun>, index: usize, row: &Nest2dLinearElement) {
        if let Some(last) = runs.last_mut() {
            if last.index as usize + last.count as usize == index && last.first_copy.checked_add(last.count) == Some(row.copy) && last.start == row.start && last.end == row.end {
                last.count += 1; return;
            }
        }
        runs.push(LinearQuantityRun { index: index as u32, first_copy: row.copy, count: 1, start: row.start, end: row.end });
    }
    /// 🪴️ Appends the first unpinned copy of an unused Curve group.
    pub fn new_group(base: &Nest2dSnapshot, id: String) -> Result<Self, Nest2dRefusal> {
        let plan = base.rules.linear.as_ref().ok_or_else(|| Nest2dRefusal::new("mutation.conflict", "Curve mode is disabled", "Kurvenmodus ist deaktiviert", "rules.linear"))?;
        let index = plan.elements.len();
        if index >= 20_000 { return Err(Nest2dRefusal::new("mutation.limit", "too many Curve segments", "zu viele Kurvensegmente", id)); }
        if id.is_empty() || plan.elements.iter().any(|element| element.part_id == id) { return Err(Nest2dRefusal::new("mutation.conflict", "Curve group name is empty or in use", "Kurvengruppenname fehlt oder ist vergeben", id)); }
        let template = Nest2dLinearElement { part_id: id.clone(), copy: 0, start: [0.0, 0.0], end: [100.0, 0.0], pinned_distance: None };
        let mut runs = Vec::new();
        Self::push_run(&mut runs, index, &template);
        Ok(Self { id, expected: 0, quantity: 1, expected_total: index as u32, template, runs })
    }
    /// 🎟️ Captures the exact affected rows; pinned copies never disappear through a quantity edit.
    pub fn from_snapshot(base: &Nest2dSnapshot, id: String, quantity: u32) -> Result<Option<Self>, Nest2dRefusal> {
        let plan = base.rules.linear.as_ref().ok_or_else(|| Nest2dRefusal::new("mutation.conflict", "Curve mode is disabled", "Kurvenmodus ist deaktiviert", "rules.linear"))?;
        let mut group: Vec<_> = plan.elements.iter().enumerate().filter(|(_, row)| row.part_id == id).collect();
        if group.is_empty() { return Err(Nest2dRefusal::new("mutation.conflict", "unknown Curve group", "unbekannte Kurvengruppe", id)); }
        group.sort_by_key(|(_, row)| row.copy);
        let expected = group.len() as u32;
        let total = plan.elements.len() as u32;
        if quantity > 20_000 || total - expected + quantity > 20_000 { return Err(Nest2dRefusal::new("mutation.limit", "too many Curve segments", "zu viele Kurvensegmente", id)); }
        if expected == quantity { return Ok(None); }
        let template = group[0].1.clone();
        let mut runs = Vec::new();
        if quantity < expected {
            let needed = (expected - quantity) as usize;
            let selected: BTreeSet<_> = group.iter().rev().filter(|(_, row)| row.pinned_distance.is_none()).take(needed).map(|(index, _)| *index).collect();
            if selected.len() != needed { return Err(Nest2dRefusal::new("mutation.conflict", "unpin Curve copies before reducing their quantity", "Kurvenstücke vor dem Verringern der Anzahl lösen", id)); }
            for index in selected { Self::push_run(&mut runs, index, &plan.elements[index]); }
        } else {
            let copies: BTreeSet<_> = group.iter().map(|(_, row)| row.copy).collect();
            let mut copy = 0u32;
            for index in 0..(quantity - expected) {
                while copies.contains(&copy) { copy = copy.checked_add(1).ok_or_else(|| Nest2dRefusal::new("mutation.limit", "Curve copy identifiers exhausted", "Kurvenstück-IDs sind erschöpft", id.clone()))?; }
                let mut row = template.clone(); row.copy = copy; row.pinned_distance = None;
                Self::push_run(&mut runs, plan.elements.len() + index as usize, &row);
                copy = copy.checked_add(1).ok_or_else(|| Nest2dRefusal::new("mutation.limit", "Curve copy identifiers exhausted", "Kurvenstück-IDs sind erschöpft", id.clone()))?;
            }
        }
        Ok(Some(Self { id, expected, quantity, expected_total: total, template, runs }))
    }
    fn inverse_leaf(&self, after: &Nest2dSnapshot) -> Self {
        let template = after.rules.linear.as_ref().and_then(|plan| plan.elements.iter().filter(|row| row.part_id == self.id).min_by_key(|row| row.copy)).cloned().unwrap_or_else(|| self.template.clone());
        Self { id: self.id.clone(), expected: self.quantity, quantity: self.expected, expected_total: self.expected_total - self.expected + self.quantity, template, runs: self.runs.clone() }
    }
    /// 🔮️ Validates the exact affected rows and both event footprints before replacing the plan.
    pub fn successor<Op>(&self, base: &Nest2dSnapshot) -> Result<Nest2dSnapshot, Nest2dRefusal>
    where Op: protocol::Mutation<Nest2dSnapshot, Diff = Nest2dDiff> + protocol::OpBinary + From<SetLinearGroupQuantity> {
        let plan = base.rules.linear.as_ref().ok_or_else(|| self.conflict())?;
        let group = plan.elements.iter().filter(|row| row.part_id == self.id);
        let count = group.clone().count();
        if count != self.expected as usize || plan.elements.len() != self.expected_total as usize || self.expected == self.quantity || self.quantity > 20_000 || self.template.part_id != self.id { return Err(self.conflict()); }
        if self.expected > 0 && group.min_by_key(|row| row.copy) != Some(&self.template) { return Err(self.conflict()); }
        let total = self.expected_total.checked_sub(self.expected).and_then(|n| n.checked_add(self.quantity)).filter(|n| *n <= 20_000).ok_or_else(|| self.conflict())?;
        let required = self.expected.abs_diff(self.quantity);
        let mut moved = 0u32; let mut end = 0usize;
        for run in &self.runs {
            let index = run.index as usize; let length = run.count as usize;
            if run.count == 0 || index < end || run.first_copy.checked_add(run.count - 1).is_none() { return Err(self.conflict()); }
            end = index.checked_add(length).ok_or_else(|| self.conflict())?;
            if end > self.expected_total.max(total) as usize { return Err(self.conflict()); }
            moved = moved.checked_add(run.count).ok_or_else(|| self.conflict())?;
        }
        if moved != required { return Err(self.conflict()); }
        let mut next = base.clone(); let rows = &mut next.rules.linear.as_mut().unwrap().elements;
        if self.quantity < self.expected {
            for run in &self.runs {
                for offset in 0..run.count {
                    let row = rows.get(run.index as usize + offset as usize).ok_or_else(|| self.conflict())?;
                    if row.part_id != self.id || row.copy != run.first_copy + offset || row.start != run.start || row.end != run.end || row.pinned_distance.is_some() { return Err(self.conflict()); }
                }
            }
            for run in self.runs.iter().rev() { rows.drain(run.index as usize..(run.index + run.count) as usize); }
        } else {
            let mut source = std::mem::take(rows).into_iter(); let mut output = Vec::with_capacity(total as usize);
            for run in &self.runs {
                let target = run.index as usize;
                while output.len() < target { output.push(source.next().ok_or_else(|| self.conflict())?); }
                if output.len() != target { return Err(self.conflict()); }
                for offset in 0..run.count { output.push(Nest2dLinearElement { part_id: self.id.clone(), copy: run.first_copy + offset, start: run.start, end: run.end, pinned_distance: None }); }
            }
            output.extend(source); *rows = output;
        }
        validate_snapshot(&next)?;
        let inverse = self.inverse_leaf(&next);
        let operations: Vec<Op> = vec![self.clone().into(), inverse.into()];
        semio_os_store_one_item::ArtifactStoreOneItemFootprint::for_gesture_iter::<Nest2dSnapshot, Op>(operations.iter()).map_err(|error| self.limit(error.to_string()))?;
        Ok(next)
    }
}
impl<Op> MutationKind<Nest2dSnapshot, Op> for SetLinearGroupQuantity
where Op: protocol::Mutation<Nest2dSnapshot, Diff = Nest2dDiff> + protocol::OpBinary + From<SetLinearGroupQuantity> {
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "set", entity: "Curve group quantity", kind: "set-linear-group-quantity", record: "SetLinearGroupQuantity" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native("Set Curve group quantity", "Anzahl der Kurvengruppe setzen") }
    fn target(&self) -> Vec<String> { vec!["rules".into(), "linear".into(), self.id.clone()] }
}
impl<Op> protocol::ColdMutationKind<Nest2dSnapshot, Op> for SetLinearGroupQuantity
where Op: protocol::ColdMutation<Nest2dSnapshot, ReferenceDiff = Nest2dDiff> + protocol::Mutation<Nest2dSnapshot, Diff = Nest2dDiff> + protocol::OpBinary + From<SetLinearGroupQuantity> {
    fn diff(&self, base: &Nest2dSnapshot) -> protocol::MutationOutcome<Nest2dDiff> { support::outcome(base, self.successor::<Op>(base)) }
    fn inverse(&self, base: &Nest2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        let Ok(next) = self.successor::<Op>(base) else { return Ok(Vec::new()); };
        Ok(vec![self.inverse_leaf(&next).into()])
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
