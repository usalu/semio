//! 🧪️ The hourly source issuer binds a paid original intent to its selected zone.
use super::*;
use semio_framework_job::{OriginalJobFixtureCaller, OperationId, Generation};
use semio_framework_value::retained_clone::RetainedCloneGrant;
use semio_s_artifact_norm_din16798_editor::hourly_source_issuer::HourlySourceWork;

#[test]
fn hourly_source_issuer_emits_only_the_selected_revision_bound_intent() {
    let law: serde_json::Value = serde_json::from_str(include_str!("hourly-source-issuer.json")).unwrap();
    let grant = RetainedCloneGrant { maximum_items: 100_000, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(101), Generation(1), grant, semio_framework_job::default_now_us, u64::MAX, 1 << 20);
    caller.retain_dispatch().unwrap();
    let revision = [law["revisionByte"].as_u64().unwrap() as u8; 32];
    let operation = semio_plugin::AppOperationContext { app_instance_id: 4, parent_document_id: "document".into(), operation_id: 101, generation: 1, canonical_base_revision: revision, retained: grant, authoring_seed: String::new() };
    let document = Din16798Snapshot::default();
    let mut selected = semio_os_kernel::InteractionState::default();
    selected.selection.insert(semio_s_plugin_norm_app_surface::interaction_domain_id("din16798"), semio_os_kernel::DomainSelection { ids: vec![law["zone"].as_str().unwrap().into()], ..Default::default() });
    let publication = law["publicationRevision"].as_str().unwrap().parse().unwrap();
    let mut denied_work = HourlySourceWork::default();
    let denied = caller.turn(grant, |cx| cx.with_original_work_loan(1, u64::MAX, |cx| denied_work.advance(law["path"].as_str().unwrap(), publication, &operation, &document, &selected, cx))).unwrap();
    assert!(denied.is_none());
    assert_eq!(denied_work.position(), 0);
    let mut expanded = document.clone();
    let mut other = expanded.zones[0].clone();
    other.id = "another-zone".into();
    expanded.zones.push(other);
    let mut scan = HourlySourceWork::default();
    for index in 0..expanded.zones.len() {
        let result = caller.turn(grant, |cx| scan.advance(law["path"].as_str().unwrap(), publication, &operation, &expanded, &selected, cx)).unwrap();
        assert!(result.is_none());
        assert_eq!(scan.position(), index + 1);
    }
    let issued = caller.turn(grant, |cx| scan.advance(law["path"].as_str().unwrap(), publication, &operation, &expanded, &selected, cx)).unwrap();
    assert!(issued.is_some());
    drop(issued);
    let mut rebound = HourlySourceWork::default();
    assert!(caller.turn(grant, |cx| rebound.advance(law["path"].as_str().unwrap(), publication, &operation, &expanded, &selected, cx)).unwrap().is_none());
    let mut other_selection = semio_os_kernel::InteractionState::default();
    other_selection.selection.insert(semio_s_plugin_norm_app_surface::interaction_domain_id("din16798"), semio_os_kernel::DomainSelection { ids: vec!["another-zone".into()], ..Default::default() });
    assert!(caller.turn(grant, |cx| rebound.advance("zones[id=another-zone].hourlyComfort", publication, &operation, &expanded, &other_selection, cx)).is_err());
    let mut reowned = HourlySourceWork::default();
    assert!(caller.turn(grant, |cx| reowned.advance(law["path"].as_str().unwrap(), publication, &operation, &expanded, &selected, cx)).unwrap().is_none());
    let mut changed_operation = operation.clone();
    changed_operation.operation_id += 1;
    assert!(caller.turn(grant, |cx| reowned.advance(law["path"].as_str().unwrap(), publication, &changed_operation, &expanded, &selected, cx)).is_err());
    expanded.zones[1].id = law["zone"].as_str().unwrap().into();
    let mut duplicate = HourlySourceWork::default();
    for _ in 0..expanded.zones.len() {
        assert!(caller.turn(grant, |cx| duplicate.advance(law["path"].as_str().unwrap(), publication, &operation, &expanded, &selected, cx)).unwrap().is_none());
    }
    assert!(caller.turn(grant, |cx| duplicate.advance(law["path"].as_str().unwrap(), publication, &operation, &expanded, &selected, cx)).is_err());
    for row in law["cases"].as_array().unwrap() {
        let mut interaction = semio_os_kernel::InteractionState::default();
        interaction.selection.insert(semio_s_plugin_norm_app_surface::interaction_domain_id("din16798"), semio_os_kernel::DomainSelection { ids: vec![row["selection"].as_str().unwrap().into()], ..Default::default() });
        let mut work = HourlySourceWork::default();
        let mut actual = Ok(None);
        for _ in 0..document.zones.len() + 2 {
            actual = caller.turn(grant, |cx| work.advance(row["path"].as_str().unwrap(), row["revision"].as_str().unwrap().parse().unwrap(), &operation, &document, &interaction, cx));
            if !matches!(&actual, Ok(None)) { break; }
        }
        if row["accepted"] == true {
            let emit = actual.unwrap().expect("funded issue");
            let effect = &emit.effects[0];
            let issue = semio_plugin::original_media::issue::decode_picker_effect(effect).unwrap();
            assert_eq!(issue.loan().base_revision, &revision);
            assert_eq!(issue.loan().document_id, "document");
            let selector = semio_plugin::original_media::text_source_selector(issue.target(), semio_plugin::original_media::ORIGINAL_TEXT_DRAFT_ACTION).unwrap().unwrap();
            assert_eq!(selector.get("destinationDigest").and_then(semio_framework_value::DslValue::as_str), law["digest"].as_str());
            assert_eq!(selector.get("publicationRevision").and_then(semio_framework_value::DslValue::as_str), law["publicationRevision"].as_str());
            drop(emit);
        } else { assert!(actual.is_err(), "{}", row["name"]); }
    }
    caller.cancel().cancel_now();
    let mut cancelled = HourlySourceWork::default();
    assert!(caller.turn(grant, |cx| cancelled.advance(law["path"].as_str().unwrap(), publication, &operation, &document, &selected, cx)).unwrap().is_none());
    assert_eq!(cancelled.position(), 0);
    caller.retire(grant);
}

#[test]
fn hourly_source_action_accepts_only_bounded_metadata() {
    use semio_framework_value::DslValue;
    use semio_plugin::ArtifactEditor;
    let action = |revision: &str, extra: bool| {
        let mut rows = vec![("path".into(), DslValue::String("zones[id=zone-office].hourlyComfort".into())), ("publicationRevision".into(), DslValue::String(revision.into()))];
        if extra { rows.push(("valueJson".into(), DslValue::String("draft text".into()))); }
        Some(DslValue::Object(rows))
    };
    assert!(matches!(Din16798PlayApp::command_from_action("issueHourlySource", &mut action("42", false), &mut None), Ok(Din16798Command::IssueHourlySource(_))));
    assert!(Din16798PlayApp::command_from_action("issueHourlySource", &mut action("042", false), &mut None).is_err());
    assert!(Din16798PlayApp::command_from_action("issueHourlySource", &mut action("42", true), &mut None).is_err());
}
