//! 🧬️ Guarded, bounded Curve mutation.
use crate::diff::Nest2dDiff;
use crate::schema::snapshot::{validate_linear, validate_snapshot, Nest2dLinearSnapshot, Nest2dRefusal, Nest2dSnapshot};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

/// 🧮️ One exact inverse correction after a floating-point translation.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct LinearCurveCorrection { pub index: u32, pub axis: u8, pub xor_bits: u64 }

/// ✍️ One compact target geometry change.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "kind", rename_all = "camelCase")]
pub enum LinearCurveEdit {
    Vertex { index: u32, replacement: [f64; 2] },
    Translate { delta: [f64; 2], corrections: Vec<LinearCurveCorrection> },
    Replace { points: Vec<[f64; 2]> },
}

/// 🎯️ Changes the guarded target curve without carrying its inventory.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct SetLinearCurve { pub expected_curve: String, pub edit: LinearCurveEdit }

impl SetLinearCurve {
    fn conflict() -> Nest2dRefusal { Nest2dRefusal::new("mutation.conflict", "Curve target changed", "Kurvenziel wurde geändert", "rules.linear.curve") }
    fn apply_to(&self, plan: &mut Nest2dLinearSnapshot) -> Result<(), Nest2dRefusal> {
        if self.expected_curve != crate::schema::snapshot::linear_curve_identity(&plan.curve) { return Err(Self::conflict()); }
        match &self.edit {
            LinearCurveEdit::Vertex { index, replacement } => *plan.curve.get_mut(*index as usize).ok_or_else(Self::conflict)? = *replacement,
            LinearCurveEdit::Replace { points } => plan.curve.clone_from(points),
            LinearCurveEdit::Translate { delta, corrections } => {
                if delta.iter().any(|value| !value.is_finite()) { return Err(Self::conflict()); }
                for point in &mut plan.curve { for axis in 0..2 { point[axis] += delta[axis]; } }
                let mut previous = None;
                for correction in corrections {
                    let key = (correction.index, correction.axis);
                    if correction.axis >= 2 || correction.xor_bits == 0 || previous.is_some_and(|last| key <= last) { return Err(Self::conflict()); }
                    let coordinate = &mut plan.curve.get_mut(correction.index as usize).ok_or_else(Self::conflict)?[correction.axis as usize];
                    *coordinate = f64::from_bits(coordinate.to_bits() ^ correction.xor_bits);
                    previous = Some(key);
                }
            }
        }
        Ok(())
    }
    fn inverse_leaf(&self, before: &Nest2dLinearSnapshot, after: &Nest2dLinearSnapshot) -> Self {
        let edit = match &self.edit {
            LinearCurveEdit::Vertex { index, .. } => LinearCurveEdit::Vertex { index: *index, replacement: before.curve[*index as usize] },
            LinearCurveEdit::Replace { .. } => LinearCurveEdit::Replace { points: before.curve.clone() },
            LinearCurveEdit::Translate { delta, .. } => {
                let reverse = [-delta[0], -delta[1]];
                let mut corrections = Vec::new();
                for (index, (old, new)) in before.curve.iter().zip(&after.curve).enumerate() {
                    for axis in 0..2 {
                        let xor_bits = (new[axis] + reverse[axis]).to_bits() ^ old[axis].to_bits();
                        if xor_bits != 0 { corrections.push(LinearCurveCorrection { index: index as u32, axis: axis as u8, xor_bits }); }
                    }
                }
                LinearCurveEdit::Translate { delta: reverse, corrections }
            }
        };
        Self { expected_curve: crate::schema::snapshot::linear_curve_identity(&after.curve), edit }
    }
    /// 📍️ Projects a pending guarded edit against the current authored plan.
    pub fn plan_after(&self, current: &Nest2dLinearSnapshot) -> Option<Nest2dLinearSnapshot> {
        let mut next = current.clone();
        self.apply_to(&mut next).ok()?;
        if next.curve == current.curve { return None; }
        validate_linear(&next).ok()?;
        Some(next)
    }
    /// 🔮️ Validates the target and both Store footprints before applying the edit.
    pub fn successor<Op>(&self, base: &Nest2dSnapshot) -> Result<Nest2dSnapshot, Nest2dRefusal>
    where Op: protocol::Mutation<Nest2dSnapshot, Diff = Nest2dDiff> + protocol::OpBinary + From<SetLinearCurve> {
        let before = base.rules.linear.as_ref().ok_or_else(Self::conflict)?;
        let mut next = base.clone();
        self.apply_to(next.rules.linear.as_mut().unwrap())?;
        let after = next.rules.linear.as_ref().unwrap();
        if before.curve == after.curve { return Err(Self::conflict()); }
        validate_snapshot(&next)?;
        let operations: Vec<Op> = vec![self.clone().into(), self.inverse_leaf(before, after).into()];
        semio_os_store_one_item::ArtifactStoreOneItemFootprint::for_gesture_iter::<Nest2dSnapshot, Op>(operations.iter())
            .map_err(|error| Nest2dRefusal::new("mutation.limit", format!("Curve edit cannot be recorded: {error}"), format!("Kurvenänderung kann nicht gespeichert werden: {error}"), "rules.linear.curve"))?;
        Ok(next)
    }
}
impl<Op> MutationKind<Nest2dSnapshot, Op> for SetLinearCurve
where Op: protocol::Mutation<Nest2dSnapshot, Diff = Nest2dDiff> + protocol::OpBinary + From<SetLinearCurve> {
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "set", entity: "Curve target", kind: "set-linear-curve", record: "SetLinearCurve" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native("Set Curve target", "Kurvenziel setzen") }
    fn target(&self) -> Vec<String> { vec!["rules".into(), "linear".into(), "curve".into()] }
}
impl<Op> protocol::ColdMutationKind<Nest2dSnapshot, Op> for SetLinearCurve
where Op: protocol::ColdMutation<Nest2dSnapshot, ReferenceDiff = Nest2dDiff> + protocol::Mutation<Nest2dSnapshot, Diff = Nest2dDiff> + protocol::OpBinary + From<SetLinearCurve> {
    fn diff(&self, base: &Nest2dSnapshot) -> protocol::MutationOutcome<Nest2dDiff> { crate::schema::mutations::support::outcome(base, self.successor::<Op>(base)) }
    fn inverse(&self, base: &Nest2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        let Ok(next) = self.successor::<Op>(base) else { return Ok(Vec::new()); };
        Ok(vec![self.inverse_leaf(base.rules.linear.as_ref().unwrap(), next.rules.linear.as_ref().unwrap()).into()])
    }
}

