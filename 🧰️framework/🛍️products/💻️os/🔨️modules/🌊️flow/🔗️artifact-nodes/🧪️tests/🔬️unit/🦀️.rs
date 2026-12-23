use semio_framework_value::{DslValue, FromValue, ToValue};
use semio_os_flow_artifact_nodes::{canonical, cycles, digest, ephemeral, host, outputs, ports, reconcile, settle, Answer, Applied, Context, Event, Intent, Outgoing};
use std::collections::BTreeMap;

fn fixtures() -> DslValue {
    let text = include_str!("../🧫️fixtures/🔣️.json");
    semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(text, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixtures are JSON"))
}

fn list(value: &DslValue) -> Vec<DslValue> {
    value.as_array().map(<[DslValue]>::to_vec).unwrap_or_default()
}

fn typed<T: FromValue>(value: &DslValue) -> T {
    T::from_value(value.clone()).expect("fixture matches the schema")
}

fn word(value: &DslValue) -> String {
    value.as_str().expect("text").to_string()
}

fn set(value: &DslValue, key: &str, entry: DslValue) -> DslValue {
    let mut entries: Vec<_> = value.as_object().expect("object").iter().filter(|(name, _)| name != key).cloned().collect();
    entries.push((key.to_string(), entry));
    DslValue::Object(entries)
}

#[test]
fn canonical_text_and_mutation_ids_are_pinned() {
    let derivation = &fixtures()["derivation"];
    assert_eq!(canonical(&derivation["value"]), word(&derivation["canonical"]));
    assert_eq!(digest(&derivation["value"]), word(&derivation["mutationId"]));
    assert_eq!(canonical(&derivation["numbers"]["value"]), word(&derivation["numbers"]["canonical"]));
}

#[test]
fn every_reconcile_case_holds_across_reloads() {
    for case in list(&fixtures()["reconcile"]) {
        let name = word(&case["name"]);
        let document = word(&case["documentId"]);
        let mut log: Vec<Event> = Vec::new();
        let mut known: BTreeMap<String, (String, String)> = BTreeMap::new();
        for step in list(&case["steps"]) {
            let resolve = |known: &BTreeMap<String, (String, String)>, symbol: &str| known[symbol.trim_start_matches('$')].0.clone();
            for event in list(&step["apply"]) {
                let mut event = event;
                if let Some(symbol) = event.get("mutationId").and_then(DslValue::as_str).map(str::to_string) {
                    event = set(&event, "mutationId", DslValue::String(resolve(&known, &symbol)));
                }
                if let Some(symbol) = event.get("inputHash").and_then(DslValue::as_str).map(str::to_string) {
                    event = set(&event, "inputHash", DslValue::String(known[symbol.trim_start_matches('$')].1.clone()));
                }
                log.push(typed(&event));
            }
            let mut context: Context = step.get("context").map(typed).unwrap_or_default();
            context.in_flight = context.in_flight.iter().map(|symbol| resolve(&known, symbol)).collect();
            context.refused = context.refused.iter().map(|(symbol, code)| (resolve(&known, symbol), *code)).collect();
            let intents: Vec<Intent> = list(&step["intents"]).iter().map(typed).collect();
            let reloaded: Vec<Event> = log.iter().map(|event| typed(&event.to_value())).collect();
            let outcome = reconcile(&document, &Applied::fold(&reloaded), &intents, &context);
            let expect = &step["expect"];
            for (expected, sent) in list(&expect["sends"]).iter().zip(&outcome.sends) {
                let symbol = word(&expected["mutationId"]);
                if known.contains_key(&symbol) {
                    continue;
                }
                assert!(known.values().all(|(id, _)| *id != sent.mutation_id), "{name}: {symbol} must be a new id");
                let hash = outcome.events.iter().find_map(|event| match event {
                    Event::Sent { mutation_id, input_hash, .. } if *mutation_id == sent.mutation_id => Some(input_hash.clone()),
                    _ => None,
                });
                known.insert(symbol, (sent.mutation_id.clone(), hash.expect("a new send is recorded")));
            }
            let symbol_of = |id: &str| known.iter().find(|(_, (known, _))| known == id).map(|(symbol, _)| symbol.clone()).unwrap_or_else(|| id.to_string());
            let named = |value: &DslValue| set(value, "mutationId", DslValue::String(symbol_of(value["mutationId"].as_str().expect("id"))));
            let actual = outcome.to_value();
            let sends = DslValue::Array(list(&actual["sends"]).iter().map(named).collect());
            let events = DslValue::Array(list(&actual["events"]).iter().map(|event| DslValue::object(["node", "item", "mutationId"].map(|key| (key.to_string(), named(event)[key].clone())))).collect());
            for (key, value) in [("sends", sends), ("events", events), ("holds", actual["holds"].clone()), ("errors", actual["errors"].clone()), ("orphans", actual["orphans"].clone())] {
                assert_eq!(canonical(&value), canonical(&expect[key]), "{name}: {key}");
            }
            log.extend(outcome.events);
        }
    }
}

#[test]
fn every_cycle_case_refuses_the_named_writers() {
    for case in list(&fixtures()["cycles"]) {
        let wires: Vec<(String, String)> = list(&case["wires"]).iter().map(|wire| (word(&wire[0]), word(&wire[1]))).collect();
        let accesses = |key: &str| list(&case[key]).iter().map(typed).collect::<Vec<cycles::Access>>();
        assert_eq!(cycles::refused(case.get("document").and_then(DslValue::as_str).unwrap_or_default(), &wires, &accesses("reads"), &accesses("writes")), list(&case["refused"]).iter().map(word).collect::<Vec<_>>(), "{}", word(&case["name"]));
    }
}

#[test]
fn every_port_case_follows_its_descriptor() {
    for case in list(&fixtures()["ports"]) {
        let descriptor: Option<ports::Descriptor> = case.get("descriptor").map(typed);
        let opened: Vec<String> = case.get("opened").map(|value| list(value).iter().map(word).collect()).unwrap_or_default();
        let node = ports::Node::of(&word(&case["node"])).expect("artifact node");
        let actual = ports::ports(node, descriptor.as_ref(), case.get("mutation").and_then(DslValue::as_str), &opened);
        assert_eq!(canonical(&actual.to_value()), canonical(&case["ports"]), "{}", word(&case["name"]));
    }
}

#[test]
fn every_output_case_matches_and_json_exports_agree_with_serde() {
    for case in list(&fixtures()["outputs"]) {
        let name = word(&case["name"]);
        let (actual, expected) = match case.get("export") {
            Some(export) => (outputs::export(&word(&export["format"]), &word(&export["name"]), &export["value"]).map(|file| file.to_value()), case.get("file").or_else(|| case.get("binary"))),
            None => (outputs::action(&word(&case["action"]["action"]), case["action"].get("value")).map(|action| action.to_value()), case.get("request")),
        };
        match actual {
            Ok(value) if case.get("binary").is_some() => {
                for key in ["filename", "mimeType", "encoding"] {
                    assert_eq!(word(&value[key]), word(&expected.expect("binary head")[key]), "{name}");
                }
                assert_eq!(triangles(&word(&value["data"])), list(&case["triangles"]).iter().map(corners).collect::<Vec<_>>(), "{name}");
            }
            Ok(value) => {
                assert_eq!(canonical(&value), canonical(expected.expect("case expects a result")), "{name}");
                if value.get("mimeType").and_then(DslValue::as_str) == Some("application/json") {
                    let parsed: serde_json::Value = serde_json::from_str(value["data"].as_str().expect("data")).expect("third-party parser reads the export");
                    assert_eq!(serde_json::to_string(&parsed).expect("serde"), value["data"].as_str().expect("data"), "{name}");
                }
            }
            Err(refusal) => assert_eq!(refusal.code(), word(&case["error"]), "{name}"),
        }
    }
}

fn corners(triangle: &DslValue) -> Vec<[f32; 3]> {
    list(triangle).iter().map(|vertex| std::array::from_fn(|axis| vertex[axis].as_f64().expect("coordinate") as f32)).collect()
}

fn triangles(data: &str) -> Vec<Vec<[f32; 3]>> {
    let bytes = semio_framework_io_base64::base64_standard_decode(data).expect("base64");
    let word32 = |bytes: &[u8], at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().expect("four bytes"));
    assert_eq!((&bytes[..4], word32(&bytes, 4), word32(&bytes, 8) as usize), (b"glTF".as_slice(), 2, bytes.len()));
    let length = word32(&bytes, 12) as usize;
    let document: serde_json::Value = serde_json::from_slice(&bytes[20..20 + length]).expect("third-party parser reads the JSON chunk");
    let blob = &bytes[28 + length..];
    let number = |value: &serde_json::Value| value.as_u64().unwrap_or_default() as usize;
    let accessor = |index: &serde_json::Value, size: usize| {
        let accessor = &document["accessors"][number(index)];
        let view = &document["bufferViews"][number(&accessor["bufferView"])];
        let stride = view["byteStride"].as_u64().map_or(size, |stride| stride as usize);
        let start = number(&view["byteOffset"]) + number(&accessor["byteOffset"]);
        (0..number(&accessor["count"])).map(move |row| start + row * stride).collect::<Vec<_>>()
    };
    let primitive = &document["meshes"][0]["primitives"][0];
    let positions: Vec<[f32; 3]> = accessor(&primitive["attributes"]["POSITION"], 12).into_iter()
        .map(|at| std::array::from_fn(|axis| f32::from_bits(word32(blob, at + axis * 4)))).collect();
    assert_eq!(document["accessors"][number(&primitive["indices"])]["componentType"], 5125, "indices are unsigned 32-bit");
    let indices = accessor(&primitive["indices"], 4).into_iter().map(|at| word32(blob, at) as usize).collect::<Vec<_>>();
    indices.chunks(3).map(|triangle| triangle.iter().map(|index| positions[*index]).collect()).collect()
}

#[test]
fn every_argument_case_reads_the_typed_text() {
    for case in list(&fixtures()["arguments"]) {
        let read = outputs::argument(&word(&case["type"]), &case["value"]).unwrap_or(DslValue::Null);
        assert_eq!(canonical(&read), canonical(&case["result"]), "{}", canonical(&case));
    }
}

#[test]
fn every_settlement_case_records_only_shared_facts() {
    for case in list(&fixtures()["settle"]) {
        let sends: Vec<Outgoing> = list(&case["sends"]).iter().map(typed).collect();
        let answers: Vec<Answer> = list(&case["answers"]).iter().map(typed).collect();
        assert_eq!(canonical(&settle(&sends, &answers).to_value()), canonical(&case["settlement"]), "{}", word(&case["name"]));
    }
}

#[test]
fn every_operator_case_evaluates_without_touching_an_artifact() {
    let mut registry = neural_engine::ColdOwner::new(neural_engine::Registry::new());
    semio_os_flow_artifact_nodes::operators::register(&mut registry);
    registry.finalize();
    for case in list(&fixtures()["operators"]) {
        let name = word(&case["name"]);
        let input = neural_engine::ColdOwner::new(typed::<neural_engine::Dictionary>(&case["input"]));
        match registry.dispatch(&word(&case["operator"]), &input) {
            Ok(output) => {
                let output = neural_engine::ColdOwner::new(output);
                assert_eq!(canonical(&output.to_value()), canonical(&case["output"]), "{name}");
            }
            Err(error) => assert!(format!("{error:?}").contains(&word(&case["error"])), "{name}: {error:?}"),
        }
    }
}

#[test]
fn every_intent_case_names_one_intent_per_item() {
    for case in list(&fixtures()["intents"]) {
        let found = semio_os_flow_artifact_nodes::host::intents(&word(&case["node"]), &case["outputs"]);
        let actual: Vec<DslValue> = found.iter().map(|intent| DslValue::Array(vec![DslValue::String(intent.node.clone()), intent.item.to_value()])).collect();
        assert_eq!(canonical(&DslValue::Array(actual)), canonical(&case["items"]), "{}", word(&case["name"]));
    }
}

#[test]
fn every_control_case_names_the_same_rows() {
    for case in list(&fixtures()["controls"]) {
        let listing = list(&case["listing"]);
        let kinds: Vec<String> = case.get("kinds").map(|kinds| list(kinds).iter().map(word).collect()).unwrap_or_default();
        let descriptor = case.get("descriptor").map(typed::<semio_os_flow_artifact_nodes::ports::Descriptor>);
        let flag = |key: &str| case.get(key).and_then(DslValue::as_bool).unwrap_or(false);
        let progress = case.get("progress").map(|pair| (pair[0].as_f64().expect("done") as u64, pair[1].as_f64().expect("total") as u64));
        let facts = semio_os_flow_artifact_nodes::controls::Facts { listing: &listing, kinds: &kinds, descriptor: descriptor.as_ref(), owns: flag("owns"), writing: flag("writing"), progress, opening: flag("opening") };
        let rows = semio_os_flow_artifact_nodes::controls::rows(&word(&case["node"]), &word(&case["kind"]), &case["params"], facts);
        assert_eq!(canonical(&semio_os_flow_artifact_nodes::controls::values(&rows)), canonical(&case["rows"]), "{}", word(&case["name"]));
    }
}

#[test]
fn every_watch_case_starts_and_stops_the_named_watches() {
    for case in list(&fixtures()["watch"]) {
        let nodes: Vec<(String, String, DslValue)> = list(&case["nodes"]).iter().map(|node| (word(&node[0]), word(&node[1]), node[2].clone())).collect();
        let wanted = host::targets(nodes.iter().map(|(node, operator, params)| (node.as_str(), operator.as_str(), params)));
        let watching = case["watching"].as_object().expect("object").iter().cloned().collect();
        let (start, stop) = host::watch_changes(&wanted, &watching);
        let pairs = DslValue::Array(start.into_iter().map(|(node, artifact)| DslValue::Array(vec![DslValue::String(node), artifact])).collect());
        let name = word(&case["name"]);
        assert_eq!(canonical(&DslValue::Object(wanted.into_iter().collect())), canonical(&case["wanted"]), "{name}");
        assert_eq!(canonical(&pairs), canonical(&case["start"]), "{name}");
        assert_eq!(stop, list(&case["stop"]).iter().map(word).collect::<Vec<_>>(), "{name}");
    }
}

#[test]
fn every_description_stamp_and_result_case_matches() {
    for case in list(&fixtures()["described"]) {
        let descriptor = host::described(&case["value"]).expect("describe answer");
        assert_eq!(canonical(&descriptor.to_value()), canonical(&case["descriptor"]), "{}", word(&case["name"]));
    }
    for case in list(&fixtures()["descriptions"]) {
        let nodes: Vec<(String, String, DslValue)> = list(&case["nodes"]).iter().map(|node| (word(&node[0]), word(&node[1]), node[2].clone())).collect();
        let wanted = host::descriptions(nodes.iter().map(|(node, operator, params)| (node.as_str(), operator.as_str(), params)));
        assert_eq!(canonical(&DslValue::Object(wanted.into_iter().collect())), canonical(&case["wanted"]), "{}", word(&case["name"]));
    }
    for case in list(&fixtures()["stamped"]) {
        let descriptor = typed::<semio_os_flow_artifact_nodes::ports::Descriptor>(&case["descriptor"]);
        let mutation = case.get("mutation").and_then(DslValue::as_str);
        let (inputs, outputs) = host::stamped_ports(&word(&case["operator"]), &descriptor, mutation).expect("artifact node");
        let expected = |key: &str| list(&case[key]).iter().map(word).collect::<Vec<_>>();
        assert_eq!((inputs, outputs), (expected("inputs"), expected("outputs")), "{}", word(&case["name"]));
    }
    for case in list(&fixtures()["results"]) {
        let records: Vec<host::Record> = list(&case["records"]).iter().map(typed).collect();
        let (artifacts, revisions) = host::applied_results(&records, "s.note", "s1").unwrap_or((DslValue::Null, DslValue::Null));
        assert_eq!(canonical(&artifacts), canonical(&case["artifacts"]), "{}", word(&case["name"]));
        assert_eq!(canonical(&revisions), canonical(&case["revisions"]), "{}", word(&case["name"]));
    }
}

#[test]
fn a_read_content_reaches_only_the_instance_that_received_it() {
    let tree = |space: &str| {
        let artifact = DslValue::object([("spaceId".to_string(), DslValue::String(space.into())), ("artifactId".to_string(), DslValue::String("overlay-law".into()))]);
        let params = typed::<neural_engine::Dictionary>(&DslValue::object([("@artifact".to_string(), artifact)]));
        neural_engine::ColdOwner::new(neural_engine::Tree { neurons: vec![neural_engine::Neuron { id: "r".into(), kind: "artifact.read".into(), params, tree: None }], synapses: Vec::new() })
    };
    let revision = |instance: u64, space: &str| {
        let mut read = tree(space);
        ephemeral::overlay(instance, &mut read);
        read.neurons[0].params.get("revision").and_then(neural_engine::Value::as_atom).and_then(neural_engine::Atom::as_str).map(str::to_string)
    };
    let (allowed, other) = (u64::MAX - 1, u64::MAX - 2);
    ephemeral::receive(allowed, "s1", "overlay-law", "r1", DslValue::object([("title".to_string(), DslValue::String("T".into()))]));
    ephemeral::receive_listing(allowed, vec![DslValue::String("entry".into())]);
    assert_eq!(revision(allowed, "s1").as_deref(), Some("r1"));
    assert_eq!(revision(other, "s1"), None);
    assert_eq!(revision(allowed, "s2"), None);
    assert!(ephemeral::content(other, "s1", "overlay-law").is_none() && ephemeral::listing(other).is_empty());
    ephemeral::revoke(allowed);
    assert_eq!(revision(allowed, "s1"), None);
    assert!(ephemeral::listing(allowed).is_empty());
    ephemeral::receive(allowed, "s1", "overlay-law", "r2", DslValue::Null);
    ephemeral::clear(allowed);
    assert_eq!(revision(allowed, "s1"), None);
}
