use super::super::data_uri::EmbeddedBufferUri;
use super::authorities::{Authorities, WORK};
use semio_framework_value::{NativeDecodeControl, RetainedCloneGrant};

fn grant(copy: usize) -> RetainedCloneGrant {
    RetainedCloneGrant {
        maximum_items: 1,
        maximum_copy_bytes: copy,
        maximum_capacity_bytes: 0,
        maximum_release_bytes: 0,
        maximum_depth: 1,
    }
}

#[test]
fn embedded_uri_uses_borrowed_buffer_and_paid_bounded_turns() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("🌐️uri.json")).unwrap();
    for case in cases["cases"].as_array().unwrap() {
        let bytes = case["bytes"].as_array().unwrap().iter()
            .map(|value| value.as_u64().unwrap() as u8).collect::<Vec<_>>();
        let expected = case["uri"].as_str().unwrap();
        let pointer = bytes.as_ptr();
        for width in [1, 2, 4, 7] {
            let mut cursor = EmbeddedBufferUri::new(&bytes).unwrap();
            assert_eq!(cursor.source_ptr(), pointer);
            let mut payer = Authorities::new();
            let mut observe = |_| true;
            let mut control = NativeDecodeControl::new(1 << 20, &mut observe);
            let mut output = Vec::new();
            for _ in 0..4096 {
                if cursor.is_complete() { break; }
                let mut page = [0u8; 7];
                let before = cursor.position();
                let denied = payer.effect(&mut control, grant(0), WORK, |_, effect| {
                    let before_work = effect.performed_work();
                    let step = cursor.advance(&mut page[..width], effect).unwrap();
                    (step, effect.performed_work() - before_work)
                });
                assert_eq!(denied.0.written, 0);
                assert_eq!(denied.1, 0);
                assert_eq!(cursor.position(), before);
                let (step, work) = payer.effect(&mut control, grant(64), WORK, |_, effect| {
                    let before_work = effect.performed_work();
                    let step = cursor.advance(&mut page[..width], effect).unwrap();
                    (step, effect.performed_work() - before_work)
                });
                assert_eq!(work, 1);
                assert!(step.progress.fits(grant(64)));
                assert!(step.written <= width);
                assert_eq!(cursor.position() - before, step.written);
                output.extend_from_slice(&page[..step.written]);
            }
            assert!(cursor.is_complete());
            assert_eq!(output, expected.as_bytes());
        }
        let mut abandoned = EmbeddedBufferUri::new(&bytes).unwrap();
        let mut payer = Authorities::new();
        let mut observe = |_| true;
        let mut control = NativeDecodeControl::new(1 << 20, &mut observe);
        let mut output = [0; 2];
        payer.effect(&mut control, grant(64), WORK, |_, effect| abandoned.advance(&mut output, effect).unwrap());
        drop(abandoned);
        assert_eq!(bytes.as_ptr(), pointer);
    }
}
