//! 🧪 Full-year evidence through the mounted DIN Store and its registered one-item factory.
use super::*;
use semio_os_kernel::OpBinary;

fn hourly_value(reference: &str) -> String {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧬️schema/🧬️mutations/🧪️tests/🧫️hourly-comfort/🔣️.json")).unwrap();
    let mut evidence = fixture["evidence"].clone();
    let hours = fixture["cases"].as_array().unwrap().iter().find(|row| row["id"] == "complete").unwrap()["hours"].as_u64().unwrap() as usize;
    evidence["referencePoint"] = reference.into();
    evidence["samples"] = serde_json::Value::Array(vec![fixture["sample"].clone(); hours]);
    serde_json::to_string(&evidence).unwrap()
}

fn command(reference: &str) -> Din16798Command {
    Din16798Command::SetField(set_field::SetField { path: "zones[id=zone-office].hourlyComfort".into(), value_json: hourly_value(reference) })
}

#[semio_framework_async_macros::async_test]
async fn full_year_mounted_store_replaces_and_undoes_exact_selected_zone() {
    let first = command("centre");
    let wire = first.encode_op().expect("full-year command wire");
    let page = semio_framework::kernel::COMMAND_PAGE_MAXIMUM_BYTES;
    assert!(wire.len() > page);
    assert!(wire.len() <= semio_os_kernel::os_store::one_item::ARTIFACT_STORE_ONE_ITEM_MAXIMUM_BYTES);
    eprintln!("full-year command: {} bytes, {} command pages of {} bytes", wire.len(), wire.len().div_ceil(page), page);

    let mut app = context::app_with_registry().await;
    let before = app.snapshot().expect("mounted base");
    let candidate = semio_s_plugin_norm_app_surface::dispatch_set_field(&before, "zones[id=zone-office].hourlyComfort", &hourly_value("centre"), semio_s_artifact_norm_din16798_mutations::resolve_edit).expect("hourly mutation").artifact_mutations;
    assert_eq!(candidate.len(), 1);
    let factory = <Din16798PlayApp as semio_plugin::ArtifactEditor>::build_artifact_store_one_item_preparation_factory().expect("DIN Store factory");
    let footprint = factory.preflight(&candidate[0], semio_os_kernel::os_store::store_schema::HistoryLane::Document).expect("Store preflight");
    assert!(footprint.is_admissible());
    assert_eq!(footprint.retained_bytes, semio_os_kernel::os_store::one_item::ARTIFACT_STORE_ONE_ITEM_MAXIMUM_BYTES);
    eprintln!("DIN Store preflight: {} rows, {} declared bytes", footprint.work_items, footprint.retained_bytes);
    drop(candidate);
    drop(factory);
    context::dispatch(&mut app, first).await;
    let posted = app.snapshot().expect("mounted first post");
    let zone = posted.zones.iter().find(|zone| zone.id == "zone-office").expect("selected zone");
    let evidence = zone.hourly_comfort.as_ref().expect("published hourly evidence");
    let expected_evidence: semio_s_artifact_norm_din16798_model::HourlyComfortEvidence = serde_json::from_str(&hourly_value("centre")).unwrap();
    assert_eq!(evidence, &expected_evidence);
    assert_eq!(evidence.samples.len(), 8760);
    let mut expected = before.clone();
    expected.zones.iter_mut().find(|zone| zone.id == "zone-office").unwrap().hourly_comfort = Some(expected_evidence);
    assert_eq!(posted, expected, "only the selected zone's evidence changed");
    semio_plugin::artifact_app_laws::settle_history_verb(&mut app.0, "undo", semio_plugin::artifact_app_laws::meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
    assert_eq!(app.snapshot().expect("first inverse"), before);
    semio_plugin::artifact_app_laws::settle_history_verb(&mut app.0, "redo", semio_plugin::artifact_app_laws::meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
    assert_eq!(app.snapshot().expect("first redo"), posted);
    context::dispatch(&mut app, command("window")).await;
    let replaced = app.snapshot().expect("mounted replacement");
    let changed = replaced.zones.iter().find(|zone| zone.id == "zone-office").unwrap().hourly_comfort.as_ref().unwrap();
    let replacement: semio_s_artifact_norm_din16798_model::HourlyComfortEvidence = serde_json::from_str(&hourly_value("window")).unwrap();
    assert_eq!(changed, &replacement);
    assert_eq!(changed.samples, evidence.samples);
    let mut expected = posted.clone();
    expected.zones.iter_mut().find(|zone| zone.id == "zone-office").unwrap().hourly_comfort = Some(replacement);
    assert_eq!(replaced, expected, "replacement leaves every other field unchanged");
    semio_plugin::artifact_app_laws::settle_history_verb(&mut app.0, "undo", semio_plugin::artifact_app_laws::meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
    assert_eq!(app.snapshot().expect("replacement inverse"), posted);
    context::close(&mut app);
}
