use super::*;

/// ⏳️ A busy-loop `block_on` for the small, always-immediately-ready futures `BodyReader`'s
/// `Poll` variant produces — mirrors `📮️requests/🦀️.rs`'s own `futures_test_waker`
/// idiom (`Waker::noop()`), since nothing here ever actually parks.
// 🚫️async: E5 executor bridge (test-only, R4 clause 5) — a bare `fn` is the whole point: this
// IS the sync/async bridge test bodies call into, so it cannot itself be `async fn`.
fn block_on<T>(future: impl std::future::Future<Output = T>) -> T {
    use std::task::{Context, Waker};
    let waker = Waker::noop();
    let mut cx = Context::from_waker(waker);
    let mut future = Box::pin(future);
    loop {
        if let std::task::Poll::Ready(value) = future.as_mut().poll(&mut cx) {
            return value;
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn poll_backed_reader_yields_the_whole_buffer_then_ends() {
    let mut reader = BodyReader::poll_buffered(b"hello world".to_vec()).await;
    let chunk = block_on(reader.next_chunk());
    assert_eq!(chunk, Some(b"hello world".to_vec()));
    let end = block_on(reader.next_chunk());
    assert_eq!(end, None, "a second next_chunk() call must observe end-of-body, not repeat the buffer");
}

