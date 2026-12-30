//! 0️⃣ The statements about zeros through the editor's edits: what states and withdraws them, what an edit keeps or drops, and that undo restores the value together with its statement.

use crate::*;
use semio_framework_value::DslValue;
use semio_s_artifact_norm_vdi3805_model::{conforming_valve_dataset, SheetAttributes, Vdi3805Snapshot};
use semio_s_plugin_norm_app_surface::NormEdit;
use semio_s_plugin_norm_compliance::StatedZero;

const AUTHORITY: &str = "catalog.products[id=VLV-50-001].configuration.attributes.authorityMin";
const POINTS: &str = "curves[id=curve-kvs].points";

fn set(path: &str, value: DslValue) -> NormEdit {
    NormEdit::SetField { path: path.into(), value }
}

fn state(entry: &str, reason: &str) -> NormEdit {
    set(&format!("{entry}.statedZero"), DslValue::String(reason.into()))
}

/// ✏️ Runs `edit` and checks that undoing its steps restores `document` exactly; the inverse steps run from last to first, as the shared mutation laws require.
fn edited(document: &Vdi3805Snapshot, edit: &NormEdit) -> Vdi3805Snapshot {
    let (mut after, mut undo) = (document.clone(), Vec::new());
    for step in resolve_edit(document, edit).unwrap_or_else(|refusal| panic!("{edit:?}: {refusal}")) {
        let back = inverse_vdi3805_mutation(&step, &after).expect("inverse");
        assert!(back.len() <= protocol::Mutation::inverse_rows(&step), "the leaf schema declares {} inverse row(s) and the inverse yields {}: a publication would be refused", protocol::Mutation::inverse_rows(&step), back.len());
        undo.push(back);
        after = apply_vdi3805_mutation(&after, &step).expect("applied").0;
    }
    let restored = undo.iter().flatten().rev().fold(after.clone(), |held, step| apply_vdi3805_mutation(&held, step).expect("undone").0);
    assert_eq!(&restored, document, "undo of {edit:?}");
    after
}

fn paths(document: &Vdi3805Snapshot) -> Vec<&str> {
    document.stated().iter().map(|statement| statement.path.as_str()).collect()
}

/// 🚰️ A valve with an authority limit of 0 and a dead band, both stated.
fn stated() -> (Vdi3805Snapshot, Vdi3805Snapshot) {
    let mut document = conforming_valve_dataset();
    let SheetAttributes::ValveHeating(attributes) = &mut document.catalog.products[0].configuration.attributes else { panic!("valve") };
    attributes.authority_min = 0.0;
    document.curves.get_mut("curve-kvs").expect("curve").points[1].y = 0.0;
    let one = edited(&document, &state(POINTS, "Test report 12"));
    let both = edited(&one, &state(AUTHORITY, "Data sheet 4711"));
    assert_eq!(paths(&both), [AUTHORITY, POINTS]);
    (document, both)
}

#[test]
fn a_statement_is_withdrawn_by_blank_text_null_or_its_row() {
    let (document, both) = stated();
    for withdrawal in [state(AUTHORITY, "  "), set(&format!("{AUTHORITY}.statedZero"), DslValue::Null), NormEdit::RemoveItem { path: "statedZeros".into(), index: 0 }] {
        let one = edited(&both, &withdrawal);
        assert_eq!(paths(&one), [POINTS]);
        assert_eq!(edited(&one, &NormEdit::RemoveItem { path: "statedZeros".into(), index: 0 }), document);
    }
}

#[test]
fn a_statement_stays_while_its_own_value_stays() {
    let (_, both) = stated();
    let upper = AUTHORITY.replace("authorityMin", "authorityMax");
    for kept in [set(&upper, DslValue::float(0.9)), set("curves[id=curve-kvs].xUnit.symbol", DslValue::String("mm".into())), set(&format!("{POINTS}[1].y"), DslValue::float(0.0)), set("catalog.products[id=VLV-50-001].identity.articleNumber", DslValue::String("ART-9".into()))] {
        assert_eq!(paths(&edited(&both, &kept)), [AUTHORITY, POINTS], "{kept:?}");
    }
    assert_eq!(paths(&edited(&both, &set(AUTHORITY, DslValue::float(0.3)))), [POINTS]);
    for changed in [set(&format!("{POINTS}[1].y"), DslValue::float(1.0)), NormEdit::InsertItem { path: POINTS.into(), index: 99, value: None }] {
        assert_eq!(paths(&edited(&both, &changed)), [AUTHORITY], "{changed:?}");
    }
    assert_eq!(paths(&edited(&both, &NormEdit::RemoveItem { path: "catalog.products".into(), index: 0 })), [POINTS]);
}

#[test]
fn a_renamed_row_takes_its_statement_along() {
    let (_, both) = stated();
    assert_eq!(paths(&edited(&both, &set("curves[id=curve-kvs].id", DslValue::String("curve-new".into())))), [AUTHORITY, "curves[id=curve-new].points"]);
    assert_eq!(paths(&edited(&both, &set("catalog.products[id=VLV-50-001].id", DslValue::String("V-NEW".into())))), ["catalog.products[id=V-NEW].configuration.attributes.authorityMin", POINTS]);
}

#[test]
fn a_refused_statement_says_why_in_both_languages() {
    let (document, _) = stated();
    let refused = |document: &Vdi3805Snapshot, edit: NormEdit| resolve_edit(document, &edit).expect_err("refused");
    for (edit, en, de) in [
        (state(AUTHORITY, " "), "needs a reason", "braucht eine Begründung"),
        (state(&AUTHORITY.replace("VLV-50-001", "gone"), "Data sheet"), "no such entry", "gibt es nicht"),
    ] {
        let refusal = refused(&document, edit);
        assert!(refusal.contains(en) && refusal.contains(de), "{refusal}");
    }
    assert!(refused(&conforming_valve_dataset(), state(AUTHORITY, "Data sheet")).contains("not 0"));
    assert!(resolve_edit(&document, &state(&AUTHORITY.replace("authorityMin", "dn"), "Data sheet")).is_err());
    assert!(can_set_field(&format!("{AUTHORITY}.statedZero")) && can_remove_item("statedZeros"));
}

#[test]
fn an_import_accepts_one_written_form_only() {
    let row = StatedZero { path: AUTHORITY.into(), reason: "Data sheet".into() };
    let refused = |rows: Option<Vec<StatedZero>>| Vdi3805Snapshot { stated_zeros: rows, ..conforming_valve_dataset() }.import_refusal().is_some();
    assert_eq!([None, Some(vec![row.clone()]), Some(Vec::new()), Some(vec![row.clone(), row])].map(refused), [false, false, true, true]);
}
