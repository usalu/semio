fn archive_initializer_trace_fields(diagnostic: &str) -> (&str, &str, &str) {
    let mut parts = diagnostic.split_whitespace();
    let phase = parts.next().and_then(|part| part.strip_prefix("phase=")).filter(|phase| matches!(*phase, "AwaitEnvelope" | "ValidateEnvelope" | "ValidateEdit" | "AdmitOwners" | "AdmitCatalog" | "BindGenesis" | "SeedHistory" | "FoldSupersessions" | "CountApplied" | "FindApplied" | "Fold" | "CommitApplied" | "FindRedo" | "CommitRedo" | "RetireIndex" | "BuildCandidate" | "Complete" | "RetireCancelled" | "RetireFault" | "Cancelled" | "Fault")).unwrap_or("unknown");
    let number = |value: &str| !value.is_empty() && value.len() <= 20 && value.bytes().all(|byte| byte.is_ascii_digit());
    let folded = diagnostic.split_whitespace().find_map(|part| part.strip_prefix("folded=")).filter(|value| value.split_once('/').is_some_and(|(a, b)| number(a) && number(b))).unwrap_or("unknown");
    let native = diagnostic.split_whitespace().find_map(|part| part.strip_prefix("native_phase=")).filter(|value| number(value)).unwrap_or("unknown");
    (phase, folded, native)
}

#[test]
fn bounded_fields() {
    assert_eq!(archive_initializer_trace_fields("phase=Fold { position: 2, edit: 4, mutation: 3 } folded=4/50 native_phase=3 cancel_requested=false"), ("Fold", "4/50", "3"));
    assert_eq!(archive_initializer_trace_fields("phase=secret folded=999999999999999999999/1 native_phase=3secret"), ("unknown", "unknown", "unknown"));
    assert_eq!(archive_initializer_trace_fields("released cancel_requested=false"), ("unknown", "unknown", "unknown"));
}
