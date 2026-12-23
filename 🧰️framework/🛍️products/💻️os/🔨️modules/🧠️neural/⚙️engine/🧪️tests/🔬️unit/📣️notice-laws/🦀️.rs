/// 📣️ Notice laws: cached and item-wise runs keep the notices, wires carry only channels.

struct Raise;

impl Operator for Raise {
    fn step_plan(&self,input:Dictionary,grant:RetainedCloneGrant)->Result<(OperatorPlanAdmission,RetainedCloneProgress),(EvalError,Dictionary)>{OperatorPlanAdmission::immediate(input,grant)}
    fn next_plan_copy_byte_demand(&self,_input:&Dictionary)->Result<usize,ValueError>{Ok(0)}
    fn next_plan_capacity_byte_demand(&self,_input:&Dictionary,_copy:usize)->Result<usize,ValueError>{Ok(0)}
    fn next_plan_release_byte_demand(&self,_input:&Dictionary)->Result<usize,ValueError>{Ok(0)}
    fn next_plan_depth_demand(&self,_input:&Dictionary)->Result<usize,ValueError>{Ok(1)}

    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        let given = input.get("number").and_then(|v| v.as_dictionary()).and_then(|d| d.get("value")).and_then(|v| v.as_atom()).and_then(|a| a.as_f64()).ok_or_else(|| EvalError::MissingInput("number".into()))?;
        let notices = (given < 0.0).then(|| Notice::new("number.raised", &[("given", given.to_string())], format!("{given} was raised to 0."), format!("{given} wurde auf 0 angehoben.")));
        Ok(with_notices(channel_output("raised", number_dictionary(given.max(0.0))), notices.as_slice()))
    }
}

fn raise_info() -> OperatorInfo {
    OperatorInfo { id: "raise".into(), extension: "test".into(), name: "Raise".into(), abbreviation: "Rse".into(), icon: "emoji:⬆️".into(), summary: "Raises negatives to zero".into(), inputs: vec![ChannelSpec::requires("number", &["raise"]).with_value_types(&["number"])], outputs: vec![ChannelSpec::named("R", "Rse", "raised", "RaisedNumber")], ..Default::default() }
}

#[test]
fn cached_and_item_wise_runs_keep_notices_and_wires_drop_them() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/📣️notices.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let numbers = |key: &str| case[key].as_array().unwrap().iter().map(|entry| entry.as_f64().unwrap()).collect::<Vec<_>>();
        let given = numbers("given");
        let value = if case["mapped"].as_bool().unwrap() {
            Value::Dictionary(given.iter().enumerate().fold(Dictionary::with_schema("list"), |list, (index, value)| list.insert(index.to_string(), Value::Dictionary(number_dictionary(*value)))))
        } else {
            Value::Dictionary(number_dictionary(given[0]))
        };
        let tree = Tree {
            neurons: vec![Neuron::with_kind("a", "raise", Dictionary::new().insert("number", value)), Neuron::with_kind("b", "double", Dictionary::new())],
            synapses: vec![Synapse { id: "s1".into(), from: "a".into(), to: "b".into(), from_port: "out".into(), to_port: "number".into() }],
        };
        let mut reg = Registry::new();
        reg.register_schema(number_schema());
        reg.register_operator(raise_info(), vec![OperatorImpl { schemas: vec![], operator: Box::new(Raise) }], &[]);
        reg.register_operator(double_info(), vec![OperatorImpl { schemas: vec!["number".into()], operator: Box::new(Double) }], &["number"]);
        let evaluator = Evaluator::new(&reg);
        let cache = NeuralCache::new();
        let calls = AtomicUsize::new(0);
        let dispatch = |kind: &str, input: &Dictionary| {
            calls.fetch_add(1, Ordering::Relaxed);
            reg.dispatch(kind, input)
        };
        let expected: Vec<(Vec<usize>, String)> = case["items"].as_array().unwrap().iter().zip(case["given_text"].as_array().unwrap()).map(|(item, text)| (item.as_array().unwrap().iter().map(|index| index.as_u64().unwrap() as usize).collect(), text.as_str().unwrap().to_string())).collect();
        for _ in 0..2 {
            cache.begin_epoch();
            let channels = evaluator.evaluate_channels_cached(&tree, &HashMap::new(), &HistoryFoldIndex::new(), &dispatch, &cache, &HashSet::new(), None).unwrap();
            let found: Vec<(Vec<usize>, String)> = output_notices(channels.outputs.get(&"a".to_string()).unwrap()).into_iter().map(|found| (found.item, found.notice.params.get("given").unwrap().to_string())).collect();
            assert_eq!(found, expected, "{}", case["id"]);
            assert!(channels.inputs.get(&"b".to_string()).unwrap().get(NOTICES_KEY).is_none(), "{}", case["id"]);
            assert!(output_notices(channels.outputs.get(&"b".to_string()).unwrap()).is_empty(), "{}", case["id"]);
            assert!(channels.outputs.get(&"b".to_string()).unwrap().get("error").is_none(), "{}", case["id"]);
            channels.retire_cold();
        }
        assert_eq!(calls.load(Ordering::Relaxed), 2, "{}", case["id"]);
        cache.retire_cold();
        tree.retire_cold();
        reg.retire_cold();
    }
}
