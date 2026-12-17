#[cfg(test)]
mod cancellation_publication_race_tests {
    use super::*;

    #[test]
    fn publication_won_is_explicit() {
        let fixture=include_str!("🧪️tests/v.json");
        let expected:serde_json::Value=serde_json::from_str(fixture).unwrap();
        let (actual,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(cancellation_publication_won_output);
        assert_eq!(heap.requested_bytes,0);
        assert_eq!(heap.released_bytes,0);
        let encoded=semio_framework_pack_json::to_json_string(&actual);
        assert_eq!(serde_json::from_str::<serde_json::Value>(&encoded).unwrap(),expected);
        assert_eq!(expected,serde_json::Value::Bool(false));
    }
}
