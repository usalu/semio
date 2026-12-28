//! 📦️ Retains one accepted archive until its exact asynchronous folder write is acknowledged.

/// 🪪️ A write is addressed to one document opening and one monotonically numbered attempt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArchiveWriteToken {
    pub document_id: String,
    pub client_instance_id: String,
    pub sequence: u64,
}

/// 📦️ One archive write and its retained authority. A refused write stays available for retry.
pub struct ArchiveWriteOwner {
    document_id: String,
    client_instance_id: String,
    maximum_bytes: usize,
    sequence: u64,
    held: Option<Vec<u8>>,
    running: bool,
}

impl ArchiveWriteOwner {
    pub fn new(document_id: String, client_instance_id: String, maximum_bytes: usize) -> Option<Self> {
        if document_id.is_empty() || client_instance_id.is_empty() || maximum_bytes == 0 { return None; }
        Some(Self { document_id, client_instance_id, maximum_bytes, sequence: 0, held: None, running: false })
    }

    /// 📥️ Takes custody without replacing an earlier unacknowledged archive.
    pub fn admit(&mut self, archive: Vec<u8>) -> Result<(), Vec<u8>> {
        if archive.is_empty() || archive.len() > self.maximum_bytes || self.held.is_some() { return Err(archive); }
        self.held = Some(archive);
        Ok(())
    }

    /// 🚀️ Lends a copy to one asynchronous write while the accepted bytes remain owned here.
    pub fn begin(&mut self) -> Option<(ArchiveWriteToken, Vec<u8>)> {
        if self.running { return None; }
        let next = self.sequence.checked_add(1)?;
        let bytes = self.held.as_ref()?.clone();
        self.sequence = next;
        self.running = true;
        Some((ArchiveWriteToken { document_id: self.document_id.clone(), client_instance_id: self.client_instance_id.clone(), sequence: next }, bytes))
    }

    /// 🎟️ Releases bytes only for this owner's acknowledged attempt; refusal leaves them held.
    pub fn finish(&mut self, token: &ArchiveWriteToken, acknowledged: bool) -> bool {
        if !self.running || token.document_id != self.document_id || token.client_instance_id != self.client_instance_id || token.sequence != self.sequence { return false; }
        self.running = false;
        if acknowledged { self.held = None; }
        true
    }

    pub fn pending(&self) -> bool { self.held.is_some() }

    /// 🌉️ Drives one injected folder write; cancellation or refusal retains the accepted archive.
    pub async fn write_once<F, Fut>(&mut self, write: F) -> Option<bool>
    where F: FnOnce(ArchiveWriteToken, Vec<u8>) -> Fut, Fut: std::future::Future<Output = bool> {
        let (token, bytes) = self.begin()?;
        let mut attempt = WriteAttempt { owner: self, token, finished: false };
        let acknowledged = write(attempt.token.clone(), bytes).await;
        attempt.owner.finish(&attempt.token, acknowledged);
        attempt.finished = true;
        Some(acknowledged)
    }
}

struct WriteAttempt<'a> { owner: &'a mut ArchiveWriteOwner, token: ArchiveWriteToken, finished: bool }

impl Drop for WriteAttempt<'_> {
    fn drop(&mut self) {
        if !self.finished { self.owner.finish(&self.token, false); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refused_and_stale_answers_never_release_the_accepted_archive() {
        let mut owner = ArchiveWriteOwner::new("doc".into(), "client".into(), 16).unwrap();
        owner.admit(vec![1, 2, 3]).unwrap();
        let (first, bytes) = owner.begin().unwrap();
        assert_eq!(bytes, vec![1, 2, 3]);
        assert_eq!(owner.admit(vec![4]), Err(vec![4]));
        assert!(!owner.finish(&ArchiveWriteToken { client_instance_id: "other".into(), ..first.clone() }, true));
        assert!(owner.finish(&first, false));
        assert!(owner.pending());
        let (retry, bytes) = owner.begin().unwrap();
        assert_eq!(bytes, vec![1, 2, 3]);
        assert!(!owner.finish(&first, true));
        assert!(owner.finish(&retry, true));
        assert!(!owner.pending());
    }

    #[test]
    fn cancelled_async_write_retains_bytes_for_retry() {
        use std::{future::{pending, Future}, task::{Context, Poll, Waker}};
        let mut owner = ArchiveWriteOwner::new("doc".into(), "client".into(), 16).unwrap();
        owner.admit(vec![1, 2, 3]).unwrap();
        let mut write = Box::pin(owner.write_once(|_, _| pending()));
        let mut cx = Context::from_waker(Waker::noop());
        assert!(matches!(write.as_mut().poll(&mut cx), Poll::Pending));
        drop(write);
        assert!(owner.pending());
        assert_eq!(owner.begin().unwrap().1, vec![1, 2, 3]);
    }

    #[test]
    fn async_port_refusal_retains_then_acknowledgement_releases() {
        use std::{future::{ready, Future}, task::{Context, Poll, Waker}};
        let mut owner = ArchiveWriteOwner::new("doc".into(), "client".into(), 16).unwrap();
        owner.admit(vec![1, 2, 3]).unwrap();
        let mut cx = Context::from_waker(Waker::noop());
        let mut refused = Box::pin(owner.write_once(|_, _| ready(false)));
        assert_eq!(refused.as_mut().poll(&mut cx), Poll::Ready(Some(false)));
        drop(refused);
        assert!(owner.pending());
        let mut persisted = Vec::new();
        let mut accepted = Box::pin(owner.write_once(|token, bytes| { assert_eq!(token.client_instance_id, "client"); persisted = bytes; ready(true) }));
        assert_eq!(accepted.as_mut().poll(&mut cx), Poll::Ready(Some(true)));
        drop(accepted);
        assert_eq!(persisted, vec![1, 2, 3]);
        assert!(!owner.pending());
    }
}
