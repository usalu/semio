//! 🧪️ The extension mechanism over the language-neutral composition fixture; `🧪️tests/🧮️composition/🟦️.ts` is the second implementation.

use super::*;
use crate::artifact::{widget_display_meta, widget_io_ports, SynapseSpec, Widget};
use crate::catalogue::flow_neuron_kind_infos_ref;
use serde_json::{json, Value};

const FIXTURE: &str = include_str!("../🧫️fixtures/🔣️composition.json");
const LIFECYCLE: &str = include_str!("../🧫️fixtures/🔣️lifecycle.json");

fn fixture() -> Value {
    serde_json::from_str(FIXTURE).unwrap()
}

fn payload(contributions: &Value) -> String {
    Value::Array(contributions.as_array().unwrap().iter().map(|row| json!({ "pluginId": row["pluginId"], "topicContribution": { "topic": "flow.extension", "payload": { "manifestJson": row["manifest"].to_string() } } })).collect()).to_string()
}

fn sync(contributions: &Value) {
    drain_flow_extension_registry_retirements();
    sync_host_flow_extension_contributions(payload(contributions)).unwrap();
}

fn sorted(mut values: Vec<String>) -> Vec<String> {
    values.sort();
    values
}

fn texts(value: &Value) -> Vec<String> {
    value.as_array().unwrap().iter().map(|entry| entry.as_str().unwrap().to_owned()).collect()
}

fn diagnostic_row(extension: &str, plugin: &str, code: &str, member: &str, subject: &str, other: &str) -> String {
    let subject = if code == "unreadable" { "" } else { subject };
    [extension, plugin, code, member, subject, other].join("|")
}

#[test]
fn every_composition_case_admits_and_refuses_as_the_fixture_says() {
    let _serialized = lock_flow_extension_registry_for_test();
    for case in fixture()["cases"].as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        sync(&case["contributions"]);
        let expected = &case["expected"];
        let surfaces = flow_extension_surfaces();
        assert_eq!(surfaces.iter().map(|surface| surface.id.clone()).collect::<Vec<_>>(), texts(&expected["loaded"]), "{id}: loaded");
        let registry = flow_extension_registry();
        for (operator, extension) in expected["operators"].as_object().unwrap() {
            assert!(registry.operator_info(operator).is_some(), "{id}: {operator}");
            assert!(surfaces.iter().any(|surface| Some(surface.id.as_str()) == extension.as_str() && surface.operators.contains(operator)), "{id}: {operator} belongs to {extension}");
        }
        assert_eq!(surfaces.iter().map(|surface| surface.operators.len()).sum::<usize>(), expected["operators"].as_object().unwrap().len(), "{id}: operator count");
        let conversions: Vec<String> = surfaces.iter().flat_map(|surface| surface.conversions.iter().map(|row| format!("{}>{}={}", row.from, row.to, row.operator))).collect();
        assert_eq!(sorted(conversions), sorted(expected["conversions"].as_object().unwrap().iter().map(|(pair, operator)| format!("{pair}={}", operator.as_str().unwrap())).collect()), "{id}: conversions");
        let controls = surfaces.iter().flat_map(|surface| surface.controls.iter().map(|row| format!("{}.{}", row.operator, row.channel))).collect();
        assert_eq!(sorted(controls), sorted(texts(&expected["controls"])), "{id}: controls");
        let displays = surfaces.iter().flat_map(|surface| surface.displays.iter().map(|row| row.value_type.clone().unwrap_or_else(|| format!("{}.{}", row.operator.as_deref().unwrap(), row.channel.as_deref().unwrap())))).collect();
        assert_eq!(sorted(displays), sorted(texts(&expected["displays"])), "{id}: displays");
        let templates = surfaces.iter().flat_map(|surface| surface.templates.iter().map(|row| row.id.clone())).collect();
        assert_eq!(sorted(templates), sorted(texts(&expected["templates"])), "{id}: templates");
        let diagnostics = flow_extension_diagnostics();
        for diagnostic in diagnostics.iter() {
            assert!(!diagnostic.message.en.is_empty() && !diagnostic.message.de.is_empty() && diagnostic.message.en != diagnostic.message.de, "{id}: two languages");
        }
        let actual = diagnostics.iter().map(|row| diagnostic_row(&row.extension_id, &row.plugin_id, semio_framework_pack_json::to_json_string(&row.code).trim_matches('"'), &row.member, &row.subject, row.other.as_deref().unwrap_or_default())).collect();
        let wanted = expected["diagnostics"].as_array().unwrap().iter().map(|row| diagnostic_row(row["extensionId"].as_str().unwrap(), row["pluginId"].as_str().unwrap(), row["code"].as_str().unwrap(), row["member"].as_str().unwrap(), row["subject"].as_str().unwrap_or_default(), row["other"].as_str().unwrap_or_default())).collect();
        assert_eq!(sorted(actual), sorted(wanted), "{id}: diagnostics");
    }
    sync(&json!([]));
}

#[test]
fn load_update_removal_and_return_raise_one_generation_and_name_the_changed_operators() {
    let _serialized = lock_flow_extension_registry_for_test();
    sync(&json!([]));
    for step in fixture()["steps"].as_array().unwrap() {
        let id = step["id"].as_str().unwrap();
        let before = flow_extension_registry_generation();
        sync(&step["contributions"]);
        assert_eq!(flow_extension_registry_generation(), before + 1, "{id}: one generation");
        assert_eq!(flow_extension_changes(before).unwrap().into_iter().collect::<Vec<_>>(), texts(&step["changed"]), "{id}: changed operators");
        sync(&step["contributions"]);
        assert_eq!(flow_extension_registry_generation(), before + 1, "{id}: an unchanged push raises nothing");
    }
    let channel = |value_type: &str| neural::ChannelSpec::wildcard().with_value_types(&[value_type]);
    assert_eq!(flow_conversion_between(&channel("text"), &channel("number")).as_deref(), Some("alpha.parse"));
    assert_eq!(flow_conversion_between(&channel("number"), &channel("number")), None);
    assert_eq!(flow_conversion_between(&channel("number"), &channel("text")), None);
    let remembered = flow_extension_registry_generation();
    let first = &fixture()["steps"][0]["contributions"];
    for round in 0..34 {
        sync(&if round % 2 == 0 { json!([]) } else { first.clone() });
    }
    assert_eq!(flow_extension_changes(remembered), None, "a generation older than the remembered history is unknown");
    sync(&json!([]));
}

#[test]
fn a_node_keeps_its_label_parameters_and_wires_while_its_extension_is_missing() {
    let _serialized = lock_flow_extension_registry_for_test();
    let fixture = fixture();
    let missing = &fixture["missing"];
    let node = &missing["node"];
    let id = node["neuronId"].as_str().unwrap();
    let wires: Vec<SynapseSpec> = node["wires"].as_array().unwrap().iter().enumerate().map(|(index, wire)| {
        let into = wire["into"].as_str();
        SynapseSpec { id: index.to_string(), from: if into.is_some() { "other".into() } else { id.into() }, to: if into.is_some() { id.into() } else { "other".into() }, from_port: wire["outOf"].as_str().unwrap_or_default().into(), to_port: into.unwrap_or_default().into() }
    }).collect();
    for case in missing["cases"].as_array().unwrap() {
        let name = case["id"].as_str().unwrap();
        sync(&if case["loaded"] == true { json!([fixture["cases"][0]["contributions"][1]]) } else { json!([]) });
        let mut widget = Widget::Neuron { id: id.into(), neuron_kind: node["neuronKind"].as_str().unwrap().into(), params: Dictionary::new(), input_ports: vec![], output_ports: vec![], preview: true };
        stamp_flow_node_extension(&mut widget);
        if case["loaded"] == true {
            let Widget::Neuron { params, .. } = &widget else { unreachable!() };
            let recorded = crate::artifact::node_extension(params).expect("a loaded operator stamps its origin");
            assert_eq!(json!({ "id": recorded.id, "version": recorded.version, "label": recorded.label }), node["params"]["$extension"], "{name}");
        }
        if case["loaded"] != true {
            if let Widget::Neuron { params, .. } = &mut widget {
                let origin = &node["params"]["$extension"];
                *params = crate::artifact::with_node_extension(std::mem::take(params), &crate::artifact::NodeExtension { id: origin["id"].as_str().unwrap().into(), version: origin["version"].as_str().unwrap().into(), label: origin["label"].as_str().unwrap().into() });
            }
        }
        let infos = flow_neuron_kind_infos_ref();
        let (inputs, outputs, ..) = widget_io_ports(&widget, &wires, infos.get());
        macro_rules! shape {
            ($ports:expr) => {
                Value::Array($ports.into_iter().map(|port| json!([port.id, port.resolved != Some(false)])).collect())
            };
        }
        assert_eq!(shape!(inputs), case["inputs"], "{name}: inputs");
        assert_eq!(shape!(outputs), case["outputs"], "{name}: outputs");
        assert_eq!(widget_display_meta(&widget, infos.get()).0, missing["label"].as_str().unwrap(), "{name}: label");
    }
    sync(&json!([]));
}

#[test]
fn install_use_disable_update_and_remove_run_through_the_registry_while_a_node_stays() {
    let _serialized = lock_flow_extension_registry_for_test();
    sync(&json!([]));
    let fixture: Value = serde_json::from_str(LIFECYCLE).unwrap();
    let node = &fixture["node"];
    let kind = node["neuronKind"].as_str().unwrap();
    let origin = crate::artifact::NodeExtension { id: node["extension"]["id"].as_str().unwrap().into(), version: node["extension"]["version"].as_str().unwrap().into(), label: node["extension"]["label"].as_str().unwrap().into() };
    let channel = |value_type: &str| neural::ChannelSpec::wildcard().with_value_types(&[value_type]);
    let amount = fixture["amount"].as_str().unwrap();
    for step in fixture["steps"].as_array().unwrap() {
        let id = step["id"].as_str().unwrap();
        let disabled = texts(&step["disabled"]);
        let pushed: Vec<Value> = step["installed"].as_array().unwrap().iter().filter(|row| !disabled.iter().any(|plugin| Some(plugin.as_str()) == row["pluginId"].as_str())).map(|row| json!({ "pluginId": row["pluginId"], "manifest": fixture["manifests"][row["manifest"].as_str().unwrap()] })).collect();
        let expected = &step["expected"];
        let before = flow_extension_registry_generation();
        sync(&Value::Array(pushed.clone()));
        assert_eq!(flow_extension_registry_generation(), before + 1, "{id}: one generation");
        assert_eq!(flow_extension_changes(before).unwrap().into_iter().collect::<Vec<_>>(), sorted(texts(&expected["changed"])), "{id}: changed operators");
        let surfaces = flow_extension_surfaces();
        assert_eq!(surfaces.iter().map(|surface| surface.id.clone()).collect::<Vec<_>>(), texts(&expected["loaded"]), "{id}: loaded");
        assert_eq!(sorted(surfaces.iter().flat_map(|surface| surface.operators.clone()).collect()), sorted(texts(&expected["operators"])), "{id}: operators");
        assert_eq!(flow_conversion_between(&channel("number"), &channel(amount)).as_deref(), expected["conversion"].as_str(), "{id}: conversion");
        let diagnostics = flow_extension_diagnostics().iter().map(|row| diagnostic_row(&row.extension_id, &row.plugin_id, semio_framework_pack_json::to_json_string(&row.code).trim_matches('"'), &row.member, &row.subject, row.other.as_deref().unwrap_or_default())).collect();
        let wanted = expected["diagnostics"].as_array().unwrap().iter().map(|row| diagnostic_row(row["extensionId"].as_str().unwrap(), row["pluginId"].as_str().unwrap(), row["code"].as_str().unwrap(), row["member"].as_str().unwrap(), row["subject"].as_str().unwrap_or_default(), row["other"].as_str().unwrap_or_default())).collect::<Vec<_>>();
        assert_eq!(sorted(diagnostics), sorted(wanted), "{id}: diagnostics");
        let present = expected["operators"].as_array().unwrap().iter().any(|operator| operator.as_str() == Some(kind));
        let registry = flow_extension_registry();
        assert_eq!(registry.operator_info(kind).is_some(), present, "{id}: the node's operator");
        if present {
            let owner = surfaces.iter().find(|surface| surface.operators.iter().any(|operator| operator == kind)).unwrap().plugin_id.clone();
            let used = registry.dispatch_cold(kind, crate::authoring::outputs([("value", crate::authoring::number(1.0).unwrap())]));
            assert!(matches!(&used, Err(EvalError::PendingExtension { extension_id, operator_id, .. }) if *extension_id == owner && operator_id == kind), "{id}: a use is handed to the owning extension");
        }
        let mut widget = Widget::Neuron { id: "node".into(), neuron_kind: kind.into(), params: crate::artifact::with_node_extension(Dictionary::new(), &origin), input_ports: vec![], output_ports: vec![], preview: true };
        let infos = flow_neuron_kind_infos_ref();
        let wires = [SynapseSpec { id: "0".into(), from: "other".into(), to: "node".into(), from_port: "out".into(), to_port: "value".into() }];
        let (inputs, ..) = widget_io_ports(&widget, &wires, infos.get());
        assert_eq!(inputs.iter().find(|port| port.id == "value").map(|port| port.resolved != Some(false)), Some(present), "{id}: the wire stays");
        let Widget::Neuron { params, .. } = &mut widget else { unreachable!() };
        assert_eq!(crate::artifact::node_extension(params), Some(origin.clone()), "{id}: the origin stays");
    }
    sync(&json!([]));
}
