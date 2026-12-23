use semio_os_flow::FlowHostGhostWidgets as _;
use semio_os_flow::FlowHostPorts as _;
use super::*;
use semio_framework_artifact_flow_flow::Widget;
use semio_framework_test_fixtures::{fixture_path, fixture_text};

#[test]
fn shared_mesh_selection_cases_emit_typed_absolute_inputs() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../🥽️edit-mesh-selection/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    for case in fixture["valid"].as_array().unwrap().iter().chain(fixture["analytic"].as_array().unwrap()) {
        let payload: EditMeshSelection = semio_framework_pack_json::from_json_str(&case["payload"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let ids: Vec<String> = serde_json::from_value(case["ids"].clone()).unwrap();
        assert_eq!(payload.granularity(), case["granularity"].as_str().unwrap());
        let inputs = inputs(&payload, &ids).unwrap().into_iter().map(|(channel, input)| {
            let value = match input { WidgetInputValue::Number(value) => serde_json::json!(value), WidgetInputValue::Text(value) => serde_json::json!(value), WidgetInputValue::Point(value) | WidgetInputValue::Vector(value) => serde_json::json!(value), _ => panic!("mesh edit input") };
            (channel.to_string(), value)
        }).collect::<serde_json::Map<_, _>>();
        assert_eq!(serde_json::Value::Object(inputs), case["inputs"], "{}", case["name"]);
        if case.get("name").and_then(|name| name.as_str()).is_some_and(|name| ["filletEdges", "chamferEdges", "shell","draft","defeature"].contains(&name)) { continue; }
        assert!(super::inputs(&payload, &ids.iter().map(|id| id.replace("#0.", "#1.")).collect::<Vec<_>>()).is_err());
    }
    let ids: Vec<String> = serde_json::from_value(fixture["valid"][0]["ids"].clone()).unwrap();
    for case in fixture["invalid"].as_array().unwrap() {
        let payload = semio_framework_pack_json::from_json_str::<EditMeshSelection>(&case["payload"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject);
        assert!(payload.map_or(true, |payload| inputs(&payload, &ids).is_err()), "{}", case["name"]);
    }
}

#[test]
fn selected_mesh_merge_applies_ordered_inputs_on_the_contributed_graph() {
    let descriptor = std::fs::read_to_string(fixture_path!("../../../../../../../../../../../../🌊️flow/🧩️extensions/📐️brep/🧩️component/🔣️.json")).unwrap();
    let descriptor: serde_json::Value = serde_json::from_str(&descriptor).unwrap();
    let manifest = descriptor["manifest"]["topicContributions"][0]["payload"]["manifestJson"].as_str().unwrap();
    semio_os_flow::install_flow_extension_manifest("brep", manifest).unwrap();

    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../🥽️edit-mesh-selection/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let case = fixture["valid"].as_array().unwrap().iter().find(|case| case["payload"]["mergeMode"] == "first").unwrap();
    let payload = semio_framework_pack_json::from_json_str(&case["payload"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let ids: Vec<String> = serde_json::from_value(case["ids"].clone()).unwrap();
    let mut snapshot = Generation3dSnapshot::default();
    let (initial, (merge, rows)) = with_host(&snapshot.host_snapshot, |host| {
        host.add_widget(r#"{"kind":"neuron","id":"extrude","neuronKind":"brep.mesh.box"}"#, 0.0, 0.0).unwrap();
        host.add_widget(r#"{"kind":"neuron","id":"analysis","neuronKind":"brep.mesh.analyze"}"#, 500.0, 0.0).unwrap();
        host.connect_ports("extrude", "meshOut", "analysis", "mesh").unwrap();
        (host.host_snapshot.clone(), edit_rows(&payload, &host.host_snapshot, &ids).unwrap())
    }).unwrap();
    std::mem::replace(&mut snapshot.host_snapshot, initial).retire_cold();
    let mut actual = semio_s_artifact_procedural_3d_model::snapshot::Generation3dSnapshotRead::new(snapshot);
    for row in rows {
        semio_s_artifact_procedural_3d_mutations::central_apply::apply_generation3d_mutation(&mut actual, &row).unwrap();
        row.retire_cold();
    }

    let Widget::Neuron { neuron_kind, params, preview, .. } = actual.host_snapshot.widgets.iter().find(|widget| semio_s_artifact_procedural_3d_model::widget_id(widget) == merge).unwrap() else { panic!("mesh merge widget") };
    assert_eq!(neuron_kind, "brep.mesh.mergeVertices");
    assert!(*preview);
    for channel in ["selection", "mode"] {
        let text = params.get(channel).and_then(|value| value.as_dictionary()).and_then(|value| value.get("value")).and_then(|value| value.as_atom()).and_then(|value| value.as_str());
        assert_eq!(text, case["inputs"][channel].as_str(), "{channel}");
    }
    assert!(actual.host_snapshot.synapses.iter().any(|wire| wire.from == "extrude" && wire.from_port == "meshOut" && wire.to == merge && wire.to_port == "mesh"));
    assert!(actual.host_snapshot.synapses.iter().any(|wire| wire.from == merge && wire.from_port == "meshOut" && wire.to == "analysis" && wire.to_port == "mesh"));
}

#[test]
fn selected_brep_edits_insert_one_scoped_branch_and_preserve_consumers() {

    for (id, descriptor) in [("brep", &*std::fs::read_to_string(fixture_path!("../../../../../../../../../../../../🌊️flow/🧩️extensions/📐️brep/🧩️component/🔣️.json")).expect("flow extension descriptor")), ("list", &*std::fs::read_to_string(fixture_path!("../../../../../../../../../../../../🌊️flow/🧩️extensions/📃️list/🧩️component/🔣️.json")).expect("flow extension descriptor"))] {
        let descriptor: serde_json::Value = serde_json::from_str(descriptor).unwrap();
        let manifest = descriptor["manifest"]["topicContributions"][0]["payload"]["manifestJson"].as_str().unwrap();
        semio_os_flow::install_flow_extension_manifest(id, manifest).unwrap();
    }
    let fixtures: serde_json::Value = serde_json::from_str(fixture_text!("../../../🥽️edit-mesh-selection/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    for case in fixtures["analyticGraph"].as_array().unwrap() {
        let snapshot = semio_framework_artifact_flow_flow::FlowHostSnapshot::default();
        let prepared = with_host(&snapshot, |host| {
            let source = case["source"].as_str().unwrap();
            host.add_widget(&serde_json::json!({"kind":"neuron","id":source,"neuronKind":case["kind"]}).to_string(),0.0,0.0).unwrap();
            host.add_widget("{\"kind\":\"neuron\",\"id\":\"consumer\",\"neuronKind\":\"brep.brep\"}",500.0,0.0).unwrap();
            let channel = case["channel"].as_str().unwrap();
            host.connect_ports(source, channel, "consumer", "brep").unwrap();
            let ids = vec![format!("{source}@{channel}#{}.{}.1~{}~9007199254740993~{}",case["index"],case["granularity"].as_str().unwrap(),"a".repeat(64),"b".repeat(64))];
            let payload=if let Some(payload)=case.get("payload"){semio_framework_pack_json::from_json_str(&payload.to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()}else{EditMeshSelection{operation:case["operation"].as_str().unwrap().into(),..Default::default()}};
            edit_rows(&payload, &host.host_snapshot, &ids).map(|(feature, rows)| (feature, rows, host.host_snapshot.clone()))
        }).unwrap();
        snapshot.retire_cold();
        let (feature, rows, initial) = prepared.unwrap();
            assert!(rows.iter().any(|row| format!("{row:?}").contains(if case["granularity"] == "edge" { "edgeLabels" } else { "faceLabels" })));
            assert!(rows.iter().any(|row| format!("{row:?}").contains("sourceHandle")));
            assert!(feature.contains(case["operation"].as_str().unwrap()));
            let mut before = Generation3dSnapshot::default();
            std::mem::replace(&mut before.host_snapshot, initial).retire_cold();
            let before = semio_s_artifact_procedural_3d_model::snapshot::Generation3dSnapshotRead::new(before);
            let mut actual = semio_s_artifact_procedural_3d_model::snapshot::Generation3dSnapshotRead::new((*before).clone());
            let mut inverses = Vec::new();
            for row in &rows {
                inverses.push(semio_s_artifact_procedural_3d_mutations::inverse_generation3d_mutation(&actual, row).unwrap());
                semio_s_artifact_procedural_3d_mutations::central_apply::apply_generation3d_mutation(&mut actual, row).unwrap();
            }
            let consumer = actual.host_snapshot.synapses.iter().find(|wire| wire.to == "consumer").unwrap();
            if case["collection"] == true {
                assert!(actual.host_snapshot.widgets.iter().any(|widget| matches!(widget, Widget::Neuron { id, neuron_kind, .. } if id == &consumer.from && neuron_kind == "list.set")));
            } else { assert_eq!(consumer.from, feature); }
            let selected = actual.host_snapshot.synapses.iter().find(|wire| wire.to == feature && wire.to_port == case["featureInput"].as_str().unwrap()).unwrap();
            assert_eq!(selected.from_port, case["selectedChannel"].as_str().unwrap());
            assert!(actual.host_snapshot.widgets.iter().any(|widget| matches!(widget, Widget::Neuron { id, neuron_kind, .. } if id == &selected.from && neuron_kind == "brep.brep")));
            assert!(actual.host_snapshot.synapses.iter().any(|wire| wire.from == selected.from && wire.from_port == "brepOut" && wire.to == feature && wire.to_port == "geometry"));
            let Widget::Neuron { params, .. } = actual.host_snapshot.widgets.iter().find(|widget| semio_s_artifact_procedural_3d_model::widget_id(widget) == selected.from).unwrap() else { panic!("source selector") };
            assert_eq!(params.get("sourceHandle").and_then(|value| value.as_dictionary()).and_then(|value| value.get("value")).and_then(|value| value.as_atom()).and_then(|value| value.as_str()),Some("a".repeat(64).as_str()));
            if case["collection"] == true {
                assert!(actual.host_snapshot.synapses.iter().any(|wire| wire.from == selected.from && wire.from_port == "sourceIndex" && wire.to == consumer.from && wire.to_port == "index"));
                assert!(actual.host_snapshot.synapses.iter().any(|wire| wire.from == case["source"].as_str().unwrap() && wire.from_port == case["channel"].as_str().unwrap() && wire.to == consumer.from && wire.to_port == "list"));
                assert!(actual.host_snapshot.synapses.iter().any(|wire| wire.from == feature && wire.to == consumer.from && wire.to_port == "value"));
            }
            assert!(!actual.host_snapshot.synapses.iter().any(|wire| wire.from == feature && wire.to == selected.from));
            let committed = semio_s_artifact_procedural_3d_model::snapshot::Generation3dSnapshotRead::new((*actual).clone());
            for inverse in inverses.iter().rev() { for row in inverse { semio_s_artifact_procedural_3d_mutations::central_apply::apply_generation3d_mutation(&mut actual, row).unwrap(); } }
            assert_eq!(actual, before);
            for row in &rows { semio_s_artifact_procedural_3d_mutations::central_apply::apply_generation3d_mutation(&mut actual, row).unwrap(); }
            assert_eq!(actual, committed);
            for inverse in inverses { for row in inverse { row.retire_cold(); } }
            for row in rows { row.retire_cold(); }
    }
}

#[test]
fn selected_brep_face_engagements_publish_localized_registered_actions(){
 let law:serde_json::Value=serde_json::from_str(fixture_text!("../../../🥽️edit-mesh-selection/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let selection=semio_s_artifact_procedural_3d_editor_selection::ComponentSelection{granularity:"face".into(),selected:serde_json::from_value(law["analytic"].as_array().unwrap().iter().find(|row|row["name"]=="draft").unwrap()["ids"].clone()).unwrap(),hovered:None};
 for(is_de,language)in[(false,"en"),(true,"de")]{let engagement=semio_s_artifact_procedural_3d_editor_selection::engagement(&selection,is_de);let projected:serde_json::Value=serde_json::from_str(&semio_framework_pack_json::to_json_string(&engagement)).unwrap();for row in law["analyticEngagement"].as_array().unwrap(){let id=format!("procedural.brep-{}",row["operation"].as_str().unwrap());let action=projected["possibleEngagements"].as_array().unwrap().iter().find(|action|action["id"]==id).unwrap();assert_eq!(action["label"],row[language]);for(key,value)in row["args"].as_object().unwrap(){assert_eq!(action["action"]["args"][key],*value);}}}
}
