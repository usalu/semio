
#[cfg(test)]
mod draw_export_interruption_law {
    use super::*;

    #[test]
    fn exact_marker_keeps_existing_result_and_default() {
        let marker = DslValue::Object(vec![
            ("interruptionProtocol".into(), DslValue::String("typed-operation-cancel-v1".into())),
            ("resultProtocol".into(), DslValue::String("tree-range-ready-v1".into())),
        ]);
        let parsed = CapabilityExecution::from_value(marker).unwrap();
        assert_eq!(parsed.interruption_protocol.as_deref(), Some("typed-operation-cancel-v1"));
        assert_eq!(parsed.result_protocol.as_deref(), Some("tree-range-ready-v1"));
        assert_eq!(CapabilityExecution::from_value(parsed.to_value()).unwrap(), parsed);
        let empty = CapabilityExecution::from_value(DslValue::Object(Vec::new())).unwrap();
        assert!(empty.interruption_protocol.is_none());
        assert!(empty.result_protocol.is_none());
    }
}
