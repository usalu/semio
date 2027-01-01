//! 📏️ Guarded Curve edits and atomic replacement of broader linear plans.
use crate::diff::Nest2dDiff;
use crate::schema::snapshot::{validate_linear, validate_snapshot, Nest2dLinearSnapshot, Nest2dRefusal, Nest2dSnapshot};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};
use std::borrow::Cow;

/// 📏️ Replaces a linear plan or updates one unchanged vertex against the current plan.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct ChangeLinear {
    pub expected: Nest2dLinearSnapshot,
    pub replacement: Nest2dLinearSnapshot,
}

impl ChangeLinear {
    /// 📍️ Projects the edit against the current plan, preserving compatible changes to other vertices.
    pub fn plan_after<'a>(&'a self, current: &Nest2dLinearSnapshot) -> Option<Cow<'a, Nest2dLinearSnapshot>> {
        let expected = &self.expected;
        let replacement = &self.replacement;
        if current == expected { return Some(Cow::Borrowed(replacement)); }
        if expected.priority != replacement.priority || expected.gap != replacement.gap || expected.elements != replacement.elements
            || expected.curve.len() != replacement.curve.len() || current.curve.len() != expected.curve.len() { return None; }
        let mut changes = expected.curve.iter().zip(&replacement.curve).enumerate().filter(|(_, (before, after))| before != after);
        let (index, (before, after)) = changes.next()?;
        if changes.next().is_some() || current.curve[index] != *before { return None; }
        let mut next = current.clone();
        next.curve[index] = *after;
        validate_linear(&next).ok()?;
        Some(Cow::Owned(next))
    }
}

/// 🔮️ Applies the guard and preserves all other document fields.
pub fn successor(payload: &ChangeLinear, base: &Nest2dSnapshot) -> Result<Nest2dSnapshot, Nest2dRefusal> {
    let plan = base.rules.linear.as_ref().and_then(|current| payload.plan_after(current))
        .ok_or_else(|| Nest2dRefusal::new("mutation.conflict", "linear plan changed", "linearer Plan wurde geändert", "rules.linear"))?;
    let mut next = base.clone();
    next.rules.linear = Some(plan.into_owned());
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
        let Ok(next) = successor(self, base) else { return Ok(Vec::new()); };
        if next == *base { return Ok(Vec::new()); }
        Ok(vec![ChangeLinear { expected: next.rules.linear.unwrap(), replacement: base.rules.linear.clone().unwrap() }.into()])
    }
}
