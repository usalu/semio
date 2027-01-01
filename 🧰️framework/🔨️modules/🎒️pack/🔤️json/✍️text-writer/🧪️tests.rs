use semio_framework_pack_json::{to_string, to_string_array, Value};

#[test]
fn borrowed_array_matches_existing_owned_array_writer() {
    let values = vec![Value::Null, Value::Bool(true), Value::String("line\n\"β\"".to_owned()), Value::Array(vec![Value::Bool(false)])];
    for slice in [&values[..], &values[1..3], &values[0..0]] {
        assert_eq!(to_string_array(slice.iter()), to_string(&Value::Array(slice.to_vec())));
    }
}
