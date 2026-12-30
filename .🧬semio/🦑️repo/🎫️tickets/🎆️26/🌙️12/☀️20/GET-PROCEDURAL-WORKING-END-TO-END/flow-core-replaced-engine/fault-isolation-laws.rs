/// 🩹️ Fault isolation laws: a failing node fails only its dependants, names the node where the failure began, and clusters keep their extension calls.

fn law_tree(value: &semio_framework_pack_json::Value) -> Tree {
    let text = |value: &semio_framework_pack_json::Value| value.as_str().unwrap().to_string();
    let neurons = value.get("nodes").and_then(semio_framework_pack_json::Value::as_array).unwrap().iter().map(|node| {
        let id = text(node.get("id").unwrap());
        match node.get("kind").and_then(semio_framework_pack_json::Value::as_str).unwrap() {
            "cluster" => Neuron { id, kind: CLUSTER_KIND.into(), params: Dictionary::new(), tree: Some(Box::new(law_tree(node.get("tree").unwrap()))) },
            "input" => Neuron::with_kind(&id, INPUT_KIND, Dictionary::new().insert("channel", Value::Atom(Atom::String(text(node.get("channel").unwrap()))))),
            "output" => Neuron::with_kind(&id, OUTPUT_KIND, Dictionary::new().insert("channel", Value::Atom(Atom::String(text(node.get("channel").unwrap()))))),
            kind => Neuron::with_kind(&id, kind, node.get("value").and_then(semio_framework_pack_json::Value::as_f64).map_or_else(Dictionary::new, |number| Dictionary::new().insert("value", Value::Atom(Atom::Decimal(number))))),
        }
    }).collect();
    let synapses = value.get("wires").and_then(semio_framework_pack_json::Value::as_array).unwrap().iter().enumerate().map(|(index, wire)| {
        let wire = wire.as_array().unwrap();
        Synapse { id: format!("s{index}"), from: text(&wire[0]), from_port: text(&wire[1]), to: text(&wire[2]), to_port: text(&wire[3]) }
    }).collect();
    Tree { neurons, synapses }
}

fn law_number(input: &Dictionary, key: &str) -> f64 {
    input.get(key).and_then(|value| value.as_dictionary()).and_then(|number| number.get("value")).and_then(|value| value.as_atom()).and_then(|atom| atom.as_f64()).unwrap_or(0.0)
}

fn law_dispatch(answer: Option<f64>, kind: &str, input: &Dictionary) -> Result<Dictionary, EvalError> {
    match kind {
        "law.number" => Ok(channel_output("number", number_dictionary(input.get("value").and_then(|value| value.as_atom()).and_then(|atom| atom.as_f64()).unwrap()))),
        "law.sum" => Ok(channel_output("number", number_dictionary(law_number(input, "a") + law_number(input, "b")))),
        "law.fail" => Err(EvalError::InvalidInput("refused".into())),
        "law.remote" => answer.map(|number| channel_output("number", number_dictionary(number))).ok_or_else(|| EvalError::PendingExtension { extension_id: "law".into(), operator_id: kind.into(), node_hash: 7 }),
        other => Err(EvalError::UnknownKind(other.into())),
    }
}

#[test]
fn faults_stay_with_their_node_and_its_dependants() {
    let fixture = semio_framework_pack_json::parse(include_str!("../../🧫️fixtures/🩹️fault-isolation.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    for case in fixture.get("cases").and_then(semio_framework_pack_json::Value::as_array).unwrap() {
        let name = case.get("name").and_then(semio_framework_pack_json::Value::as_str).unwrap();
        let answer = case.get("answers").and_then(|answers| answers.get("law.remote")).and_then(semio_framework_pack_json::Value::as_f64);
        let tree = law_tree(case);
        let registry = ColdOwner::new(Registry::new());
        let cache = ColdOwner::new(NeuralCache::new());
        cache.begin_epoch();
        let evaluation = Evaluator::new(&registry)
            .evaluate_channels_budgeted(&tree, &HashMap::new(), &HistoryFoldIndex::new(), &mut |kind, input| law_dispatch(answer, kind, input), &cache, &tree.neurons.iter().map(|neuron| neuron.id.clone()).collect(), None, EvalStepBudget::UNBOUNDED, &|_| true)
            .unwrap();
        for (id, expected) in case.get("values").and_then(semio_framework_pack_json::Value::as_object).unwrap().iter() {
            let output = evaluation.channels.outputs.get(id).unwrap_or_else(|| panic!("{name}: {id} has no output"));
            let number = output.keys().next().and_then(|key| output.get(key)).and_then(|value| value.as_dictionary()).and_then(|number| number.get("value")).and_then(|value| value.as_atom()).and_then(|atom| atom.as_f64());
            assert_eq!(number, expected.as_f64(), "{name}: {id}");
        }
        for (id, expected) in case.get("faults").and_then(semio_framework_pack_json::Value::as_object).unwrap().iter() {
            let output = evaluation.channels.outputs.get(id).unwrap_or_else(|| panic!("{name}: {id} has no fault"));
            let read = |key: &str| output.get(key).and_then(|value| value.as_atom()).and_then(|atom| atom.as_str());
            assert_eq!(read("error"), expected.get("message").and_then(semio_framework_pack_json::Value::as_str), "{name}: {id}");
            assert_eq!(read(ERROR_SOURCE_KEY), expected.get("source").and_then(semio_framework_pack_json::Value::as_str), "{name}: {id}");
        }
        let pending: Vec<&str> = evaluation.pending_extensions.iter().map(|pending| pending.neuron_id.as_str()).collect();
        let expected: Vec<&str> = case.get("pending").and_then(semio_framework_pack_json::Value::as_array).unwrap().iter().map(|id| id.as_str().unwrap()).collect();
        assert_eq!(pending, expected, "{name}");
        evaluation.channels.retire_cold();
        tree.retire_cold();
    }
}
