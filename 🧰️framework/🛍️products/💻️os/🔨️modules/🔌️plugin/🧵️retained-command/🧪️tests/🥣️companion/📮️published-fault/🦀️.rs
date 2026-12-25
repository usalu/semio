/// 📏️ The fault wire bytes a mounted typed operation captures from its worker.
const MOUNTED_CAPTURE_BYTES: usize = 480;

/// 📮️ LAW: whatever a reducer refuses with, the published fault fits the mounted capture and stays the app's own typed
/// fault, with a multi-byte character at every offset across the narrowing bounds.
#[test]
fn a_published_reducer_fault_fits_the_mounted_capture_with_a_multi_byte_character_at_every_offset() {
    for offset in 0..=MOUNTED_CAPTURE_BYTES {
        for character in ["ü", "∈", "🧭"] {
            let text = format!("{}{character}{}", "x".repeat(offset), "y".repeat(64));
            let fault = semio_framework::Fault::new(semio_framework::FaultOrigin::App, semio_framework::FaultCode::new("gis.map.import.empty"), format!("The file holds no map features: {text}")).with_param("detail", text);
            let published = semio_plugin_retained_command::published_reducer_fault(&fault);
            let wire = semio_framework_diagnostic::encode_fault_bytes(&published);
            assert!(wire.len() <= MOUNTED_CAPTURE_BYTES, "{offset} {character}: {}", wire.len());
            let oracle: serde_json::Value = serde_json::from_slice(&wire).expect("the independent JSON oracle accepts the published fault wire");
            assert_eq!(oracle["code"], "gis.map.import.empty", "{offset} {character}");
            assert!(fault.message.starts_with(&published.message), "{offset} {character}");
        }
    }
}
