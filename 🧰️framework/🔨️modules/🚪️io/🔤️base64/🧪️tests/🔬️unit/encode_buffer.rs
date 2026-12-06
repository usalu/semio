//! 🔤️ Verifies the bounded encoder against the independent base64 crate.
use semio_framework_io_base64::{base64_standard_encode_into, Base64ControlError};

#[test]
fn standard_buffer_encoding_is_bounded_and_matches_the_independent_codec() {
    use base64::Engine as _;
    let cases: serde_json::Value = serde_json::from_str(include_str!("encode-buffer.json")).unwrap();
    let extra = cases["extraCapacity"].as_u64().unwrap() as usize;
    for length in cases["lengths"].as_array().unwrap() {
        let bytes: Vec<_> = (0..length.as_u64().unwrap()).map(|i| (i * 31 + 17) as u8).collect();
        let expected = base64::engine::general_purpose::STANDARD.encode(&bytes);
        let mut output = vec![0xff; expected.len() + extra];
        if !expected.is_empty() {
            assert_eq!(base64_standard_encode_into(&bytes, &mut output[..expected.len()-1]), Err(Base64ControlError::OutputLimit));
            assert!(output.iter().all(|byte| *byte == 0xff));
        }
        let count = base64_standard_encode_into(&bytes, &mut output).unwrap();
        assert_eq!(&output[..count], expected.as_bytes());
        assert_eq!(output[count..], vec![0xff; extra]);
    }
}
