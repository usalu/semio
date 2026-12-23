fn test_dictionary_merge_bridge(kind: &str, input: &Dictionary) -> Result<Dictionary, EvalError> {
    if kind == "primitive.number" {
        let value = input.get("value").and_then(|v| v.as_atom()).and_then(|a| a.as_f64()).unwrap_or(0.0);
        return Ok(Dictionary::with_schema("number").insert("value", NeuralValue::Atom(Atom::Decimal(value))));
    }
    if kind != "dictionary.merge" {
        return Err(EvalError::UnknownKind(kind.into()));
    }
    let items = input.get("items").and_then(|value| value.as_dictionary()).ok_or_else(|| EvalError::MissingInput("items".into()))?;
    let mut indices: Vec<usize> = items.keys().filter_map(|key| key.parse::<usize>().ok()).collect();
    indices.sort_unstable();
    if indices.len() < 2 {
        return Err(EvalError::MissingInput("items".into()));
    }
    let mut merged = Dictionary::with_schema("dictionary");
    for index in indices {
        let slot = items.get(&index.to_string()).and_then(|value| value.as_dictionary()).ok_or_else(|| EvalError::MissingInput(index.to_string()))?;
        let next = merged.merge(slot);
        std::mem::replace(&mut merged, next).retire_cold();
    }
    Ok(channel_output("dictionary", merged))
}

