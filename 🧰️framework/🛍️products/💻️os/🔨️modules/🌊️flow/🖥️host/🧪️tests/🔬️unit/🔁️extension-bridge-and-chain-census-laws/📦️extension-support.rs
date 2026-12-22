fn test_extension_bridge(kind: &str, input: &Dictionary) -> Result<Dictionary, EvalError> {
    if let Some(operator_id) = kind.strip_prefix("plugin.") {
        return Err(EvalError::PendingExtension { extension_id: "geometry".into(), operator_id: operator_id.into(), node_hash: neural::node_hash(kind, input) });
    }
    test_math_bridge(kind, input)
}

