//! 📏️ Atomic compare-and-swap of the linear plan.
use crate::diff::Nest2dDiff;
use crate::schema::snapshot::{validate_snapshot, Nest2dLinearSnapshot, Nest2dRefusal, Nest2dSnapshot};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

/// 📏️ Replaces a linear plan only while it matches the expected plan.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct ChangeLinear {
    pub expected: Nest2dLinearSnapshot,
    pub replacement: Nest2dLinearSnapshot,
}

/// 🔮️ Applies the guard and preserves all other document fields.
pub fn successor(payload: &ChangeLinear, base: &Nest2dSnapshot) -> Result<Nest2dSnapshot, Nest2dRefusal> {
    if base.rules.linear.as_ref() != Some(&payload.expected) {
        return Err(Nest2dRefusal::new("mutation.conflict", "linear plan changed", "linearer Plan wurde geändert", "rules.linear"));
    }
    let mut next = base.clone();
    next.rules.linear = Some(payload.replacement.clone());
    validate_snapshot(&next)?;
    Ok(next)
}

impl<Op> MutationKind<Nest2dSnapshot, Op> for ChangeLinear
where Op: protocol::Mutation<Nest2dSnapshot, Diff = Nest2dDiff> + From<ChangeLinear> {
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "change", entity: "linear", kind: "change-linear", record: "ChangedLinear" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&"Change linear plan".to_string(), &"Linearen Plan ändern".to_string())
    }
    fn target(&self) -> Vec<String> { vec!["rules".into(), "linear".into()] }
}

impl<Op> protocol::ColdMutationKind<Nest2dSnapshot, Op> for ChangeLinear
where Op: protocol::ColdMutation<Nest2dSnapshot, ReferenceDiff = Nest2dDiff> + From<ChangeLinear> {
    fn diff(&self, base: &Nest2dSnapshot) -> protocol::MutationOutcome<Nest2dDiff> {
        crate::schema::mutations::support::outcome(base, successor(self, base))
    }
    fn inverse(&self, base: &Nest2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        if successor(self, base).map_or(true, |next| next == *base) { return Ok(Vec::new()); }
        Ok(vec![ChangeLinear { expected: self.replacement.clone(), replacement: self.expected.clone() }.into()])
    }
}
