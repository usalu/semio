//! 🏛️ Actual domain classification and owned native host configuration projection.
use semio_plugin::ArtifactEditor;
use semio_plugin_host_configuration::{with_original_host_configuration,testkit::HeapWitness};
use semio_framework_value::DslValue;
use semio_framework_value_testing_allocator as _;


use semio_s_artifact_process_process3d_editor::{Process3dPlayApp, create_process3d_app};
use semio_s_artifact_process_process3d_config::{Process3dConfigMutation,Process3dConfigSetContributions};

#[test]
fn original_host_configuration_preserves_process_installable_config_lane() {
    let input=r#"[{"pluginId":"process-wood","topicContribution":{"topic":"process.machines","payload":{"appId":"process3d-play","moduleId":"wood","label":{"de":"Holz","en":"Wood"},"iconId":"beam","machinesJson":"[]"}}},{"pluginId":"foreign","topicContribution":{"topic":"other.topic","payload":{}}}]"#;
    let expected=r#"[{"pluginId":"process-wood","topicContribution":{"topic":"process.machines","payload":{"appId":"process3d-play","moduleId":"wood","label":{"de":"Holz","en":"Wood"},"iconId":"beam","machinesJson":"[]"}}}]"#;
    assert_ne!(expected,"[]");
    assert!(expected.len()<input.len());
    let declaration=Process3dPlayApp::original_host_configuration("setContributions").expect("declared original host source");
    with_original_host_configuration(declaration,Some(DslValue::object([("json".to_owned(),DslValue::String(input.to_owned()))])),|mutation|{
        assert_eq!(mutation,&Process3dConfigMutation::SetContributions(Process3dConfigSetContributions{json:expected.to_owned()}));
    });
    assert!(Process3dPlayApp::original_host_configuration("setCursor").is_none());
}

#[test]
fn the_registered_workshop_receiver_replaces_the_whole_scoped_catalog() {
    use semio_framework_value::serde_json::{self, json, Value};
    let law: Value = serde_json::from_str(include_str!("../../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🧩️contributions-push/workshop-wire.json")).unwrap();
    let command = law["command"].as_str().unwrap();
    let app = create_process3d_app();
    let metadata = app.commands.iter().find(|row| row.id == command).expect("the app publishes its paid catalog command");
    let entries_arg = metadata.args.first().expect("the declared entries argument");
    assert_eq!(Some(entries_arg.id.as_str()), law["entryArgument"].as_str());
    assert!(matches!(&entries_arg.schema, semio_framework::manifest::ArgSchema::Array { items, .. }
        if matches!(items.as_ref(), semio_framework::manifest::ArgSchema::Object { .. })));
    assert!(!metadata.in_palette);
    let declaration = Process3dPlayApp::original_host_configuration(command).expect("the registered command declares its original producer");
    let machine_count = law["machines"].as_array().unwrap().len();
    let base_module = law["baseModule"].as_str().unwrap();
    let mut entries = Vec::new();
    for (index, size) in law["machines"].as_array().unwrap().iter().enumerate() {
        let module = if index == 0 { base_module.to_owned() } else { format!("material-{index}") };
        let plugin = if index == 0 { law["pluginId"].as_str().unwrap() } else { module.as_str() };
        let machines_json = format!("[{}]", " ".repeat(size.as_u64().unwrap() as usize - 2));
        entries.push(json!({"pluginId":plugin,"topicContribution":{"topic":"process.machines","payload":{
            "appId":"process3d-play","moduleId":module,"label":{"de":"Werkstatt","en":"Workshop"},"iconId":"box","machinesJson":machines_json
        }}}));
    }
    for index in 0..law["toolCount"].as_u64().unwrap() {
        let tool = format!("tool-{index}");
        entries.push(json!({"pluginId":tool,"topicContribution":{"topic":"process.machines","payload":{
            "appId":"process3d-play","toolsJson":format!("[{}]", "ü".repeat(law["toolBytes"].as_u64().unwrap() as usize / 2))
        }}}));
    }
    assert_eq!(entries.len(), 91);
    with_original_host_configuration(declaration, Some(DslValue::from(&json!({"entries": entries}))), |mutation| {
        let Process3dConfigMutation::SetWorkshopCatalog(update) = mutation else { panic!("expected one catalog replacement") };
        assert_eq!(update.entries.len(), machine_count);
        for (index, unit) in update.entries.iter().enumerate() {
            assert!(unit.original_allocation_bytes() < law["backingLimit"].as_u64().unwrap() as usize);
            let projected: Value = serde_json::from_str(unit.as_str()).unwrap();
            let projected = projected.as_array().unwrap();
            assert_eq!(projected.len(), 1);
            let payload = &projected[0]["topicContribution"]["payload"];
            let expected = if index == 0 { base_module.to_owned() } else { format!("material-{index}") };
            assert_eq!(payload["moduleId"], expected);
            assert_eq!(payload["label"], json!({"de":"Werkstatt","en":"Workshop"}));
            assert_eq!(payload["machinesJson"].as_str().unwrap().len(), law["machines"][index].as_u64().unwrap() as usize);
        }
    });
    with_original_host_configuration(declaration, Some(DslValue::from(&json!({"entries": []}))), |mutation| {
        let Process3dConfigMutation::SetWorkshopCatalog(update) = mutation else { panic!("expected one empty catalog replacement") };
        assert!(update.entries.is_empty());
    });
}

#[test]
fn the_mounted_workshop_command_installs_and_clears_a_real_catalog() {
    use semio_framework_value::serde_json::{self, json, Value};
    use semio_plugin::app::TypedOperationResultLane;
    use semio_s_artifact_process_process3d_harness as context;
    use semio_s_artifact_process_process3d_kit::{PROCESS3D_WORKSHOP_CATALOG_COMMAND, installed_catalogs};
    use semio_s_artifact_process_process3d_model::snapshot::MachineCatalog;

    let public: Vec<Value> = serde_json::from_str(&context::demonstrator_contributions_pack()).unwrap();
    let entry = public.into_iter().find(|row| row["topicContribution"]["payload"]["machinesJson"].is_string()).expect("public workshop contributor");
    let module_id = entry["topicContribution"]["payload"]["moduleId"].as_str().unwrap().to_owned();
    let mut app = context::unseeded_app_with_registry();
    let result = context::install_host_configuration(&mut app, PROCESS3D_WORKSHOP_CATALOG_COMMAND, DslValue::from(&json!({"entries": [entry]})));
    assert!(result.lanes.contains(&TypedOperationResultLane::Config));
    let state = app.rendered_config();
    assert_eq!(state.workshop_catalog.len(), 1);
    let active = installed_catalogs(&state.workshop_catalog);
    let catalog = active.iter().find(|catalog| catalog.catalog_id() == module_id.as_str()).expect("installed workshop catalog");
    assert!(!catalog.machines().is_empty());
    let result = context::install_host_configuration(&mut app, PROCESS3D_WORKSHOP_CATALOG_COMMAND, DslValue::from(&json!({"entries": []})));
    assert!(result.lanes.contains(&TypedOperationResultLane::Config));
    assert!(app.rendered_config().workshop_catalog.is_empty());
}

#[test]
fn alternating_mounted_workshops_reuse_each_decoded_roster() {
    use semio_framework_value::serde_json::{self, json, Value};
    use semio_s_artifact_process_process3d_harness as context;
    use semio_s_artifact_process_process3d_kit::{installed_catalogs, PROCESS3D_WORKSHOP_CATALOG_COMMAND};
    use semio_s_artifact_process_process3d_model::snapshot::MachineCatalog;
    use std::sync::Arc;

    let public: Vec<Value> = serde_json::from_str(&context::demonstrator_contributions_pack()).unwrap();
    let mut entries = public.into_iter().filter(|row| row["topicContribution"]["payload"]["machinesJson"].is_string());
    let mut apps = [context::unseeded_app_with_registry(), context::unseeded_app_with_registry()];
    let catalogs = apps.each_mut().map(|app| {
        let entry = entries.next().expect("public workshop contributor");
        let module_id = entry["topicContribution"]["payload"]["moduleId"].as_str().unwrap().to_owned();
        context::install_host_configuration(app, PROCESS3D_WORKSHOP_CATALOG_COMMAND, DslValue::from(&json!({"entries": [entry]})));
        let catalogs = installed_catalogs(&app.rendered_config().workshop_catalog);
        assert_eq!(catalogs.len(), 1);
        assert_eq!(catalogs[0].catalog_id(), module_id);
        catalogs
    });
    assert_ne!(catalogs[0][0].catalog_id(), catalogs[1][0].catalog_id());
    for (app, expected) in apps.iter_mut().zip(&catalogs) {
        let current = installed_catalogs(&app.rendered_config().workshop_catalog);
        assert!(Arc::ptr_eq(&current, expected));
    }
}

#[test]
fn decoded_workshop_cache_keeps_no_configuration_lease() {
    use semio_framework_value::retirement::RetireOwned;
    use semio_s_artifact_process_process3d_kit::{installed_catalogs, SharedUtf8};

    let units = [SharedUtf8::from("[]")];
    let held = units[0].original_allocation_bytes();
    assert_eq!(units[0].lease_id(), units[0].clone().lease_id());
    assert_ne!(units[0].lease_id(), SharedUtf8::from("[]").lease_id());
    assert!(installed_catalogs(&units).is_empty());
    assert_eq!(units[0].retirement_cold_bytes(), Some(held));
}

#[test]
fn the_mounted_store_publishes_all_workshop_units_then_clears_them() {
    use semio_framework_value::serde_json::{self,json,Value};
    use semio_plugin::app::TypedOperationResultLane;
    use semio_s_artifact_process_process3d_harness as context;
    use semio_s_artifact_process_process3d_kit::{installed_catalogs,PROCESS3D_WORKSHOP_CATALOG_COMMAND};
    use semio_s_artifact_process_process3d_model::snapshot::MachineCatalog;
    let law:Value=serde_json::from_str(include_str!("../../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🧩️contributions-push/workshop-wire.json")).unwrap();
    let public:Vec<Value>=serde_json::from_str(&context::demonstrator_contributions_pack()).unwrap();
    let sample=public.iter().filter_map(|row|row["topicContribution"]["payload"]["machinesJson"].as_str())
        .flat_map(|text|serde_json::from_str::<Vec<Value>>(text).unwrap_or_default())
        .map(|machine|serde_json::to_string(&vec![machine]).unwrap()).min_by_key(String::len).expect("a real machine fixture");
    let mut entries=Vec::new();let mut expected_sizes=Vec::new();
    for (index,size) in law["machines"].as_array().unwrap().iter().enumerate(){
        let module=if index==0{law["baseModule"].as_str().unwrap().to_owned()}else{format!("material-{index}")};
        let bytes=(size.as_u64().unwrap() as usize).max(sample.len());expected_sizes.push(bytes);let machines_json=format!("{}{}",sample," ".repeat(bytes-sample.len()));
        entries.push(json!({"pluginId":format!("plugin-{index}"),"topicContribution":{"topic":"process.machines","payload":{
            "appId":"process3d-play","moduleId":module,"label":{"de":"Werkstatt","en":"Workshop"},"iconId":"box","machinesJson":machines_json
        }}}));
    }
    for index in 0..law["toolCount"].as_u64().unwrap(){
        entries.push(json!({"pluginId":format!("tool-{index}"),"topicContribution":{"topic":"process.machines","payload":{
            "appId":"process3d-play","toolsJson":format!("[{}]","ü".repeat(law["toolBytes"].as_u64().unwrap() as usize/2))
        }}}));
    }
    assert_eq!(entries.len(),91);
    let mut app=context::unseeded_app_with_registry();
    context::host_configuration_command(&mut app,PROCESS3D_WORKSHOP_CATALOG_COMMAND,DslValue::from(&json!({"entries":entries}))).expect("start the real host operation");
    let mut identity=semio_plugin::artifact_app_laws::fixture_identity();
    let (_,complete)=context::advance_host_publication_turn(&mut app,&mut identity,true);
    assert!(!complete);assert!(app.rendered_config().workshop_catalog.is_empty());
    let mut published=false;let mut completed=false;
    for _ in 0..semio_plugin::artifact_app_laws::OriginalFixtureCaller::maximum_turns(){
        let (receipt,done)=context::advance_host_publication_turn(&mut app,&mut identity,false);
        published|=receipt.lanes.contains(&TypedOperationResultLane::Config);
        let count=app.rendered_config().workshop_catalog.len();
        assert!(count==0||count==law["machines"].as_array().unwrap().len(),"partial catalog became visible");
        if done{completed=true;break}
    }
    assert!(completed&&published);
    let state=app.rendered_config();
    assert_eq!(state.workshop_catalog.len(),law["machines"].as_array().unwrap().len());
    for (index,unit) in state.workshop_catalog.iter().enumerate(){
        let rows:Value=serde_json::from_str(unit.as_str()).unwrap();
        assert_eq!(rows.as_array().unwrap().len(),1);
        assert_eq!(rows[0]["topicContribution"]["payload"]["machinesJson"].as_str().unwrap().len(),expected_sizes[index]);
    }
    let visible=installed_catalogs(&state.workshop_catalog);
    assert_eq!(visible.len(),law["machines"].as_array().unwrap().len());
    assert!(visible.iter().all(|catalog|!catalog.machines().is_empty()));
    assert_eq!(visible[0].catalog_id(),law["baseModule"].as_str().unwrap());
    let receipt=context::install_host_configuration(&mut app,PROCESS3D_WORKSHOP_CATALOG_COMMAND,DslValue::from(&json!({"entries":[]})));
    assert!(receipt.lanes.contains(&TypedOperationResultLane::Config));
    let cleared=app.rendered_config();assert!(cleared.workshop_catalog.is_empty());assert!(installed_catalogs(&cleared.workshop_catalog).is_empty());
}
