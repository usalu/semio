use semio_os_history::{decode_history, DecodeOptions};
use semio_framework_async::poll::resolve_ready;
use std::path::PathBuf;

#[test]
fn exact_uncompressed_history_distinguishes_payload_identity_and_count() {
    let root = PathBuf::from(std::env::var_os("SEMIO_TYPED_HISTORY_DIR").expect("set fixture directory to typed-history-exact"));
    let read = |name: &str| std::fs::read(root.join(format!("{name}.spr"))).expect("generate typed history fixtures first");
    let decode = |bytes: &[u8]| resolve_ready(decode_history(bytes, &DecodeOptions::default()));
    let marker = "edit-095baeb893b7bf53#65536";
    let payload = decode(&read("payload-marker")).expect("payload marker must decode");
    assert_eq!(payload.edits.len(), 1);
    assert_eq!(payload.edits[0].ops.len(), 1);
    assert_eq!(payload.edits[0].ops[0].binary.as_deref(), Some(marker.as_bytes()));
    assert!(payload.edits[0].meta.is_none());
    let identity = decode(&read("typed-id-marker")).expect("typed operation identity must decode");
    assert_eq!(identity.edits.len(), 1);
    assert_eq!(identity.edits[0].ops.len(), 1);
    assert_eq!(identity.edits[0].meta.as_ref().unwrap()[0].op_id.as_deref(), Some(marker));
    let boundary = decode(&read("count-at-limit")).expect("protocol maximum is inclusive");
    assert_eq!(boundary.edits[0].ops.len(), 100_000);
    for name in ["unreadable", "invalid-compressed"] {
        let admitted = decode(&read(name)).map(|log| log.edits.len() == 1).unwrap_or(false);
        assert!(!admitted, "{name} must not be certified readable");
    }
    let error = decode(&read("count-over-limit")).expect_err("count over protocol maximum must be refused");
    assert!(format!("{error:?}").contains("LimitExceeded"));
}
