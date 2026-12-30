//! 0️⃣ The statements about zeros through the editor's edits: what states and withdraws them, what an edit keeps or drops, and that undo restores the value together with its statement.

use crate::mutation_bridge::{apply_din18599_mutation, inverse_din18599_mutation};
use crate::*;
use semio_framework_value::{DslValue, ToValue};
use semio_s_artifact_norm_din18599_model::{subjects, BuildingCategory, Din18599Snapshot, StatedZero, WireLimits};
use semio_s_plugin_norm_app_surface::NormEdit;

const STORAGE: &str = "dhw.storageLossKwhA";
const PERSONS: &str = "zones[id=zone-store].occupants";
const LIGHTING: &str = "zones[id=zone-store].lightingPowerWM2";

fn set(path: &str, value: DslValue) -> NormEdit {
    NormEdit::SetField { path: path.into(), value }
}

fn state(entry: &str, reason: &str) -> NormEdit {
    set(&format!("{entry}.statedZero"), DslValue::String(reason.into()))
}

/// ✏️ Runs `edit` and checks that undoing all its steps from last to first, as the store does, restores `document` exactly.
fn edited(document: &Din18599Snapshot, edit: &NormEdit) -> Din18599Snapshot {
    let (mut after, mut undo) = (document.clone(), Vec::new());
    for step in resolve_edit(document, edit).unwrap_or_else(|refusal| panic!("{edit:?}: {refusal}")) {
        let back = inverse_din18599_mutation(&step, &after).expect("inverse");
        assert!(back.len() <= protocol::Mutation::inverse_rows(&step), "the leaf schema declares {} inverse row(s) and the inverse yields {}: a publication would be refused", protocol::Mutation::inverse_rows(&step), back.len());
        undo.push(back);
        after = apply_din18599_mutation(&after, &step).expect("applied").0;
    }
    let restored = undo.iter().flatten().rev().fold(after.clone(), |held, step| apply_din18599_mutation(&held, step).expect("undone").0);
    assert_eq!(&restored, document, "undo of {edit:?}");
    after
}

fn paths(document: &Din18599Snapshot) -> Vec<&str> {
    document.stated().iter().map(|statement| statement.path.as_str()).collect()
}

/// 🏢️ An office without a storage tank and with an unlit store nobody works in, without and with the three statements.
fn stated() -> (Din18599Snapshot, Din18599Snapshot) {
    let mut document = subjects::cooled_office_building();
    document.dhw.storage_loss_kwh_a = 0.0;
    let mut store = document.zones[0].clone();
    (store.id, store.occupants, store.lighting_power_w_m2) = ("zone-store".into(), 0, 0.0);
    document.zones.push(store);
    let all = [LIGHTING, STORAGE, PERSONS].into_iter().fold(document.clone(), |held, entry| edited(&held, &state(entry, "Plan H-3")));
    assert_eq!(paths(&all), [STORAGE, LIGHTING, PERSONS]);
    (document, all)
}

#[test]
fn a_statement_is_withdrawn_by_blank_text_null_or_its_row() {
    let (_, all) = stated();
    for withdrawal in [state(STORAGE, "  "), set(&format!("{STORAGE}.statedZero"), DslValue::Null), NormEdit::RemoveItem { path: "statedZeros".into(), index: 0 }] {
        assert_eq!(paths(&edited(&all, &withdrawal)), [LIGHTING, PERSONS], "{withdrawal:?}");
    }
}

#[test]
fn a_statement_stays_while_its_own_value_stays() {
    let (document, all) = stated();
    let heater = |storage: f64| semio_s_artifact_norm_din18599_model::DhwSystem { storage_loss_kwh_a: storage, energy_carrier: "electricity".into(), ..document.dhw.clone() }.to_value();
    for kept in [set("dhw", heater(0.0)), set("buildingCategory", BuildingCategory::Residential.to_value()), set("zones[id=zone-store].labelEn", DslValue::String("Archive".into())), NormEdit::InsertItem { path: "zones".into(), index: 0, value: None }] {
        assert_eq!(paths(&edited(&all, &kept)), [STORAGE, LIGHTING, PERSONS], "{kept:?}");
    }
    assert_eq!(paths(&edited(&all, &set("dhw", heater(120.0)))), [LIGHTING, PERSONS]);
    assert_eq!(paths(&edited(&all, &set(LIGHTING, DslValue::float(4.0)))), [STORAGE, PERSONS]);
    assert_eq!(paths(&edited(&all, &set(PERSONS, 3u32.to_value()))), [STORAGE, LIGHTING]);
    assert_eq!(paths(&edited(&all, &NormEdit::RemoveItem { path: "zones[id=zone-store]".into(), index: 0 })), [STORAGE]);
}

/// 🏚️ Deleting a zone takes its components and statements with it and nothing else; `edited` proves that undo returns every row to its place.
#[test]
fn a_removed_zone_takes_only_its_own_rows_and_returns_with_them() {
    let (_, mut all) = stated();
    let store = all.zones.pop().expect("store");
    all.zones.insert(0, store);
    all.elements.iter_mut().step_by(2).for_each(|element| element.zone_id = "zone-store".into());
    assert!(all.elements.len() > 2);
    let mut expected = all.clone();
    expected.zones.remove(0);
    expected.elements.retain(|element| element.zone_id != "zone-store");
    expected.stated_zeros = Some(vec![StatedZero { path: STORAGE.into(), reason: "Plan H-3".into() }]);
    assert_eq!(edited(&all, &NormEdit::RemoveItem { path: "zones[id=zone-store]".into(), index: 0 }), expected);
}

/// ↩️ Where one edit withdraws two statements, its inverse sums up to the negative of its diff.
#[semio_framework_async_macros::async_test]
async fn two_withdrawn_statements_return_in_their_order() {
    const DISTRIBUTION: &str = "dhw.distributionLossKwhA";
    let (_, mut all) = stated();
    all.dhw.distribution_loss_kwh_a = 0.0;
    let all = edited(&all, &state(DISTRIBUTION, "Heater at the tap"));
    let lossy = semio_s_artifact_norm_din18599_model::DhwSystem { storage_loss_kwh_a: 120.0, distribution_loss_kwh_a: 80.0, ..all.dhw.clone() };
    for (edit, left) in [(NormEdit::RemoveItem { path: "zones[id=zone-store]".into(), index: 0 }, [DISTRIBUTION, STORAGE]), (set("dhw", lossy.to_value()), [LIGHTING, PERSONS])] {
        assert_eq!(paths(&edited(&all, &edit)), left, "{edit:?}");
        let steps = resolve_edit(&all, &edit).expect("resolved");
        assert_eq!(steps.len(), 1, "{edit:?}");
        semio_os_kernel::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&steps[0], &all).await;
    }
}

#[test]
fn a_refused_statement_says_why_in_both_languages() {
    let (document, _) = stated();
    for (edit, en, de) in [
        (state(STORAGE, " "), "needs a reason", "braucht eine Begründung"),
        (state("zones[id=gone].occupants", "Plan"), "no such entry", "gibt es nicht"),
        (state("dhw.distributionLossKwhA", "Plan"), "not 0", "nicht 0"),
    ] {
        let refusal = resolve_edit(&document, &edit).expect_err("refused");
        assert!(refusal.contains(en) && refusal.contains(de), "{refusal}");
    }
    assert!(resolve_edit(&document, &state("ventilation.fanPowerW", "Plan")).is_err());
    assert!(can_set_field(&format!("{PERSONS}.statedZero")) && !can_set_field("ventilation.fanPowerW.statedZero") && can_remove_item("statedZeros") && can_remove_item("zones"));
}

#[test]
fn an_import_accepts_one_written_form_only() {
    let row = |path: &str| StatedZero { path: path.into(), reason: "Plan H-3".into() };
    let refused = |rows: Option<Vec<StatedZero>>| Din18599Snapshot { stated_zeros: rows, ..subjects::cooled_office_building() }.admit_limits().is_err();
    let forms = [None, Some(vec![row(STORAGE), row(PERSONS)]), Some(Vec::new()), Some(vec![row(PERSONS), row(STORAGE)]), Some(vec![row(STORAGE), row(STORAGE)])];
    assert_eq!(forms.map(refused), [false, false, true, true, true]);
}
