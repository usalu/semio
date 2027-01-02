//! 🧬️ Guarded, bounded Curve mutation.
use crate::diff::Nest2dDiff;
use crate::schema::snapshot::{validate_linear, validate_snapshot, Nest2dLinearSnapshot, Nest2dRefusal, Nest2dSnapshot};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

/// 🎛️ One guarded Curve solver setting.
#[derive(Clone, Copy, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "kind", rename_all = "camelCase")]
pub enum LinearSettingEdit {
    Gap { expected: f64, replacement: f64 },
    Priority { expected: crate::schema::snapshot::Nest2dLinearPriority, replacement: crate::schema::snapshot::Nest2dLinearPriority },
}

/// 🎛️ Updates one Curve solver setting without carrying its inventory.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct SetLinearSettings { pub edit: LinearSettingEdit }

impl SetLinearSettings {
    fn conflict() -> Nest2dRefusal { Nest2dRefusal::new("mutation.conflict", "Curve setting changed", "Kurveneinstellung wurde geändert", "rules.linear") }
    fn apply_to(&self, plan: &mut Nest2dLinearSnapshot) -> Result<(), Nest2dRefusal> {
        match self.edit {
            LinearSettingEdit::Gap { expected, replacement } if plan.gap == expected && expected != replacement => plan.gap = replacement,
            LinearSettingEdit::Priority { expected, replacement } if plan.priority == expected && expected != replacement => plan.priority = replacement,
            _ => return Err(Self::conflict()),
        }
        Ok(())
    }
    fn inverse_leaf(&self) -> Self {
        Self { edit: match self.edit {
            LinearSettingEdit::Gap { expected, replacement } => LinearSettingEdit::Gap { expected: replacement, replacement: expected },
            LinearSettingEdit::Priority { expected, replacement } => LinearSettingEdit::Priority { expected: replacement, replacement: expected },
        } }
    }
    /// 📍️ Projects a pending guarded setting against the current authored plan.
    pub fn plan_after(&self, current: &Nest2dLinearSnapshot) -> Option<Nest2dLinearSnapshot> {
        let mut next = current.clone(); self.apply_to(&mut next).ok()?; validate_linear(&next).ok()?; Some(next)
    }
    /// 🔮️ Validates the setting and both Store footprints before applying it.
    pub fn successor<Op>(&self, base: &Nest2dSnapshot) -> Result<Nest2dSnapshot, Nest2dRefusal>
    where Op: protocol::Mutation<Nest2dSnapshot, Diff = Nest2dDiff> + protocol::OpBinary + From<SetLinearSettings> {
        let mut next = base.clone(); self.apply_to(next.rules.linear.as_mut().ok_or_else(Self::conflict)?)?; validate_snapshot(&next)?;
        let operations: Vec<Op> = vec![self.clone().into(), self.inverse_leaf().into()];
        semio_os_store_one_item::ArtifactStoreOneItemFootprint::for_gesture_iter::<Nest2dSnapshot, Op>(operations.iter())
            .map_err(|error| Nest2dRefusal::new("mutation.limit", format!("Curve setting cannot be recorded: {error}"), format!("Kurveneinstellung kann nicht gespeichert werden: {error}"), "rules.linear"))?;
        Ok(next)
    }
}
impl<Op> MutationKind<Nest2dSnapshot, Op> for SetLinearSettings
where Op: protocol::Mutation<Nest2dSnapshot, Diff = Nest2dDiff> + protocol::OpBinary + From<SetLinearSettings> {
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "set", entity: "Curve setting", kind: "set-linear-settings", record: "SetLinearSettings" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native("Set Curve setting", "Kurveneinstellung setzen") }
    fn target(&self) -> Vec<String> { vec!["rules".into(), "linear".into()] }
}
impl<Op> protocol::ColdMutationKind<Nest2dSnapshot, Op> for SetLinearSettings
where Op: protocol::ColdMutation<Nest2dSnapshot, ReferenceDiff = Nest2dDiff> + protocol::Mutation<Nest2dSnapshot, Diff = Nest2dDiff> + protocol::OpBinary + From<SetLinearSettings> {
    fn diff(&self, base: &Nest2dSnapshot) -> protocol::MutationOutcome<Nest2dDiff> { crate::schema::mutations::support::outcome(base, self.successor::<Op>(base)) }
    fn inverse(&self, base: &Nest2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        if self.successor::<Op>(base).is_err() { return Ok(Vec::new()); }
        Ok(vec![self.inverse_leaf().into()])
    }
}

