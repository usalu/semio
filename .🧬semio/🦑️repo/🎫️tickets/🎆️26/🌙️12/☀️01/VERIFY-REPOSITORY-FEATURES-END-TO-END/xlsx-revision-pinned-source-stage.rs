//! 🧷 Retains borrowed XML navigation inside one scheduler-polled pinned future.
use super::{XmlNode, XmlRevisionView, RevisionHashStream, stable::{StableRevisionStatus, StableRevisionView}, pages::SegmentedRevisionFrames, address::StableRevisionAddressCursor};
use std::{future::poll_fn, sync::{Arc, Mutex}, task::Poll};

struct BorrowedXml<'a>(&'a XmlNode);
impl<'a> XmlRevisionView for BorrowedXml<'a> {
    type Node = &'a XmlNode;

    fn root(&self) -> Self::Node { self.0 }
    fn header(&self, node: Self::Node) -> (&XmlNode, Option<usize>) {
        (node, match node { XmlNode::Element { children, .. } => Some(children.len()), _ => None })
    }
    fn child(&self, node: Self::Node, index: usize) -> Option<Self::Node> {
        match node { XmlNode::Element { children, .. } => children.get(index), _ => None }
    }
}
impl StableRevisionView for BorrowedXml<'_> {}

/// 🎟️ Carries one admitted scheduler poll and the work and storage receipts.
#[derive(Default)]
pub struct RevisionPollTurn {
    pub funded: bool,
    pub cancel: bool,
    pub copy_bytes: usize,
    pub capacity_bytes: usize,
    pub release_bytes: usize,
    pub work: usize,
    pub copied: usize,
    pub reserved: usize,
    pub page_allocation: Option<usize>,
    pub released: usize,
    pub copy_required: usize,
    pub capacity_required: usize,
    pub release_required: usize,
}

impl RevisionPollTurn {
    fn take_grants(&mut self) -> (bool, usize, usize, usize) {
        self.work = 0;
        self.copied = 0;
        self.reserved = 0;
        self.page_allocation = None;
        self.released = 0;
        self.copy_required = 0;
        self.capacity_required = 0;
        self.release_required = 0;
        (std::mem::take(&mut self.funded), std::mem::take(&mut self.copy_bytes),
            std::mem::take(&mut self.capacity_bytes), std::mem::take(&mut self.release_bytes))
    }

    fn finish<S, P>(&mut self, copy: usize, result: RevisionResult) -> Poll<RevisionResult> {
        self.copy_required = std::mem::size_of::<(S, P, RevisionResult)>();
        if copy < self.copy_required { return Poll::Pending; }
        self.work = 1;
        self.copied = self.copy_required;
        Poll::Ready(result)
    }
}

type RevisionResult = Result<RevisionHashStream, &'static str>;

/// 🧮 Drives revision hashing and cancellation over nested XML inside the checked original owner.
pub async fn poll_original_revision_guarded<S: Send + Sync>(
    snapshot: S, select: impl for<'a> FnOnce(&'a S) -> Option<&'a XmlNode> + Send, path: Arc<[usize]>,
    turns: Arc<Mutex<RevisionPollTurn>>, validate: impl Fn(&S) -> bool + Send,
) -> (S, Arc<[usize]>, RevisionResult) {
    poll_original_revision_seeded_guarded(snapshot, select, path, RevisionHashStream::default(), turns, validate).await
}

/// 🔗 Continues the caller's exact canonical stream inside the original source scope.
pub async fn poll_original_revision_seeded_guarded<S: Send + Sync, P: AsRef<[usize]> + Send + Sync>(
    snapshot: S, select: impl for<'a> FnOnce(&'a S) -> Option<&'a XmlNode> + Send, path: P,
    seed: RevisionHashStream, turns: Arc<Mutex<RevisionPollTurn>>, validate: impl Fn(&S) -> bool + Send,
) -> (S, P, RevisionResult) {
    let mut select = Some(select);
    let mut active = None;
    let mut refused = None;
    let result = poll_fn(|_| {
        let mut turn = turns.lock().expect("single original revision driver");
        let (funded, copy, capacity, release) = turn.take_grants();
        if let Some(error) = refused {
            if !funded { return Poll::Pending; }
            let reason = if turn.cancel { "revision cancelled" } else { error };
            return turn.finish::<S, P>(copy, Err(reason));
        }
        let Some((cursor, frames, hash, requesting_page, result)) = active.as_mut() else {
            if !funded { return Poll::Pending; }
            turn.copy_required = std::mem::size_of::<(StableRevisionAddressCursor<BorrowedXml<'_>, &[usize]>,
                SegmentedRevisionFrames<&XmlNode>, RevisionHashStream, bool, Option<RevisionResult>)>();
            if copy < turn.copy_required { return Poll::Pending; }
            turn.work = 1;
            turn.copied = turn.copy_required;
            if turn.cancel { refused = Some("revision cancelled"); }
            else if !validate(&snapshot) { refused = Some("revision source authority changed"); }
            else if let Some(root) = select.take().expect("revision root selector used once")(&snapshot) {
                active = Some((StableRevisionAddressCursor::new(BorrowedXml(root), path.as_ref()),
                    SegmentedRevisionFrames::default(), seed, false, None));
            } else { refused = Some("revision root missing"); }
            return Poll::Pending;
        };
        let invalid = funded && result.as_ref().is_none_or(Result::is_ok) && !validate(&snapshot);
        if turn.cancel || invalid {
            if result.is_none() { cursor.begin_close(); frames.begin_close(); }
            *result = Some(Err(if turn.cancel { "revision cancelled" } else { "revision source authority changed" }));
        }
        if !funded { return Poll::Pending; }
        let release_required = frames.next_release_bytes();
        if release_required > 0 {
            turn.copy_required = frames.release_copy_bytes();
            turn.release_required = release_required;
            let (copied, released) = frames.release_page(copy, release);
            if released > 0 { turn.work = 1; turn.copied = copied; turn.released = released; }
            return Poll::Pending;
        }
        if let Some(completed) = result.as_ref() {
            if let Some(required) = cursor.next_close_bytes(frames).expect("revision close was begun") {
                turn.copy_required = required;
                let mut retired = None;
                let (work, copied) = cursor.close_one(frames, 1, copy, &mut retired)
                    .expect("revision frames belong to this original source");
                turn.work = work;
                turn.copied = copied;
                return Poll::Pending;
            }
            return turn.finish::<S, P>(copy, *completed);
        }
        if *requesting_page {
            turn.copy_required = frames.reserve_copy_bytes();
            turn.capacity_required = frames.next_capacity_bytes();
            match frames.reserve_page(copy, capacity, &mut turn.page_allocation) {
                Ok((copied, reserved)) if reserved > 0 => {
                    *requesting_page = false;
                    turn.work = 1;
                    turn.copied = copied;
                    turn.reserved = reserved;
                }
                Ok(_) => {}
                Err(error) => {
                    *requesting_page = false;
                    turn.work = 1;
                    cursor.begin_close();
                    frames.begin_close();
                    *result = Some(Err(error));
                }
            }
            return Poll::Pending;
        }
        turn.copy_required = match cursor.next_frame_copy_bytes(frames) {
            Ok(bytes) => bytes,
            Err(error) => {
                cursor.begin_close();
                frames.begin_close();
                *result = Some(Err(error));
                turn.work = 1;
                return Poll::Pending;
            }
        };
        if copy < turn.copy_required { return Poll::Pending; }
        let completed = match cursor.advance(hash, frames, 1) {
            Ok((work, StableRevisionStatus::Progress)) => { turn.work = work; None }
            Ok((work, StableRevisionStatus::Complete)) => { turn.work = work; Some(Ok(*hash)) }
            Ok((_, StableRevisionStatus::NeedFrames(_))) => { *requesting_page = true; None }
            Err(error) => { turn.work = 1; Some(Err(error)) }
        };
        if turn.work > 0 { turn.copied = turn.copy_required; }
        if completed.is_some() {
            cursor.begin_close();
            frames.begin_close();
            *result = completed;
        }
        Poll::Pending
    }).await;
    drop(active);
    (snapshot, path, result)
}
