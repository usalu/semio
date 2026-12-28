//! 🧪️ A two-file pick is assembled into one package and joined into the open document.

use super::*;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::import::parse_gltf_document;

fn file(index: u64, total: u64, name: &str, text: &str) -> DslValue {
    let payload = format!("data:application/octet-stream;base64,{}", semio_framework_io_base64::base64_standard_encode(text.as_bytes()));
    DslValue::object([("mode".to_string(), DslValue::String("add".into())), ("name".to_string(), DslValue::String(name.into())), ("payload".to_string(), DslValue::String(payload)), ("index".to_string(), DslValue::float(index as f64)), ("total".to_string(), DslValue::float(total as f64))])
}

#[test]
fn the_last_file_of_a_pick_imports_the_package_into_the_scene() {
    let base = parse_gltf_document(br#"{"asset":{"version":"2.0"},"scenes":[{"nodes":[]}]}"#).expect("opens");
    let waiting = receive(&file(0, 2, "data.bin", "abcd"), &base, 7).expect("collects");
    assert!(waiting.mutations.is_empty());
    let planned = receive(&file(1, 2, "model.gltf", r#"{"asset":{"version":"2.0"},"scenes":[{"nodes":[0]}],"nodes":[{"name":"Added"}]}"#), &base, 7).expect("imports");
    let mut after = base.clone();
    planned.mutations.iter().for_each(|mutation| assert!(semio_s_artifact_stdio_contract::apply_mutation(&mut after, mutation).messages().is_empty()));
    assert_eq!((after.document.nodes.len(), after.document.scenes[0].nodes.clone()), (1, vec![0]));
}

#[test]
fn a_pick_belongs_to_its_instance_and_a_cancel_forgets_it() {
    let base = parse_gltf_document(br#"{"asset":{"version":"2.0"}}"#).expect("opens");
    let last = file(1, 2, "model.gltf", r#"{"asset":{"version":"2.0"}}"#);
    receive(&file(0, 2, "data.bin", "abcd"), &base, 1).expect("collects");
    assert!(receive(&last, &base, 2).is_err());
    discard(1);
    assert!(receive(&last, &base, 1).is_err());
}
