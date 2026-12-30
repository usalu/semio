use super::*;

#[semio_framework_async_macros::async_test]
async fn bytes_are_a_glb_container_within_budget() {
    assert_eq!(&BYTES[..4], b"glTF");
    assert!(BYTES.len() < 300 * 1024);
}

#[semio_framework_async_macros::async_test]
async fn base_model_decodes_to_a_gltf_2_document() {
    assert_eq!(decoded_snapshot().document.asset.version, "2.0");
}

#[semio_framework_async_macros::async_test]
async fn source_declares_its_id() {
    assert_eq!(source().id(), ID);
    assert!(!source().document_json().is_empty());
}
