use super::*;
use protocol::ColdMutation;
use semio_framework_value::SharedUtf8;

fn units(value: &semio_framework_value::serde_json::Value) -> Vec<SharedUtf8> {
    value.as_array().unwrap().iter().map(|unit| SharedUtf8::from(unit.as_str().unwrap())).collect()
}
use semio_s_artifact_process_process3d_config::{Process3dConfigAddContributions, Process3dConfigSetIsolated, Process3dConfigSetWorkshopCatalog, PROCESS3D_WORKSHOP_CATALOG_MAX_UNIT_BYTES, PROCESS3D_WORKSHOP_CATALOG_MAX_BYTES};

#[test]
fn prepared_new_config_mutations_match_cold_semantics_and_inverse() {
    let rows: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let mut base = Process3dConfig::default();
        let mutation = match row["kind"].as_str().unwrap() {
            "isolate" => { base.isolated_piece = row["base"].as_str().map(str::to_owned); Process3dConfigMutation::SetIsolated(Process3dConfigSetIsolated { value: row["value"].as_str().map(str::to_owned) }) }
            "append" => {
                base.workshop_catalog = units(&row["base"]);
                Process3dConfigMutation::AddContributions(Process3dConfigAddContributions { json: row["value"].as_str().unwrap().to_owned() })
            }
            "replace" => {
                base.workshop_catalog = units(&row["base"]);
                Process3dConfigMutation::SetWorkshopCatalog(Process3dConfigSetWorkshopCatalog { entries: units(&row["value"]) })
            }
            _ => panic!("unknown config fixture"),
        };
        let (actual, inverse) = prepare_process3d_config(&base, &mutation).unwrap();
        let expected = protocol::apply_diff_cold(&mutation.diff(&base).into_parts().0, &base).unwrap();
        assert_eq!(actual, expected);
        assert_eq!(inverse, mutation.inverse(&base).unwrap());
        match row["kind"].as_str().unwrap() {
            "isolate" => assert_eq!(actual.isolated_piece.as_deref(), row["expected"].as_str()),
            "append" | "replace" => {
                assert_eq!(actual.workshop_catalog, units(&row["expected"]));
                if let Process3dConfigMutation::SetWorkshopCatalog(update) = &mutation {
                    assert!(actual.workshop_catalog.iter().zip(&update.entries).all(|(stored, source)| stored.same_allocation(source)));
                }
            }
            _ => unreachable!(),
        }
    }
}

#[test]
fn new_mutations_respect_their_retained_limits() {
    let tracked = Process3dConfig { isolated_piece: Some("ä".into()), ..Default::default() };
    let mut baseline = tracked.clone();
    baseline.isolated_piece = None;
    assert_eq!(process3d_config_retained_bytes(&tracked), process3d_config_retained_bytes(&baseline).map(|bytes| bytes + 2));
    let isolated = Process3dConfigMutation::SetIsolated(Process3dConfigSetIsolated { value: Some("x".repeat(PROCESS3D_RETAINED_RAW_BYTES + 1)) });
    assert!(admit_process3d_config_mutation(&isolated).is_err());
    let base = Process3dConfig { workshop_catalog: vec![SharedUtf8::from(format!("[{}]", "x".repeat(PROCESS3D_CONFIG_CONTRIBUTIONS_BYTES - 2)))], ..Default::default() };
    let append = Process3dConfigMutation::AddContributions(Process3dConfigAddContributions { json: "[1]".into() });
    assert!(prepare_process3d_config(&base, &append).is_err());
    let oversized = Process3dConfigMutation::SetWorkshopCatalog(Process3dConfigSetWorkshopCatalog {
        entries: vec![SharedUtf8::from("ä".repeat(PROCESS3D_WORKSHOP_CATALOG_MAX_UNIT_BYTES / 2 + 1))],
    });
    assert!(admit_process3d_config_mutation(&oversized).is_err());
    let mut expanded = String::with_capacity(PROCESS3D_WORKSHOP_CATALOG_MAX_UNIT_BYTES + 1);
    expanded.push_str("[1]");
    let oversized = Process3dConfigMutation::SetWorkshopCatalog(Process3dConfigSetWorkshopCatalog { entries: vec![expanded.into()] });
    assert!(admit_process3d_config_mutation(&oversized).is_err());
    let unit = SharedUtf8::from("x".repeat(PROCESS3D_WORKSHOP_CATALOG_MAX_UNIT_BYTES - 128));
    let oversized = Process3dConfigMutation::SetWorkshopCatalog(Process3dConfigSetWorkshopCatalog {
        entries: vec![unit; PROCESS3D_WORKSHOP_CATALOG_MAX_BYTES / PROCESS3D_WORKSHOP_CATALOG_MAX_UNIT_BYTES + 1],
    });
    assert!(admit_process3d_config_mutation(&oversized).is_err());
}

#[test]
fn empty_catalog_with_oversized_retained_index_is_refused(){
    let case:semio_framework_value::serde_json::Value=semio_framework_value::serde_json::from_str(include_str!("retained-capacity.json")).unwrap();
    let extra=case["capacityExcessSlots"].as_u64().unwrap() as usize;
    let entries=Vec::with_capacity(PROCESS3D_RETAINED_RAW_BYTES / std::mem::size_of::<SharedUtf8>() + extra);
    assert!(entries.is_empty());
    let mutation=Process3dConfigMutation::SetWorkshopCatalog(Process3dConfigSetWorkshopCatalog{entries});
    assert_eq!(case["expected"],"refuse");
    assert!(admit_process3d_config_mutation(&mutation).is_err());
}
