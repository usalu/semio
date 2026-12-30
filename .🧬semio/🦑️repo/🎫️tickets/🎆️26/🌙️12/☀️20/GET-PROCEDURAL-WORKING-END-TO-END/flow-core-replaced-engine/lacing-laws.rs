/// 🪢️ Lacing laws: lists on item ports run the operator once per item, the longest list deciding.

fn lacing_info(id: &str) -> OperatorInfo {
    let inputs = match id {
        "law.sum" => vec![ChannelSpec::number_default("a", 0.0, &[id]), ChannelSpec::number_default("b", 0.0, &[id])],
        "law.total" => vec![ChannelSpec::list("list", &[id])],
        _ => vec![ChannelSpec::number_default("a", 0.0, &[id])],
    };
    let outputs = match id {
        "law.split" => vec![ChannelSpec::named("L", "Low", "low", "Low"), ChannelSpec::named("H", "Hgh", "high", "High")],
        _ => vec![ChannelSpec::named("N", "Num", "number", "Number")],
    };
    let variadic_output = (id == "law.spread").then(|| VariadicSpec { slot_key: "value".into(), min: 1, max: None });
    OperatorInfo { id: id.into(), inputs, outputs, variadic_output, ..Default::default() }
}

fn lacing_dispatch(kind: &str, input: &Dictionary) -> Result<Dictionary, EvalError> {
    let number = match kind {
        "law.sum" => law_number(input, "a") + law_number(input, "b"),
        "law.total" => input.get("list").and_then(|value| value.as_dictionary()).map(|list| list.keys().filter(|key| key.parse::<usize>().is_ok()).map(|key| law_number(list, key)).sum()).unwrap(),
        _ => {
            let value = law_number(input, "a");
            if value < 0.0 {
                return Err(EvalError::InvalidInput("negative".into()));
            }
            value.sqrt()
        }
    };
    Ok(channel_output("number", number_dictionary(number)))
}

fn plain_numbers(value: &semio_framework_pack_json::Value) -> Vec<(usize, f64)> {
    fn walk(value: &semio_framework_pack_json::Value, depth: usize, out: &mut Vec<(usize, f64)>) {
        if let Some(number) = value.get("value").and_then(semio_framework_pack_json::Value::as_f64) {
            out.push((depth, number));
        } else if let Some(object) = value.as_object() {
            let mut keys: Vec<usize> = object.iter().filter_map(|(key, _)| key.parse().ok()).collect();
            keys.sort_unstable();
            for key in keys {
                walk(object.get(&key.to_string()).unwrap(), depth + 1, out);
            }
        }
    }
    let mut out = Vec::new();
    walk(value, 0, &mut out);
    out
}

#[test]
fn lists_on_item_ports_match_the_lacing_fixture() {
    let fixture = semio_framework_pack_json::parse(include_str!("../../🧫️fixtures/🪢️lacing.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    for case in fixture.get("cases").and_then(semio_framework_pack_json::Value::as_array).unwrap() {
        let name = case.get("name").and_then(semio_framework_pack_json::Value::as_str).unwrap();
        let operator = case.get("operator").and_then(semio_framework_pack_json::Value::as_str).unwrap();
        let inputs: Dictionary = semio_framework_pack_json::from_json_str(&semio_framework_pack_json::to_string(case.get("inputs").unwrap()), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let tree = Tree { neurons: vec![Neuron::with_kind("node", operator, inputs)], synapses: vec![] };
        let infos: HistoryFoldIndex<String, OperatorInfo> = [(operator.to_string(), lacing_info(operator))].into_iter().collect();
        let registry = ColdOwner::new(Registry::new());
        let cache = ColdOwner::new(NeuralCache::new());
        cache.begin_epoch();
        let mut runs = 0;
        let evaluation = Evaluator::new(&registry)
            .evaluate_channels_budgeted(
                &tree,
                &HashMap::new(),
                &infos,
                &mut |kind, input| {
                    runs += 1;
                    lacing_dispatch(kind, input)
                },
                &cache,
                &["node".to_string()].into_iter().collect(),
                None,
                EvalStepBudget::UNBOUNDED,
                &|_| true,
            )
            .unwrap();
        let output = evaluation.channels.outputs.get("node").unwrap();
        match case.get("error").and_then(semio_framework_pack_json::Value::as_str) {
            Some(error) => assert_eq!(output.get("error").and_then(|value| value.as_atom()).and_then(|atom| atom.as_str()), Some(error), "{name}"),
            None => {
                let actual = semio_framework_pack_json::parse(&semio_framework_pack_json::to_json_string(output), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
                for (channel, expected) in case.get("output").and_then(semio_framework_pack_json::Value::as_object).unwrap().iter() {
                    assert_eq!(plain_numbers(actual.get(channel).unwrap_or_else(|| panic!("{name}: {channel} is missing"))), plain_numbers(expected), "{name}: {channel}");
                }
            }
        }
        assert_eq!(runs, case.get("runs").and_then(semio_framework_pack_json::Value::as_u64).unwrap(), "{name}");
        evaluation.channels.retire_cold();
        infos.retire_cold();
        tree.retire_cold();
    }
}

#[test]
fn item_ports_match_the_shared_fixture() {
    let fixture = semio_framework_pack_json::parse(include_str!("../../🧫️fixtures/🔌️item-ports.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let types = |value: &semio_framework_pack_json::Value| value.as_array().unwrap().iter().map(|entry| entry.as_str().unwrap().to_string()).collect::<Vec<_>>();
    for row in fixture.get("rows").and_then(semio_framework_pack_json::Value::as_array).unwrap() {
        let source = types(row.get("source").unwrap());
        let target = types(row.get("target").unwrap());
        let output = ChannelSpec::requires("out", &["law.source"]).with_value_types(&source);
        let input = ChannelSpec::requires("a", &["law.target"]).with_value_types(&target);
        assert_eq!(Some(Registry::channel_compatible(&output, &input)), row.get("compatible").and_then(semio_framework_pack_json::Value::as_bool), "{source:?} -> {target:?}");
        if source == ["list"] {
            let info = OperatorInfo { id: "law.target".into(), inputs: vec![input], ..Default::default() };
            let wired = Dictionary::new().insert("a", Value::Dictionary(Dictionary::with_schema("list")));
            assert_eq!(Some(node_lacing(Some(&info), &wired).unwrap().is_some()), row.get("laced").and_then(semio_framework_pack_json::Value::as_bool), "{source:?} -> {target:?}");
        }
    }
}

#[test]
fn a_long_list_arrives_in_chunks_within_the_budget() {
    let items = (0..25).fold(Dictionary::with_schema("list"), |list, index| list.insert(index.to_string(), Value::Dictionary(number_dictionary(index as f64))));
    let tree = Tree { neurons: vec![Neuron::with_kind("node", "law.sum", Dictionary::new().insert("a", Value::Dictionary(items)))], synapses: vec![] };
    let infos: HistoryFoldIndex<String, OperatorInfo> = [("law.sum".to_string(), lacing_info("law.sum"))].into_iter().collect();
    let registry = ColdOwner::new(Registry::new());
    let cache = ColdOwner::new(NeuralCache::new());
    cache.begin_epoch();
    let dirty: HashSet<String> = ["node".to_string()].into_iter().collect();
    let mut finished = Vec::new();
    for _ in 0..3 {
        let step = Evaluator::new(&registry).evaluate_channels_budgeted(&tree, &HashMap::new(), &infos, &mut |kind, input| lacing_dispatch(kind, input), &cache, &dirty, None, EvalStepBudget::dispatches(10), &|_| true).unwrap();
        let output = step.channels.outputs.get("node").and_then(|output| output.get("number")).and_then(|value| value.as_dictionary()).unwrap();
        finished.push((output.keys().filter(|key| key.parse::<usize>().is_ok()).count(), step.remaining.len()));
        step.channels.retire_cold();
    }
    assert_eq!(finished, [(10, 1), (20, 1), (25, 0)]);
    infos.retire_cold();
    tree.retire_cold();
}
