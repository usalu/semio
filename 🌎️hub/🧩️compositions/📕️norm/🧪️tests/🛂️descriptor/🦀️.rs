#[test]
fn native_descriptor_pair_matches_committed_component() {
    use semio_framework::{CanonicalDescriptorValue, PackageDescriptor};
    use semio_plugin::plugin_app_close_prelude::semio_framework_value::{FromValue, ToValue};
    use semio_plugin::plugin_runtime::{install_plugin_bundle_result, PluginRuntime};

    let runtime = PluginRuntime::<Apps>::new(POLICY).expect("component mounted owner policy");
    install_plugin_bundle_result(&runtime, crate::plugin());
    let bytes = semio_plugin::__async::poll::resolve_ready(semio_plugin::describe::describe_plugin(&runtime));
    let value = semio_os_kernel::pack_rt::decode_wire_value(&bytes).expect("descriptor wire value");
    let descriptor = PackageDescriptor::from_value(value).expect("strict package descriptor");
    let value = descriptor.to_value();
    let json = CanonicalDescriptorValue::catalog_json(&value);
    let canonical = CanonicalDescriptorValue::new(value);
    let pack = semio_os_kernel::pack_rt::encode_wire_value(canonical.value());
    assert!(json.len() <= CanonicalDescriptorValue::CATALOG_MAX_BYTES && pack.len() <= CanonicalDescriptorValue::CATALOG_MAX_BYTES);
    let descriptor: serde_json::Value = serde_json::from_str(&json).expect("descriptor JSON");
    assert_eq!(descriptor["manifest"]["pluginId"], ID);
    assert_eq!(descriptor["manifest"]["tags"], serde_json::json!(crate::plugin().expect("plugin").manifest.tags));
    if let Some(directory) = std::env::var_os("SEMIO_NORM_DESCRIPTOR_OUTPUT") {
        let output = std::path::PathBuf::from(directory).join(ID);
        std::fs::create_dir_all(&output).expect("descriptor output directory");
        std::fs::write(output.join("🔣️.json"), &json).expect("descriptor JSON output");
        std::fs::write(output.join("🛂️.descriptor.semio"), &pack).expect("descriptor Pack output");
    }
    let committed = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../🧩️component");
    assert_eq!(std::fs::read(committed.join("🔣️.json")).expect("committed descriptor JSON"), json.as_bytes(), "native descriptor differs from committed JSON");
    assert_eq!(std::fs::read(committed.join("🛂️.descriptor.semio")).expect("committed descriptor Pack"), pack, "native descriptor differs from committed Pack");
}
