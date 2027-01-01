use semio_framework_pack_json::{JsonReadLimits, JsonStringTokenCursor};
use semio_framework_value::{effect_fixture::with_effect, RetainedCloneGrant};
use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;

#[test]
fn token_payload_matches_serde_over_bounded_turns() {
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let grant = RetainedCloneGrant {
        maximum_items: 64,
        maximum_copy_bytes: 4096,
        maximum_depth: 8,
        ..Default::default()
    };
    for row in rows {
        let source = row["wire"].as_str().unwrap();
        let expected = row["text"].as_str().unwrap();
        assert_eq!(serde_json::from_str::<String>(source).unwrap(), expected);
        let limits = JsonReadLimits {
            maximum_bytes: source.len() as u64,
            maximum_allocation_bytes: source.len(),
            maximum_depth: 4,
            maximum_items: 1,
        };
        let mut cursor = JsonStringTokenCursor::new(0, source.len(), limits, 1, source.len()).unwrap();
        let mut accept = |_| true;
        let mut control = NativeDecodeControl::new_retained(&mut accept);
        let mut actual = Vec::new();
        for _ in 0..=source.len() {
            let mut output = [0; 32];
            let turn = with_effect(grant, 128, &mut None, |effect| {
                cursor.advance(&source, &mut output, 32, &mut control, effect)
            });
            assert!(turn.work <= 128);
            let step = turn.result.unwrap();
            assert!(step.progress.fits(grant));
            actual.extend_from_slice(&output[..step.written]);
            if step.complete {
                break;
            }
        }
        assert!(cursor.is_complete());
        assert_eq!(cursor.position(), source.len());
        assert_eq!(actual, expected.as_bytes());
    }
}
