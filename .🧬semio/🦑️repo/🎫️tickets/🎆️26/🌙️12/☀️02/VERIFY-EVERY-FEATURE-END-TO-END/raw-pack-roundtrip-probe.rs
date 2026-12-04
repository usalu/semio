use crate::pack_value;
use semio_framework_value::{DslValue, RetainedCloneGrant, testing::fx};
use semio_os_pack::{pack_rt, record::BorrowedProjectedPackCursor};

#[test]
fn raw_projection_matches_authored_wire_under_short_output_and_cancellation() {
    let grant = RetainedCloneGrant {
        maximum_items: 1,
        maximum_copy_bytes: 4096,
        maximum_capacity_bytes: 65536,
        maximum_release_bytes: 131072,
        maximum_depth: 64,
    };
    for text in [String::new(), "Fachwerk Δ".to_owned(), "Fachwerk Δ ".repeat(128)] {
        let expected = pack_rt::encode_wire_value(&DslValue::String(text.clone()));
        let body = pack_value::source::<_, false>(&text);
        for cut in [0, 1, 64, usize::MAX] {
            let mut cursor = BorrowedProjectedPackCursor::default();
            let mut output = Vec::new();
            for index in 0..100_000 {
                if index == cut || cursor.is_complete() { break; }
                let mut bytes = [0; 3];
                let step = fx(grant, |effect| cursor.advance_intrinsic(body, 1, &mut bytes, effect)).unwrap();
                output.extend_from_slice(&bytes[..step.written_bytes]);
            }
            assert!(expected.starts_with(&output));
            if cut == usize::MAX {
                assert!(cursor.is_complete());
                assert_eq!(output, expected);
            }
            for _ in 0..100_000 {
                if cursor.terminal_is_empty() { break; }
                fx(grant, |effect| cursor.close(effect)).unwrap();
            }
            assert!(cursor.terminal_is_empty());
        }
    }
}
