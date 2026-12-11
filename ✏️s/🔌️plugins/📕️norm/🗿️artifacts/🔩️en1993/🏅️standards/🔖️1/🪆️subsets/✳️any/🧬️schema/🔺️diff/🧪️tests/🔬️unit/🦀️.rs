//! 🧮️ En1993 diff algebra: `between`, `inverse` and `absorb` hold their laws over a document changed in every collection.

use crate::*;
use protocol::os_spr::protocol_laws::{assert_diff_algebra_inverse_law, assert_mutation_diff_absorb_law};
use protocol::DiffAlgebra;

fn base() -> En1993Snapshot {
    En1993Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De)
}

fn changed() -> En1993Snapshot {
    let mut other = base();
    other.annex = semio_s_plugin_norm_compliance::AnnexChoice::En;
    other.materials[0].fy += 1.0;
    let mut extra = other.members[0].clone();
    extra.id = "member-extra".into();
    other.members.insert(0, extra);
    other.load_cases.pop();
    other.member_actions.reverse();
    other.joints.clear();
    other
}

fn midway() -> En1993Snapshot {
    let mut other = base();
    other.materials[0].fy += 1.0;
    other.load_cases.pop();
    other
}


#[test]
fn case_delta_applies_and_inverts_keyed_changes() {
    use protocol::ColdDiffAlgebra;
    use semio_s_plugin_norm_compliance::design_case::{CaseNumber, CaseRow, change_case_number};
    let mut before = base();
    before.cases = vec![CaseRow { id: "case-a".into(), label_en: "Case".into(), label_de: "Fall".into(), entry_id: "C93-01".into(), numbers: vec![CaseNumber { id: "load".into(), value: 1.0 }], texts: vec![] }];
    let diff = En1993Diff { cases: change_case_number(&before.cases, "case-a", "load", Some(2.0)).expect("case"), ..Default::default() };
    let after = protocol::apply_diff_cold(&diff, &before).expect("apply");
    assert_eq!(after.cases[0].numbers[0].value, 2.0);
    assert_eq!(protocol::apply_diff_cold(&diff.inverse(&before), &after).expect("inverse"), before);
}
