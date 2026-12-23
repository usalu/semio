//! 🔺️ `change-expression` — one kind patch at the root plus the label allocator. Fatal `mutation.invariant` when the new
//! nodes reuse a label or reach past `nextLabel`.

use crate::standards::v1::subsets::any::schema::snapshot::{EquationNode, EquationNodeKind};
use crate::diff::{EquationExprDiff, EquationKindPatch};
use crate::{EquationDiff, EquationSnapshot};

//#region 🔖️Diff
fn distinct_below(kind: &EquationNodeKind, next_label: u64, seen: &mut std::collections::BTreeSet<u64>) -> bool {
    let mut visit = |node: &EquationNode| node.label.0 < next_label && seen.insert(node.label.0) && distinct_below(&node.kind, next_label, seen);
    match kind {
        EquationNodeKind::Add { terms } => terms.iter().all(&mut visit),
        EquationNodeKind::Mul { factors } => factors.iter().all(&mut visit),
        EquationNodeKind::Pow { base, exponent } => visit(base) && visit(exponent),
        EquationNodeKind::Integer { .. } | EquationNodeKind::Rational { .. } | EquationNodeKind::Symbol { .. } => true,
    }
}

pub fn diff(payload: &super::ChangeExpression, base: &EquationSnapshot) -> protocol::MutationOutcome<EquationDiff> {
    let root = &base.equation.expr;
    let mut seen = std::collections::BTreeSet::from([root.label.0]);
    if root.label.0 >= payload.next_label || !distinct_below(&payload.expression, payload.next_label, &mut seen) {
        return protocol::MutationOutcome::fatal("mutation.invariant", "Expression labels must be distinct and below the next label.", ["equation".to_string()]);
    }
    if root.kind == payload.expression && base.equation.next_label == payload.next_label {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "The expression is already the requested one.");
    }
    let patch = EquationKindPatch { label: root.label, kind: payload.expression.clone() };
    protocol::MutationOutcome::new(EquationDiff { equation: Some(EquationExprDiff { kinds: vec![patch], next_label: Some(payload.next_label) }), ..Default::default() })
}
//#endregion 🔖️Diff
