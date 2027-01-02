//! 🧬️ Guarded, bounded Curve mutation.
use crate::diff::Nest2dDiff;
use crate::schema::snapshot::{validate_linear, validate_snapshot, Nest2dLinearSnapshot, Nest2dRefusal, Nest2dSnapshot};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

/// 📌️ One exact authored Curve row and its next pin.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct LinearPinChange {
    pub expected: crate::schema::snapshot::Nest2dLinearElement,
    pub replacement: Option<f64>,
}

/// 📌️ Changes only the selected, unchanged Curve copies.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct SetLinearPins { pub changes: Vec<LinearPinChange>, pub expected_curve: Option<String> }

impl SetLinearPins {
    fn conflict() -> Nest2dRefusal { Nest2dRefusal::new("mutation.conflict", "Curve copy changed", "Kurvenstück wurde geändert", "rules.linear") }
    fn inverse_leaf(&self, curve: &str) -> Self {
        Self { expected_curve: self.changes.iter().any(|change| change.expected.pinned_distance.is_some()).then(|| curve.to_string()), changes: self.changes.iter().map(|change| {
            let mut expected = change.expected.clone();
            expected.pinned_distance = change.replacement;
            LinearPinChange { expected, replacement: change.expected.pinned_distance }
        }).collect() }
    }
    fn apply_to(&self, plan: &mut Nest2dLinearSnapshot) -> Result<(), Nest2dRefusal> {
        if self.changes.is_empty() { return Err(Self::conflict()); }
        let adopts = self.changes.iter().any(|change| change.replacement.is_some());
        if adopts != self.expected_curve.is_some() || (adopts && self.expected_curve.as_deref() != Some(crate::schema::snapshot::linear_curve_identity(&plan.curve).as_str())) { return Err(Self::conflict()); }
        let mut selected = std::collections::BTreeMap::new();
        for change in &self.changes {
            if change.expected.pinned_distance == change.replacement || selected.insert((change.expected.part_id.as_str(), change.expected.copy), change).is_some() { return Err(Self::conflict()); }
        }
        let mut found = 0usize;
        for row in &mut plan.elements {
            if let Some(change) = selected.get(&(row.part_id.as_str(), row.copy)) {
                if *row != change.expected { return Err(Self::conflict()); }
                row.pinned_distance = change.replacement;
                found += 1;
            }
        }
        if found != selected.len() { return Err(Self::conflict()); }
        Ok(())
    }
    /// 📍️ Projects a pending guarded pin against the current authored plan.
    pub fn plan_after(&self, current: &Nest2dLinearSnapshot) -> Option<Nest2dLinearSnapshot> {
        let mut next = current.clone();
        self.apply_to(&mut next).ok()?;
        validate_linear(&next).ok()?;
        Some(next)
    }
    /// 🔮️ Validates the selected rows and both Store footprints before applying the pins.
    pub fn successor<Op>(&self, base: &Nest2dSnapshot) -> Result<Nest2dSnapshot, Nest2dRefusal>
    where Op: protocol::Mutation<Nest2dSnapshot, Diff = Nest2dDiff> + protocol::OpBinary + From<SetLinearPins> {
        let curve = crate::schema::snapshot::linear_curve_identity(&base.rules.linear.as_ref().ok_or_else(Self::conflict)?.curve);
        let mut next = base.clone();
        self.apply_to(next.rules.linear.as_mut().unwrap())?;
        validate_snapshot(&next)?;
        let operations: Vec<Op> = vec![self.clone().into(), self.inverse_leaf(&curve).into()];
        semio_os_store_one_item::ArtifactStoreOneItemFootprint::for_gesture_iter::<Nest2dSnapshot, Op>(operations.iter())
            .map_err(|error| Nest2dRefusal::new("mutation.limit", format!("Curve pins cannot be recorded: {error}"), format!("Kurvenfixierungen können nicht gespeichert werden: {error}"), "rules.linear"))?;
        Ok(next)
    }
}
impl<Op> MutationKind<Nest2dSnapshot, Op> for SetLinearPins
where Op: protocol::Mutation<Nest2dSnapshot, Diff = Nest2dDiff> + protocol::OpBinary + From<SetLinearPins> {
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "set", entity: "Curve pins", kind: "set-linear-pins", record: "SetLinearPins" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native("Set Curve pins", "Kurvenfixierungen setzen") }
    fn target(&self) -> Vec<String> { vec!["rules".into(), "linear".into()] }
}
impl<Op> protocol::ColdMutationKind<Nest2dSnapshot, Op> for SetLinearPins
where Op: protocol::ColdMutation<Nest2dSnapshot, ReferenceDiff = Nest2dDiff> + protocol::Mutation<Nest2dSnapshot, Diff = Nest2dDiff> + protocol::OpBinary + From<SetLinearPins> {
    fn diff(&self, base: &Nest2dSnapshot) -> protocol::MutationOutcome<Nest2dDiff> { crate::schema::mutations::support::outcome(base, self.successor::<Op>(base)) }
    fn inverse(&self, base: &Nest2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        if self.successor::<Op>(base).is_err() { return Ok(Vec::new()); }
        let curve = crate::schema::snapshot::linear_curve_identity(&base.rules.linear.as_ref().unwrap().curve);
        Ok(vec![self.inverse_leaf(&curve).into()])
    }
}

