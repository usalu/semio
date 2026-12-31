//! 🧪️ Ordered projected operation framing agrees with the existing binary operation encoder.
use super::*;
use std::{future::Future, task::{Context, Poll, Waker}};
use semio_framework_dsl_record::native_encoding::{FieldProjectionSource, FieldProjectionView};

struct TestProjection<'a>(&'a [u8]);
impl FieldProjectionSource for TestProjection<'_> {
    fn projection_identity(&self) -> usize { self.0.as_ptr() as usize }
    fn projection_view(&self, _: &[usize]) -> Result<FieldProjectionView<'_>, ValueError> { Err(ValueError::invariant("framing does not inspect the projection")) }
}

fn grant(bytes: usize) -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: bytes, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 }
}

fn hex(value: &str) -> Vec<u8> {
    value.as_bytes().chunks_exact(2).map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()).collect()
}

fn reference(payload: &[u8]) -> Vec<u8> {
    let mut writer = super::super::ByteWriter::new();
    let op = super::super::OpPayload { text: None, binary: Some(payload.to_vec()) };
    {
        let mut future = std::pin::pin!(super::super::write_op_payload(&mut writer, &op));
        let mut context = Context::from_waker(Waker::noop());
        assert!(matches!(future.as_mut().poll(&mut context), Poll::Ready(Ok(()))));
    }
    writer.into_bytes()
}

#[test]
fn projected_binary_operation_matches_reference_and_preserves_original_authority() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🧫️.json")).unwrap();
    for row in law["cases"].as_array().unwrap() {
        let len = row["length"].as_u64().unwrap() as usize;
        let seed = hex(row["seedHex"].as_str().unwrap());
        let payload: Vec<u8> = (0..len).map(|i| seed[i % seed.len()]).collect();
        let reference = reference(&payload);
        assert!(reference.starts_with(&hex(row["prefixHex"].as_str().unwrap())));
        let identity = payload.as_ptr() as usize;
        let source = TestProjection(&payload);
        let foreign = TestProjection(&[42]);
        for width in law["widths"].as_array().unwrap().iter().map(|n| n.as_u64().unwrap() as usize) {
            for cut in law["cancelTurns"].as_array().unwrap().iter().map(|n| Some(n.as_u64().unwrap() as usize)).chain([None]) {
                let mut cursor = BorrowedBinaryOperationCursor::new(&source, 73, len).unwrap();
                let mut actual = Vec::new();
                let mut turns = 0;
                while !cursor.is_complete() && cut != Some(turns) {
                    let offset = cursor.payload_offset();
                    let remaining = &payload[offset..len.min(offset + 64)];
                    let mut out = [91; 64];
                    let denied = cursor.advance(&source, 73, offset, remaining, &mut out[..width], grant(0)).unwrap();
                    assert_eq!((denied.written, denied.consumed), (0, 0));
                    assert_eq!(out, [91; 64]);
                    assert!(cursor.advance(&foreign, 73, offset, remaining, &mut out[..width], grant(64)).is_err());
                    assert!(cursor.advance(&source, 74, offset, remaining, &mut out[..width], grant(64)).is_err());
                    assert!(cursor.advance(&source, 73, offset + 1, remaining, &mut out[..width], grant(64)).is_err());
                    assert_eq!(out, [91; 64]);
                    let step = cursor.advance(&source, 73, offset, remaining, &mut out[..width], grant(64)).unwrap();
                    assert!(step.progress.fits(grant(64)));
                    assert!(step.written <= width);
                    assert_eq!(step.consumed, cursor.payload_offset() - offset);
                    actual.extend_from_slice(&out[..step.written]);
                    turns += 1;
                }
                assert!(reference.starts_with(&actual));
                if cut.is_none() { assert!(cursor.is_complete()); assert_eq!(actual, reference); }
                let demand = cursor.close_demands();
                assert!(matches!(cursor.close(grant(0)), RetainedCloneStep::Progress(_)));
                assert!(!cursor.terminal_is_empty());
                assert!(matches!(cursor.close(grant(demand.copy_bytes)), RetainedCloneStep::Complete(_)));
                assert!(cursor.terminal_is_empty());
                assert_eq!(payload.as_ptr() as usize, identity);
            }
        }
    }
}
