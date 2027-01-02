//! 🧬️ Guarded, bounded Curve mutation.
use crate::diff::Nest2dDiff;
use crate::schema::snapshot::{validate_linear, validate_snapshot, Nest2dLinearSnapshot, Nest2dRefusal, Nest2dSnapshot};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

/// 📐️ One coordinate shared by copies of a Curve inventory kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum LinearGroupAxis { StartX, StartY, EndX, EndY }
impl LinearGroupAxis {
    /// 🔤️ Parses one inspector coordinate token.
    pub fn from_token(token: &str) -> Option<Self> { match token { "StartX" => Some(Self::StartX), "StartY" => Some(Self::StartY), "EndX" => Some(Self::EndX), "EndY" => Some(Self::EndY), _ => None } }
    /// 🛡️ Captures the selected kind's coordinate and membership identity.
    pub fn source(self, plan: &Nest2dLinearSnapshot, id: &str) -> Option<String> { crate::schema::snapshot::linear_group_coordinate_identity(plan, id, self.code()) }
    fn code(self) -> u8 { match self { Self::StartX => 0, Self::StartY => 1, Self::EndX => 2, Self::EndY => 3 } }
    /// 📏️ Reads the selected coordinate from an authored copy.
    pub fn get(self, row: &crate::schema::snapshot::Nest2dLinearElement) -> f64 { match self { Self::StartX => row.start[0], Self::StartY => row.start[1], Self::EndX => row.end[0], Self::EndY => row.end[1] } }
    fn set(self, row: &mut crate::schema::snapshot::Nest2dLinearElement, value: f64) { match self { Self::StartX => row.start[0] = value, Self::StartY => row.start[1] = value, Self::EndX => row.end[0] = value, Self::EndY => row.end[1] = value } }
}

/// 🧮️ Consecutive copy IDs sharing one coordinate.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct LinearCoordinateRun { pub first_copy: u32, pub count: u32, pub value: f64 }

/// 📐️ Changes one coordinate of an exact Curve kind while preserving other fields.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct SetLinearGroupGeometry { pub id: String, pub axis: LinearGroupAxis, pub expected_group: String, pub runs: Vec<LinearCoordinateRun> }

impl SetLinearGroupGeometry {
    fn conflict() -> Nest2dRefusal { Nest2dRefusal::new("mutation.conflict", "Curve group changed", "Kurvengruppe wurde geändert", "rules.linear.elements") }
    fn runs(rows: &[&crate::schema::snapshot::Nest2dLinearElement], value: impl Fn(&crate::schema::snapshot::Nest2dLinearElement) -> f64) -> Vec<LinearCoordinateRun> {
        let mut runs: Vec<LinearCoordinateRun> = Vec::new();
        for row in rows {
            let next = value(row);
            if let Some(last) = runs.last_mut() {
                if last.first_copy.checked_add(last.count) == Some(row.copy) && last.value.to_bits() == next.to_bits() { last.count += 1; continue; }
            }
            runs.push(LinearCoordinateRun { first_copy: row.copy, count: 1, value: next });
        }
        runs
    }
    /// 🎟️ Captures the selected kind's current coordinate and membership.
    pub fn from_snapshot(base: &Nest2dSnapshot, id: String, axis: LinearGroupAxis, replacement: f64) -> Result<Option<Self>, Nest2dRefusal> {
        let plan = base.rules.linear.as_ref().ok_or_else(Self::conflict)?;
        let mut rows: Vec<_> = plan.elements.iter().filter(|row| row.part_id == id).collect();
        if rows.is_empty() || !replacement.is_finite() { return Err(Self::conflict()); }
        if rows.iter().all(|row| axis.get(row) == replacement) { return Ok(None); }
        rows.sort_by_key(|row| row.copy);
        let expected_group = crate::schema::snapshot::linear_group_coordinate_identity(plan, &id, axis.code()).ok_or_else(Self::conflict)?;
        Ok(Some(Self { id, axis, expected_group, runs: Self::runs(&rows, |_| replacement) }))
    }
    fn apply_to(&self, plan: &mut Nest2dLinearSnapshot) -> Result<(), Nest2dRefusal> {
        if crate::schema::snapshot::linear_group_coordinate_identity(plan, &self.id, self.axis.code()).as_deref() != Some(self.expected_group.as_str()) { return Err(Self::conflict()); }
        let count = plan.elements.iter().filter(|row| row.part_id == self.id).count();
        let mut values = std::collections::BTreeMap::new();
        let mut previous = None;
        for run in &self.runs {
            let end = run.first_copy.checked_add(run.count.checked_sub(1).ok_or_else(Self::conflict)?).ok_or_else(Self::conflict)?;
            if !run.value.is_finite() || previous.is_some_and(|last| run.first_copy <= last) || run.count as usize > count.saturating_sub(values.len()) { return Err(Self::conflict()); }
            for copy in run.first_copy..=end { values.insert(copy, run.value); }
            previous = Some(end);
        }
        if values.len() != count { return Err(Self::conflict()); }
        let mut changed = false;
        for row in plan.elements.iter_mut().filter(|row| row.part_id == self.id) {
            let value = *values.get(&row.copy).ok_or_else(Self::conflict)?;
            changed |= self.axis.get(row) != value;
            self.axis.set(row, value);
        }
        if !changed { return Err(Self::conflict()); }
        Ok(())
    }
    fn inverse_leaf(&self, before: &Nest2dLinearSnapshot, after: &Nest2dLinearSnapshot) -> Self {
        let mut rows: Vec<_> = before.elements.iter().filter(|row| row.part_id == self.id).collect();
        rows.sort_by_key(|row| row.copy);
        Self { id: self.id.clone(), axis: self.axis, expected_group: crate::schema::snapshot::linear_group_coordinate_identity(after, &self.id, self.axis.code()).unwrap(), runs: Self::runs(&rows, |row| self.axis.get(row)) }
    }
    /// 📍️ Projects a pending guarded kind edit against the current authored plan.
    pub fn plan_after(&self, current: &Nest2dLinearSnapshot) -> Option<Nest2dLinearSnapshot> {
        let mut next = current.clone(); self.apply_to(&mut next).ok()?; validate_linear(&next).ok()?; Some(next)
    }
    /// 🔮️ Validates the kind and both Store footprints before applying the edit.
    pub fn successor<Op>(&self, base: &Nest2dSnapshot) -> Result<Nest2dSnapshot, Nest2dRefusal>
    where Op: protocol::Mutation<Nest2dSnapshot, Diff = Nest2dDiff> + protocol::OpBinary + From<SetLinearGroupGeometry> {
        let before = base.rules.linear.as_ref().ok_or_else(Self::conflict)?;
        let mut next = base.clone(); self.apply_to(next.rules.linear.as_mut().unwrap())?; validate_snapshot(&next)?;
        let operations: Vec<Op> = vec![self.clone().into(), self.inverse_leaf(before, next.rules.linear.as_ref().unwrap()).into()];
        semio_os_store_one_item::ArtifactStoreOneItemFootprint::for_gesture_iter::<Nest2dSnapshot, Op>(operations.iter())
            .map_err(|error| Nest2dRefusal::new("mutation.limit", format!("Curve group edit cannot be recorded: {error}"), format!("Kurvengruppenänderung kann nicht gespeichert werden: {error}"), "rules.linear.elements"))?;
        Ok(next)
    }
}
impl<Op> MutationKind<Nest2dSnapshot, Op> for SetLinearGroupGeometry
where Op: protocol::Mutation<Nest2dSnapshot, Diff = Nest2dDiff> + protocol::OpBinary + From<SetLinearGroupGeometry> {
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "set", entity: "Curve group geometry", kind: "set-linear-group-geometry", record: "SetLinearGroupGeometry" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native("Set Curve group geometry", "Kurvengruppengeometrie setzen") }
    fn target(&self) -> Vec<String> { vec!["rules".into(), "linear".into(), self.id.clone()] }
}
impl<Op> protocol::ColdMutationKind<Nest2dSnapshot, Op> for SetLinearGroupGeometry
where Op: protocol::ColdMutation<Nest2dSnapshot, ReferenceDiff = Nest2dDiff> + protocol::Mutation<Nest2dSnapshot, Diff = Nest2dDiff> + protocol::OpBinary + From<SetLinearGroupGeometry> {
    fn diff(&self, base: &Nest2dSnapshot) -> protocol::MutationOutcome<Nest2dDiff> { crate::schema::mutations::support::outcome(base, self.successor::<Op>(base)) }
    fn inverse(&self, base: &Nest2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        let Ok(next) = self.successor::<Op>(base) else { return Ok(Vec::new()); };
        Ok(vec![self.inverse_leaf(base.rules.linear.as_ref().unwrap(), next.rules.linear.as_ref().unwrap()).into()])
    }
}
