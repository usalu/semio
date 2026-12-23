//! 🧪️ Native natural-source admission vectors.

use semio_framework::kernel::{NaturalSourcePrepare, NaturalSourceWireDeclaration};
use semio_renderer_wgpu_media_transfer::natural_source::stream;
use std::{future::Future, task::{Context, Poll, Waker}};

fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = Box::pin(future);
    let mut context = Context::from_waker(Waker::noop());
    loop { if let Poll::Ready(value) = future.as_mut().poll(&mut context) { return value; } }
}

#[test]
fn invalid_preparation_never_crosses_the_actor_boundary() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let prepare = NaturalSourcePrepare {
            instance_id: case["instance"].as_u64().unwrap() as u32,
            seq: case["sequence"].as_u64().unwrap(),
            extent: case["extent"].as_u64().unwrap() as u32,
            declaration: NaturalSourceWireDeclaration { format_kind: "fixture".into(), extension: "bin".into(), media_type: "application/octet-stream".into(), binary: true }, action: None,
        };
        let result = block_on(stream(prepare, &[][..], |_, _| async { panic!("invalid preparation crossed actor boundary") }, || true, |_, _| {}));
        assert_eq!(result.unwrap_err(), fixture["error"].as_str().unwrap());
    }
}
