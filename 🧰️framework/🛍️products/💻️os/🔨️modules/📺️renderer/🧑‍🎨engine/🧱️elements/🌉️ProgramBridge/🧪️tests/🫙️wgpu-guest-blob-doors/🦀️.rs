/// 🫙️ Every bridge door that hands a guest an event serves the `blob-load` effects that turn raised, one completion per kernel
/// request. The client's requests are answered here in place of a kernel; no address is stored anywhere.
///
/// Fixture: `🧫️fixtures/🔣️.json`, also answered by the browser host law `🟦️.ts`.
mod guest_blob_door_tests {
    use super::*;
    use semio_renderer_wgpu_kernel_protocol::{KernelOutcome, KernelRequest, KernelRequestQueue};
    use std::future::Future;
    use std::sync::Arc;
    use std::task::{Context, Poll, Waker};

    const INSTANCE: u32 = 7;
    const TURNS: usize = 64;

    fn fixture() -> serde_json::Value {
        serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("guest blob door fixture parses")
    }

    fn outcome(frames: Vec<AppFrame>, effects: Vec<Effect>) -> ExchangeOutcome {
        ExchangeOutcome { frames, surfaces: Default::default(), effects, command_ingress: semio_framework::kernel::CommandIngressStatus::Idle, typed_results: Vec::new() }
    }

    fn label(event: &Event) -> String {
        match event {
            Event::Completed { req, .. } => format!("completed:{}", req.0),
            Event::Message { source: MessageEndpoint::Backbone { .. }, .. } => "backbone".into(),
            Event::Message { .. } => "shell".into(),
            Event::SurfaceVisible { .. } => "surfaceVisible".into(),
            _ => "other".into(),
        }
    }

    /// 🎭️ Drives `door` while answering its requests: the first raises `raised` blob loads, the last completion answers `last`.
    fn drive<T>(queue: &KernelRequestQueue, raised: u64, last: Vec<AppFrame>, door: impl Future<Output = T>) -> (T, Vec<String>) {
        let mut door = std::pin::pin!(door);
        let mut cx = Context::from_waker(Waker::noop());
        let mut seen = Vec::new();
        let mut last = Some(last);
        for _ in 0..TURNS {
            if let Poll::Ready(value) = door.as_mut().poll(&mut cx) {
                return (value, seen);
            }
            while let Some((request, slot)) = queue.try_next() {
                let KernelRequest::Exchange { event, .. } = request else { panic!("only event exchanges are expected") };
                seen.push(label(&event.into_event()));
                let effects = if seen.len() == 1 { (1..=raised).map(|req| Effect::BlobLoad { req: semio_framework::kernel::RequestId(req), hash: "0".repeat(64) }).collect() } else { Vec::new() };
                let frames = if seen.len() as u64 == raised + 1 { last.take().unwrap_or_default() } else { Vec::new() };
                slot.deliver(KernelOutcome::Exchanged(Ok(outcome(frames, effects))));
            }
        }
        panic!("the door never settled; requests: {seen:?}");
    }

    fn expected(event: &str, raised: u64) -> Vec<String> {
        let first = if event == "completed" { "completed:99".to_string() } else { event.to_string() };
        std::iter::once(first).chain((1..=raised).map(|req| format!("completed:{req}"))).collect()
    }

    #[test]
    fn every_door_serves_the_blob_effects_of_its_turn() {
        for row in fixture()["doors"].as_array().unwrap() {
            let (door, raised) = (row["door"].as_str().unwrap(), row["raised"].as_u64().unwrap());
            let queue = Arc::new(KernelRequestQueue::default());
            let client = KernelClient::scripted(queue.clone());
            let seen = match door {
                "completion" => {
                    let (answer, seen) = drive(&queue, raised, Vec::new(), deliver_extension_completion(&client, INSTANCE, 99, semio_framework::kernel::RequestOutcome::Ok(Vec::new())));
                    assert!(answer.expect("completion settles").requested_effects.is_empty());
                    seen
                }
                "remoteEdit" => {
                    let message = store::os_store::backbone::BackboneMessage::Ack { op_ids: vec!["edit".into()] };
                    let payload = store::os_spr::OpBinary::encode_op(&message).expect("backbone message encodes");
                    let (answer, seen) = drive(&queue, raised, Vec::new(), receive_document_backbone(&client, INSTANCE, "actor://document", payload));
                    assert!(answer.expect("remote edit settles").is_empty());
                    seen
                }
                "binding" => {
                    let (answer, seen) = drive(&queue, raised, Vec::new(), bind_document_backbone(&client, INSTANCE, 1, "actor://document"));
                    assert!(answer.is_err(), "the scripted guest sends no binding receipt");
                    seen
                }
                "surface" => {
                    let view = semio_framework_pack_json::from_json_str::<ViewModel>(r#"{"locale":"en","terminology":"native"}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("view context decodes");
                    let stop = vec![AppFrame::Error { in_reply_to: None, fault: Vec::new(), report: Vec::new() }];
                    let (answer, seen) = drive(&queue, raised, stop, render_with_document(&client, INSTANCE, "body", "body", &view, None, None));
                    assert!(answer.is_err(), "the completion turn's refusal reaches the caller");
                    seen
                }
                other => panic!("unknown door {other}"),
            };
            assert_eq!(seen, expected(row["event"].as_str().unwrap(), raised), "{door}");
        }
    }
    #[test]
    fn range_refusal_preserves_the_completion_turns_typed_page() {
        use semio_renderer_wgpu_kernel_protocol::{TypedOperationResultPage, TypedOperationResultToken};
        let queue = Arc::new(KernelRequestQueue::default());
        let client = KernelClient::scripted(queue.clone());
        let req = semio_framework::kernel::RequestId(42);
        let token = TypedOperationResultToken { receiver: INSTANCE, operation: 8, generation: 3, sequence: 0, attempt: 1 };
        let page = TypedOperationResultPage::try_copy_from(token, 10, b"typed-operation-complete").unwrap();
        let mut turn = outcome(Vec::new(), vec![Effect::CurrentByteRange { req, operation: 8, generation: 3, revision: [1; 32], url: format!("semio-blob:{}:17b", "ab".repeat(32)), offset: 0, length: 17 }]);
        {
            let mut work = std::pin::pin!(settle_guest_blobs(&client, INSTANCE, &mut turn));
            let mut cx = Context::from_waker(Waker::noop());
            loop {
                if let Poll::Ready(result) = work.as_mut().poll(&mut cx) { result.unwrap(); break; }
                while let Some((request, slot)) = queue.try_next() {
                    let KernelRequest::Exchange { event, .. } = request else { panic!("expected completion") };
                    assert!(matches!(event.into_event(), Event::Completed { req: actual, result: semio_framework::kernel::RequestOutcome::Err(_) } if actual == req));
                    let mut completion = outcome(Vec::new(), Vec::new());
                    completion.typed_results.push(page.clone());
                    slot.deliver(KernelOutcome::Exchanged(Ok(completion)));
                }
            }
        }
        assert_eq!(turn.typed_results.len(), 1);
        assert_eq!(turn.typed_results[0].token, token);
    }

}
