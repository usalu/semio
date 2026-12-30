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
                let prefix = "data:application/octet-stream;base64,".len();
                let groups = if before < prefix { 0 } else { ((before - prefix) % 4 + step.written).div_ceil(4) };
                assert_eq!(work, 1 + groups as u128);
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

#[test]
fn embedded_uri_batches_paid_quanta_without_crossing_grants_or_page_limit() {
    let law: serde_json::Value = serde_json::from_str(include_str!("uri-throughput.json")).unwrap();
    let pattern: Vec<u8> = serde_json::from_value(law["bytes"].clone()).unwrap();
    let count = law["repeat"].as_u64().unwrap() as usize;
    let bytes = pattern.repeat(count);
    let expected = format!("data:application/octet-stream;base64,{}", law["encodedQuantum"].as_str().unwrap().repeat(count));
    let prefix = "data:application/octet-stream;base64,".len();
    let mut payer = Authorities::new();
    let mut observe = |_| true;
    let mut control = NativeDecodeControl::new(1 << 24, &mut observe);
    let mut limited = EmbeddedBufferUri::resume(&bytes, prefix + 3).unwrap();
    let mut page = [99; 16];
    let (step, work) = payer.effect(&mut control, grant(64), 1, |_, effect| {
        let before = effect.performed_work(); let step = limited.advance(&mut page, effect).unwrap(); (step, effect.performed_work() - before)
    });
    assert_eq!((step.written, work, limited.position()), (0, 0, prefix + 3));
    assert_eq!(page, [99; 16]);
    let (step, work) = payer.effect(&mut control, grant(64), 3, |_, effect| {
        let before = effect.performed_work(); let step = limited.advance(&mut page, effect).unwrap(); (step, effect.performed_work() - before)
    });
    assert_eq!((step.written, work), (5, 3));
    assert_eq!(&page[..5], &expected.as_bytes()[prefix + 3..prefix + 8]);
    assert!(step.progress.fits(grant(64)));
    let mut large = EmbeddedBufferUri::resume(&bytes, prefix).unwrap();
    let mut page = vec![0; law["maximumTurnBytes"].as_u64().unwrap() as usize + 100];
    let step = payer.effect(&mut control, grant(1 << 20), WORK, |_, effect| large.advance(&mut page, effect).unwrap());
    assert_eq!(step.written, law["maximumTurnBytes"].as_u64().unwrap() as usize);
    assert_eq!(&page[..step.written], &expected.as_bytes()[prefix..prefix + step.written]);
    let mut cursor = EmbeddedBufferUri::new(&bytes).unwrap();
    let mut output = Vec::new();
    let mut page = vec![0; law["page"].as_u64().unwrap() as usize];
    let mut turns = 0;
    while !cursor.is_complete() {
        let before = cursor.position();
        let (step, work) = payer.effect(&mut control, grant(1024), WORK, |_, effect| {
            let before = effect.performed_work(); let step = cursor.advance(&mut page, effect).unwrap(); (step, effect.performed_work() - before)
        });
        let groups = if before < prefix { 0 } else { ((before - prefix) % 4 + step.written).div_ceil(4) };
        assert_eq!(work, 1 + groups as u128);
        assert!(step.progress.fits(grant(1024)));
        assert!(step.written <= page.len());
        output.extend_from_slice(&page[..step.written]);
        turns += 1;
        assert!(turns < 40);
    }
    assert_eq!(output, expected.as_bytes());
}
