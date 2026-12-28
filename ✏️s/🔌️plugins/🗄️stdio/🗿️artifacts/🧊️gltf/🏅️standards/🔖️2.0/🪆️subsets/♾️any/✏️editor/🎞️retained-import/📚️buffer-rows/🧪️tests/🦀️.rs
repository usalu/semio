//! 🧪️ Original resources arrive in document order without allocating or cloning a body during adoption.
use super::*;
use semio_framework_value::RetainedCloneGrant;
use semio_plugin::artifact_app_laws::OriginalWorkFixture;

#[test]
fn buffer_rows_take_exact_original_payloads_in_ordinal_order() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("rows.json")).unwrap();
    let expected: Vec<Vec<u8>> = corpus["buffers"].as_array().unwrap().iter()
        .map(|buffer| buffer.as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect())
        .collect();
    let mut supplied = expected.clone();
    let pointers: Vec<_> = supplied.iter().map(|value| value.as_ptr()).collect();
    let bytes = supplied.iter().map(Vec::capacity).sum();
    let mut rows = BufferRows::new(supplied.len(), bytes);
    let mut caller = OriginalWorkFixture::new();
    let grant = OriginalWorkFixture::stock();
    for at in 0..10_000 {
        if caller.work_turn(grant, 4096, |cx| rows.prepare(cx)).unwrap() {
            break;
        }
        assert!(at < 9_999, "buffer directory did not settle");
    }
    let wrong = corpus["wrongOrdinal"].as_u64().unwrap() as usize;
    let error = caller.work_turn(grant, 4096, |cx| rows.append(wrong, &mut supplied[0], cx)).unwrap_err();
    caller.retire_owned(error, grant);
    assert_eq!(supplied[0], expected[0]);
    for (ordinal, bytes) in supplied.iter_mut().enumerate() {
        let short = RetainedCloneGrant { maximum_copy_bytes: 0, ..grant };
        assert!(!caller.work_turn(short, 4096, |cx| rows.append(ordinal, bytes, cx)).unwrap());
        assert_eq!(&*bytes, &expected[ordinal]);
        assert!(rows.output().is_none());
        assert!(caller.work_turn(grant, 4096, |cx| rows.append(ordinal, bytes, cx)).unwrap());
        assert!(bytes.is_empty());
    }
    let resolution = rows.output().unwrap();
    assert_eq!(resolution, expected.as_slice());
    for (bytes, pointer) in resolution.iter().zip(pointers) {
        assert_eq!(bytes.as_ptr(), pointer);
    }
    caller.cancel().cancel_now();
    for at in 0..100_000 {
        if rows.empty() {
            break;
        }
        caller.turn(grant, |cx| rows.close(cx)).unwrap();
        assert!(at < 99_999, "buffer rows did not retire");
    }
    assert!(rows.output().is_none());
    caller.finish();
}
