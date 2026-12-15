//! 🔺️ Sparse diff builder for `ChangeRule` — one id-keyed patch of the rule's `relation` and `allowed`, only where they differ.

use crate::diff::{Wfc3dDiff, Wfc3dOptionalText, Wfc3dRulePatch, Wfc3dRulesDelta, Wfc3dRulesModification};
use crate::schema::snapshot::Wfc3dSnapshot;

pub fn diff(payload: &super::ChangeRule, base: &Wfc3dSnapshot) -> protocol::MutationOutcome<Wfc3dDiff> {
    let Some(rule) = base.rules.iter().find(|rule| rule.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Rule \"{}\" does not exist.", payload.id), [payload.id.clone()]);
    };
    if rule.relation == payload.relation && rule.allowed == payload.allowed {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Rule \"{}\" already states that.", payload.id));
    }
    let patch = Wfc3dRulePatch {
        allowed: (rule.allowed != payload.allowed).then_some(payload.allowed),
        relation: (rule.relation != payload.relation).then(|| Wfc3dOptionalText { value: payload.relation.clone() }),
        ..Default::default()
    };
    protocol::MutationOutcome::new(Wfc3dDiff { rules: Wfc3dRulesDelta { modified: vec![Wfc3dRulesModification { id: rule.id.clone(), patch }], ..Default::default() }, ..Default::default() })
}
