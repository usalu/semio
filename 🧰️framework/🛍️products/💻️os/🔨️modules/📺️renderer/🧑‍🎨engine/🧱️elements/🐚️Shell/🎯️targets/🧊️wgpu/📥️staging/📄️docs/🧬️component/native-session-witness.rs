//! 🎫️ Revocable native originating-session witness for asynchronous file work.
use semio_framework_async::{CancelToken, Cancelled};

/// 🛂️ A read-only witness to one issued session incarnation.
#[derive(Clone)]
pub struct NativeSessionWitness(CancelToken);

impl NativeSessionWitness {
    /// 🔎️ Observes revocation before a native publication decision.
    pub fn is_live(&self) -> bool { !self.0.is_cancelled_now() }

    /// 🔔️ Resolves when this exact originating session is revoked.
    pub fn revoked(&self) -> Cancelled { self.0.cancelled() }
}

struct NativeSessionOwner(CancelToken);

impl NativeSessionOwner {
    fn new() -> Self { Self(CancelToken::root_now()) }
    fn capture(&self) -> NativeSessionWitness { NativeSessionWitness(self.0.clone()) }
}

impl Drop for NativeSessionOwner {
    fn drop(&mut self) { self.0.cancel_now(); }
}

/// 🧳️ Holds one independently revocable issuer for each shell session slot.
#[derive(Default)]
pub struct NativeSessionRegistry {
    primary: Option<NativeSessionOwner>,
    hosted: Option<NativeSessionOwner>,
}

impl NativeSessionRegistry {
    pub(super) fn replace_primary(&mut self, present: bool) { self.primary = present.then(NativeSessionOwner::new); }
    pub(super) fn replace_hosted(&mut self, present: bool) { self.hosted = present.then(NativeSessionOwner::new); }
    pub(super) fn capture_primary(&self) -> Option<NativeSessionWitness> { self.primary.as_ref().map(NativeSessionOwner::capture) }
    pub(super) fn capture_hosted(&self) -> Option<NativeSessionWitness> { self.hosted.as_ref().map(NativeSessionOwner::capture) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn replacement_and_retirement_revoke_only_the_exact_incarnation() {
        let mut registry=NativeSessionRegistry::default();
        assert!(registry.capture_primary().is_none());
        registry.replace_primary(true);
        registry.replace_hosted(true);
        let old=registry.capture_primary().unwrap();
        let other=registry.capture_hosted().unwrap();
        let rows: Vec<_> = include_str!("native-session-witness.csv").lines().skip(1).map(|row|row.split(',').collect::<Vec<_>>()).collect();
        let check = |row:&Vec<&str>, old:bool, host:bool, next:bool| {
            assert_eq!([old,host,next],[row[1]=="1",row[2]=="1",row[3]=="1"],"{}",row[0]);
        };
        check(&rows[0],old.is_live(),other.is_live(),false);
        use std::{future::Future, sync::{Arc,atomic::{AtomicUsize,Ordering}}, task::{Context,Poll,Wake,Waker}};
        struct Counter(AtomicUsize);
        impl Wake for Counter { fn wake(self:Arc<Self>) { self.0.fetch_add(1,Ordering::SeqCst); } fn wake_by_ref(self:&Arc<Self>) { self.0.fetch_add(1,Ordering::SeqCst); } }
        let count=Arc::new(Counter(AtomicUsize::new(0)));
        let waker=Waker::from(Arc::clone(&count));
        let mut cx=Context::from_waker(&waker);
        let mut revoked=Box::pin(old.revoked());
        assert!(matches!(revoked.as_mut().poll(&mut cx),Poll::Pending));
        registry.replace_primary(true);
        assert!(count.0.load(Ordering::SeqCst)>0);
        assert!(matches!(revoked.as_mut().poll(&mut cx),Poll::Ready(())));
        let next=registry.capture_primary().unwrap();
        check(&rows[1],old.is_live(),other.is_live(),next.is_live());
        registry.replace_hosted(false);
        check(&rows[2],old.is_live(),other.is_live(),next.is_live());
        drop(registry);
        check(&rows[3],old.is_live(),other.is_live(),next.is_live());
    }
}
