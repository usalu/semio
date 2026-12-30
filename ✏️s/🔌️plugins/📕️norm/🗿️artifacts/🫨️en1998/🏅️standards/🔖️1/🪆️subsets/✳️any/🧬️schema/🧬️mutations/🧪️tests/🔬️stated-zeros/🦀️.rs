//! 0️⃣ The statements about zeros through the editor's edits: what states and withdraws them, what an edit keeps or drops, and that undo restores the value together with its statement.

use crate::*;
use semio_framework_value::DslValue;
use semio_s_artifact_norm_en1998_model::{En1998Snapshot, StatedZero};
use semio_s_plugin_norm_app_surface::NormEdit;

fn set(path: &str, value: DslValue) -> NormEdit {
    NormEdit::SetField { path: path.into(), value }
}

fn state(entry: &str, reason: &str) -> NormEdit {
    set(&format!("{entry}.statedZero"), DslValue::String(reason.into()))
}

/// ✏️ Runs `edit` and checks that undoing its steps restores `document` exactly.
fn edited(document: &En1998Snapshot, edit: &NormEdit) -> En1998Snapshot {
    let (mut after, mut undo) = (document.clone(), Vec::new());
    for step in resolve_edit(document, edit).unwrap_or_else(|refusal| panic!("{edit:?}: {refusal}")) {
        let back = inverse_en1998_mutation(&step, &after).expect("inverse");
        assert!(back.len() <= protocol::Mutation::inverse_rows(&step), "the leaf schema declares {} inverse row(s) and the inverse yields {}: a publication would be refused", protocol::Mutation::inverse_rows(&step), back.len());
        undo.push(back);
        after = apply_en1998_mutation(&after, &step).expect("applied").0;
    }
    let restored = undo.iter().flatten().rev().fold(after.clone(), |held, step| apply_en1998_mutation(&held, step).expect("undone").0);
    assert_eq!(&restored, document, "undo of {edit:?}");
    after
}

fn paths(document: &En1998Snapshot) -> Vec<&str> {
    document.stated().iter().map(|statement| statement.path.as_str()).collect()
}

/// 🌍️ The office without a seismic action, once without a statement and once with both accelerations stated.
fn stated() -> (En1998Snapshot, En1998Snapshot) {
    let document = En1998Snapshot { stated_zeros: None, ..En1998Snapshot::low_seismicity() };
    let both = edited(&edited(&document, &state("site.sApR", "Seismic zone map")), &state("site.aGr", "National zone map"));
    assert_eq!(paths(&both), ["site.aGr", "site.sApR"]);
    (document, both)
}

#[test]
fn a_statement_is_withdrawn_by_blank_text_null_or_its_row() {
    let (document, both) = stated();
    for withdrawal in [state("site.aGr", "  "), set("site.aGr.statedZero", DslValue::Null), NormEdit::RemoveItem { path: "statedZeros".into(), index: 0 }] {
        let one = edited(&both, &withdrawal);
        assert_eq!(paths(&one), ["site.sApR"]);
        assert_eq!(edited(&one, &NormEdit::RemoveItem { path: "statedZeros".into(), index: 0 }), document);
    }
}

#[test]
fn a_statement_stays_while_its_own_value_stays() {
    let (_, both) = stated();
    for kept in [set("site.vS30MS", DslValue::float(400.0)), set("annex", DslValue::String("En".into()))] {
        assert_eq!(paths(&edited(&both, &kept)), ["site.aGr", "site.sApR"], "{kept:?}");
    }
    assert_eq!(paths(&edited(&both, &set("site.sApR", DslValue::float(1.2)))), ["site.aGr"]);
    assert_eq!(paths(&edited(&both, &set("site.aGr", DslValue::float(0.6)))), ["site.sApR"]);
}

#[test]
fn a_refused_statement_says_why_in_both_languages() {
    let (document, _) = stated();
    let refusal = resolve_edit(&document, &state("site.sApR", " ")).expect_err("refused");
    assert!(refusal.contains("needs a reason") && refusal.contains("braucht eine Begründung"), "{refusal}");
    assert!(resolve_edit(&En1998Snapshot::compliant_de_office(), &state("site.sApR", "Map")).expect_err("refused").contains("not 0"));
    assert!(resolve_edit(&document, &state("site.nSpt", "Map")).is_err());
    assert!(can_set_field("site.sApR.statedZero") && can_set_field("site.aGr.statedZero") && !can_set_field("site.nSpt.statedZero") && can_remove_item("statedZeros"));
}

#[test]
fn an_import_accepts_one_written_form_only() {
    let row = |path: &str| StatedZero { path: path.into(), reason: "Map".into() };
    let refused = |rows: Option<Vec<StatedZero>>| En1998Snapshot { stated_zeros: rows, ..En1998Snapshot::low_seismicity() }.import_refusal().is_some();
    assert_eq!([None, Some(vec![row("site.aGr"), row("site.sApR")]), Some(Vec::new()), Some(vec![row("site.sApR"), row("site.sApR")]), Some(vec![row("site.sApR"), row("site.aGr")])].map(refused), [false, false, true, true, true]);
}
