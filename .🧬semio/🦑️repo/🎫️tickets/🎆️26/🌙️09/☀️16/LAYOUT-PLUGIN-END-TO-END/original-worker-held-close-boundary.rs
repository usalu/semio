use std::sync::{Arc, Weak, Mutex, atomic::{AtomicBool, Ordering}};
use std::time::Duration;
use tokio::sync::{mpsc, oneshot, Notify};

const DOCUMENT_CHECK_IN_STALL_BOUND_MS: u64 = 10_000;
const ORIGINAL_PAGE_BYTES: usize = 16_384;
struct ArtifactFrontier;
struct SessionOriginalBinding;
struct SocketLiveLeaseV1;
struct AuthorityProgress;
struct AuthorityLimits;
impl AuthorityLimits { fn maximum() -> Self { Self } }
trait AuthorityOperationControl: Sync { fn now_ms(&self) -> u64; fn is_cancelled(&self) -> bool; fn report(&self, _: AuthorityProgress); }
struct OperationContext<'a>(&'a dyn AuthorityOperationControl);
impl<'a> OperationContext<'a> {
    fn stall_bounded(_: u64, _: AuthorityLimits, control: &'a dyn AuthorityOperationControl) -> Result<Self, AuthorityError> { Ok(Self(control)) }
    fn checkpoint(&self) -> Result<(), AuthorityError> { if self.0.is_cancelled() { Err(AuthorityError::Cancelled) } else { Ok(()) } }
}
#[derive(Debug)] enum AuthorityError { InvalidFrontier, BlobIntegrity(&'static str), Cancelled, Store(String) }
#[derive(Debug,PartialEq,Eq)] enum OriginalErrorCode { StaleFrontier, Corrupt, Canceled, Unavailable }
#[derive(Debug)] enum ServerFrame {
    OriginalMissing { request_id:u64, link_known:bool },
    OriginalOpened { request_id:u64, length:u64, hash:[u8;32] },
    OriginalPage { request_id:u64, offset:u64, bytes:Vec<u8> },
    OriginalProgress { request_id:u64, verified_bytes:u64, total_bytes:u64 },
    OriginalClosed { request_id:u64 },
    OriginalError { request_id:u64, code:OriginalErrorCode },
}
mod semio_hub_runtime { pub mod support { pub fn now_ms() -> i64 { 0 } } }
mod semio_framework_async { pub async fn yield_once() { tokio::task::yield_now().await; } }
struct CloseGate { entered:oneshot::Sender<()>, verdict:oneshot::Receiver<Result<(), &'static str>>, done:oneshot::Sender<()> }
struct HubState { gate:Mutex<Option<CloseGate>> }
enum ArtifactOriginalQueryResult { Available([u8;32]) }
struct Proof { binding:Arc<SessionOriginalBinding>, result:Option<ArtifactOriginalQueryResult> }
async fn query_session_original(_: &HubState, _: Weak<SocketLiveLeaseV1>, _: &ArtifactFrontier, _: &str, _:Arc<AtomicBool>, _: &OperationContext<'_>) -> Result<Proof,AuthorityError> {
    Ok(Proof { binding:Arc::new(SessionOriginalBinding), result:Some(ArtifactOriginalQueryResult::Available([1;32])) })
}
impl Proof {
    async fn open_payload(self, state:&HubState,_:&OperationContext<'_>,_:impl FnMut(u64,u64)) -> Result<Option<check_in::SessionOriginalSource>,AuthorityError> {
        Ok(Some(check_in::SessionOriginalSource(state.gate.lock().unwrap().take().unwrap())))
    }
}
mod check_in {
    use super::*;
    pub struct SessionOriginalSource(pub(super) CloseGate);
    pub struct Pages;
    impl Pages {
        pub fn page_count(&self) -> u8 { 0 }
        pub fn page(&self, _:u8) -> Option<&[u8]> { None }
        pub fn terminal_is_empty(&self) -> bool { true }
        pub fn close_step(&mut self) -> Result<(), &'static str> { Ok(()) }
    }
    impl SessionOriginalSource {
        pub fn length(&self) -> u64 { 1 }
        pub async fn read_page(&mut self, _: &HubState, _:u64, _:u32, _: &OperationContext<'_>) -> Result<Pages,AuthorityError> { panic!("no read should run") }
        pub async fn close(self) -> Result<(), &'static str> {
            self.0.entered.send(()).unwrap();
            let result = self.0.verdict.await.unwrap();
            self.0.done.send(()).unwrap();
            result
        }
    }
}
