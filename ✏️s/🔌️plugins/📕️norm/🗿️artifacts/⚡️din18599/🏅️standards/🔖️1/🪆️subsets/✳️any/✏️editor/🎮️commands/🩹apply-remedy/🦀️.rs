//! 📜️ Norm command — `apply-remedy`.

use semio_s_artifact_norm_din18599_mutations::Din18599Mutation;
use semio_s_artifact_norm_din18599_model::Din18599Snapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, NoConfig, NoConfigMutation};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️Payload
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "apply-remedy")]
pub struct ApplyRemedy {
    pub check_id: String,
    pub remedy_index: u32,
}
//#endregion 🔖️Payload

//#region 🔖️Handler
pub fn handle(payload: &ApplyRemedy, doc: &ArtifactView<'_, Din18599Snapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<Din18599Mutation, NoConfigMutation>, Fault> {
    semio_s_plugin_norm_app_surface::dispatch_apply_remedy::<crate::DinV18599Family, _>(doc.snapshot, &payload.check_id, payload.remedy_index as usize, |document, edit| {
        let mapped = snapshot_remedy_edit(document, edit)?;
        semio_s_artifact_norm_din18599_mutations::resolve_edit(document, &mapped)
    })
}
pub(crate) fn snapshot_remedy_value(path: &str, value: f64) -> Option<f64> {
    match path {
        "dhw.storageLossKwhA" | "dhw.distributionLossKwhA" => Some(semio_s_plugin_norm_compliance::UnitId::KilowattHour.from_si(value)),
        "dhw.specificDemandKwhPersonA" => Some(semio_s_plugin_norm_compliance::UnitId::KilowattHourPerPersonYear.from_si(value)),
        _ => None,
    }
}

fn snapshot_remedy_edit(document: &Din18599Snapshot, edit: &semio_s_plugin_norm_app_surface::NormEdit) -> Result<semio_s_plugin_norm_app_surface::NormEdit, String> {
    use semio_framework_value::{FromValue, ToValue};
    use semio_s_plugin_norm_app_surface::{set_value_at_path, NormEdit};
    if let NormEdit::SetField { path, value } = edit {
        if matches!(path.as_str(), "dhw.storageLossKwhA" | "dhw.distributionLossKwhA" | "dhw.specificDemandKwhPersonA") {
            let si = f64::from_value(value.clone()).map_err(|error| format!("{error:?}"))?;
            let mut dhw = document.dhw.to_value();
            set_value_at_path(&mut dhw, path.strip_prefix("dhw.").unwrap(), semio_framework_value::DslValue::float(snapshot_remedy_value(path, si).unwrap()))?;
            return Ok(NormEdit::SetField { path: "dhw".into(), value: dhw });
        }
    }
    Ok(edit.clone())
}
//#endregion 🔖️Handler

#[cfg(test)]
mod energy_remedy_tests {
    use super::*;

    #[test]
    fn energy_remedies_write_snapshot_units() {
        use semio_framework_value::FromValue;
        use semio_s_plugin_norm_compliance::NormFamily;
        use semio_s_plugin_norm_app_surface::{get_value_at_path, NormEdit};
        let doc = Din18599Snapshot::default();
        let cases: serde_json::Value = serde_json::from_str(include_str!("energy-remedy.json")).unwrap();
        for case in cases.as_array().unwrap() {
            let path = case["path"].as_str().unwrap();
            let si = case["si"].as_f64().unwrap();
            let expected = case["native"].as_f64().unwrap();
            let preview = crate::DinV18599Family::remedy_snapshot_value(path, si);
            let edit = NormEdit::SetField { path: path.into(), value: semio_framework_value::DslValue::float(si) };
            let NormEdit::SetField { path: mapped, value } = snapshot_remedy_edit(&doc, &edit).unwrap() else { panic!("expected set field") };
            assert_eq!(mapped, "dhw");
            let written = f64::from_value(get_value_at_path(&value, path.strip_prefix("dhw.").unwrap()).unwrap().clone()).unwrap();
            assert!((preview - expected).abs() < 1e-9);
            assert!((written - expected).abs() < 1e-9);
        }
        assert_eq!(snapshot_remedy_value("heating.generationEfficiency", 0.9), None);
    }
    #[test]
    fn energy_remedy_preview_and_apply_use_the_same_snapshot_units() {
        use semio_framework_value::{FromValue, DslValue};
        use semio_s_artifact_norm_din18599_model::{BuildingCategory, UseClass};
        use semio_s_plugin_norm_app_surface::{dispatch_live_command, get_value_at_path, LaneEvent, LiveCommand, LiveOutcome, NormEdit};
        use semio_s_plugin_norm_compliance::{NormFamily, QuantityKind};
        let mut doc = semio_s_artifact_norm_din18599_model::subjects::compliant_detached_house();
        doc.building_category = BuildingCategory::NonResidential;
        doc.use_class = UseClass::Office;
        doc.zones[0].occupants = 3;
        doc.dhw.specific_demand_kwh_person_a = 900.0;
        doc.dhw.storage_loss_kwh_a = 800.0;
        doc.dhw.distribution_loss_kwh_a = 400.0;
        let report = crate::DinV18599Family::evaluate(&doc);
        let check = report.checks.iter().find(|check| check.id == "din18599.8.dhw").unwrap();
        for path in ["dhw.specificDemandKwhPersonA", "dhw.storageLossKwhA", "dhw.distributionLossKwhA"] {
            let (index, remedy) = check.remedies.iter().enumerate().find(|(_, remedy)| remedy.target.path == path).expect("applicable energy remedy");
            let kind = if path == "dhw.specificDemandKwhPersonA" { QuantityKind::PowerPerPerson } else { QuantityKind::Energy };
            assert_eq!(remedy.required.kind, kind);
            let command = LiveCommand::PreviewRemedy { check_id: check.id.clone(), index, option: 0 };
            let outcome = dispatch_live_command::<crate::DinV18599Family, _>(&doc, &command, &|_| None, |_, _| Ok(Vec::new())).unwrap();
            let LiveOutcome::Lanes(events) = outcome else { panic!("expected preview") };
            let [LaneEvent::GhostPreviewed(ghost)] = events.as_slice() else { panic!("expected ghost") };
            let ghost_value = f64::from_value(ghost.writes[0].value.clone()).unwrap();
            let edit = NormEdit::SetField { path: path.into(), value: DslValue::float(remedy.required.value) };
            let NormEdit::SetField { path: target, value } = snapshot_remedy_edit(&doc, &edit).unwrap() else { panic!("expected edit") };
            assert_eq!(target, "dhw");
            let applied = f64::from_value(get_value_at_path(&value, path.strip_prefix("dhw.").unwrap()).unwrap().clone()).unwrap();
            assert!((ghost_value - applied).abs() < 1e-9, "{path}: {ghost_value} != {applied}");
        }
    }

}
