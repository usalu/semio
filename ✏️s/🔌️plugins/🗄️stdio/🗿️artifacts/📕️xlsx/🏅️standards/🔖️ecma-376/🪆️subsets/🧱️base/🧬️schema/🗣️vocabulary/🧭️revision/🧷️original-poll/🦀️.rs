//! 🧷 Retains borrowed XML navigation inside one scheduler-polled pinned future.
use super::{MaterializedRevisionView, WorksheetChildRemoval, WorksheetRemovalView, WorksheetChildInsertion, WorksheetInsertionView, WorksheetCellReplacementView, XmlNode, XmlRevisionView, RevisionHashStream, stable::{StableRevisionStatus, StableRevisionView}, pages::SegmentedRevisionFrames, address::StableRevisionAddressCursor};
use std::{future::poll_fn, sync::Mutex, task::Poll};

enum BorrowedXml<'a> {
    Original(MaterializedRevisionView<'a>),
    Removed(WorksheetRemovalView<'a>),
    Inserted(WorksheetInsertionView<'a>),
    Replaced(WorksheetCellReplacementView<'a, WorksheetInsertionView<'a>>),
}
impl<'a> XmlRevisionView for BorrowedXml<'a> {
    type Node = &'a XmlNode;

    fn root(&self) -> Self::Node {
        match self { Self::Original(view) => view.root(), Self::Removed(view) => view.root(), Self::Inserted(view) => view.root(), Self::Replaced(view) => view.root() }
    }

    fn header(&self, node: Self::Node) -> (&XmlNode, Option<usize>) {
        match self { Self::Original(view) => view.header(node), Self::Removed(view) => view.header(node), Self::Inserted(view) => view.header(node), Self::Replaced(view) => view.header(node) }
    }

    fn child(&self, node: Self::Node, index: usize) -> Option<Self::Node> {
        match self { Self::Original(view) => view.child(node, index), Self::Removed(view) => view.child(node, index), Self::Inserted(view) => view.child(node, index), Self::Replaced(view) => view.child(node, index) }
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
    pub return_copy_bytes: usize,
    pub capacity_required: usize,
    pub release_required: usize,
}

impl RevisionPollTurn {
    /// 🎟 Takes only this turn's grants and clears the preceding receipts.
    pub fn take_grants(&mut self) -> (bool, usize, usize, usize) {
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

/// 🔗 Continues the caller's exact canonical stream inside the original source scope.
pub async fn poll_original_revision_seeded_guarded<S: Send + Sync, P: AsRef<[usize]> + Send + Sync>(
    snapshot: S, select: impl for<'a> FnOnce(&'a S) -> Option<&'a XmlNode> + Send, path: P,
    seed: RevisionHashStream, turns: &Mutex<RevisionPollTurn>, validate: impl Fn(&S) -> bool + Send,
) -> (S, P, RevisionResult) {
    poll_original_revision(snapshot, move |source| Ok(BorrowedXml::Original(MaterializedRevisionView::new(select(source).ok_or("revision root missing")?))), path, seed, turns, validate).await
}

/// 🔁 Streams the effective worksheet after one physical removal with the original lease kept alive.
pub async fn poll_original_removal_revision_seeded_guarded<S: Send + Sync, P: AsRef<[usize]> + Send + Sync>(
    snapshot: S, select: impl for<'a> FnOnce(&'a S) -> Option<&'a XmlNode> + Send, path: P,
    seed: RevisionHashStream, turns: &Mutex<RevisionPollTurn>, validate: impl Fn(&S) -> bool + Send,
    removal: WorksheetChildRemoval,
) -> (S, P, RevisionResult) {
    poll_original_revision(snapshot, move |source| WorksheetRemovalView::new(select(source).ok_or("revision root missing")?, removal).map(BorrowedXml::Removed), path, seed, turns, validate).await
}

/// ➕️ Streams one staged row or cell while the exact original owner remains pinned.
pub async fn poll_original_insertion_revision_seeded_guarded<S:Send+Sync,P:AsRef<[usize]>+Send+Sync>(
    snapshot:S,select:impl for<'a> FnOnce(&'a S)->Option<(&'a XmlNode,&'a XmlNode)>+Send,path:P,
    seed:RevisionHashStream,turns:&Mutex<RevisionPollTurn>,validate:impl Fn(&S)->bool+Send,
    insertion:WorksheetChildInsertion,
)->(S,P,RevisionResult) {
    poll_original_revision(snapshot, move |source| {
        let (root, inserted) = select(source).ok_or("revision root missing")?;
        WorksheetInsertionView::new(root, inserted, insertion).map(BorrowedXml::Inserted)
    }, path, seed, turns, validate).await
}

/// ⛓ Borrows the exact original worksheet and both successive native edit stages.
pub struct WorksheetReplacementSources<'a> {
    pub worksheet: &'a XmlNode,
    pub inserted: &'a XmlNode,
    pub expected: &'a XmlNode,
    pub replacement: &'a XmlNode,
}

/// 🧮 Streams the effective worksheet after an insertion and a subsequent exact cell replacement.
pub async fn poll_original_replaced_insertion_revision_seeded_guarded<S: Send + Sync, P: AsRef<[usize]> + Send + Sync>(
    snapshot: S, select: impl for<'a> FnOnce(&'a S) -> Option<WorksheetReplacementSources<'a>> + Send, path: P,
    seed: RevisionHashStream, turns: &Mutex<RevisionPollTurn>, validate: impl Fn(&S) -> bool + Send,
    insertion: WorksheetChildInsertion, replaced: [usize; 3],
) -> (S, P, RevisionResult) {
    poll_original_revision(snapshot, move |source| {
        let nodes = select(source).ok_or("revision root missing")?;
        let base = WorksheetInsertionView::new(nodes.worksheet, nodes.inserted, insertion)?;
        WorksheetCellReplacementView::new(base, replaced, nodes.expected, nodes.replacement).map(BorrowedXml::Replaced)
    }, path, seed, turns, validate).await
}

async fn poll_original_revision<S: Send + Sync, P: AsRef<[usize]> + Send + Sync>(
    snapshot: S, select: impl for<'a> FnOnce(&'a S) -> Result<BorrowedXml<'a>, &'static str> + Send, path: P,
    seed: RevisionHashStream, turns: &Mutex<RevisionPollTurn>, validate: impl Fn(&S) -> bool + Send,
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
        let Some((cursor, frames, hash, result)) = active.as_mut() else {
            if !funded { return Poll::Pending; }
            turn.copy_required = std::mem::size_of::<(StableRevisionAddressCursor<BorrowedXml<'_>, &[usize]>,
                SegmentedRevisionFrames<&XmlNode>, RevisionHashStream, Option<RevisionResult>)>();
            if copy < turn.copy_required { return Poll::Pending; }
            turn.work = 1;
            turn.copied = turn.copy_required;
            if turn.cancel { refused = Some("revision cancelled"); }
            else if !validate(&snapshot) { refused = Some("revision source authority changed"); }
            else {
                match select.take().expect("revision root selector used once")(&snapshot) {
                    Ok(view) => active = Some((StableRevisionAddressCursor::new(view, path.as_ref()),
                        SegmentedRevisionFrames::default(), seed, None)),
                    Err(error) => refused = Some(error),
                }
            }
            return Poll::Pending;
        };
        if !funded { return Poll::Pending; }
        let unfinished = result.as_ref().is_none_or(Result::is_ok);
        if unfinished && (turn.cancel || !validate(&snapshot)) {
            turn.copy_required = std::mem::size_of::<Option<RevisionResult>>()
                + if result.is_none() { cursor.begin_close_copy_bytes() + std::mem::size_of::<bool>() } else { 0 };
            if copy < turn.copy_required { return Poll::Pending; }
            if result.is_none() { cursor.begin_close(); frames.begin_close(); }
            *result = Some(Err(if turn.cancel { "revision cancelled" } else { "revision source authority changed" }));
            turn.work = 1;
            turn.copied = turn.copy_required;
            return Poll::Pending;
        }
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
        let close_bytes = cursor.begin_close_copy_bytes() + std::mem::size_of::<bool>()
            + std::mem::size_of::<Option<RevisionResult>>();
        let completed = match cursor.next_step_copy_bytes(frames) {
            Ok(0) => {
                let page_copy = frames.reserve_copy_bytes();
                turn.copy_required = page_copy.max(close_bytes);
                turn.capacity_required = frames.next_capacity_bytes();
                if copy < turn.copy_required || capacity < turn.capacity_required { return Poll::Pending; }
                if turn.capacity_required == 0 {
                    Some(Err("revision frame page demand is missing"))
                } else {
                    match frames.reserve_page(copy, capacity, &mut turn.page_allocation) {
                        Ok((copied, reserved)) => {
                            turn.work = 1;
                            turn.copied = copied;
                            turn.reserved = reserved;
                            None
                        }
                        Err(error) => Some(Err(error)),
                    }
                }
            }
            Ok(bytes) => {
                turn.copy_required = bytes + close_bytes;
                if copy < turn.copy_required { return Poll::Pending; }
                turn.copied = bytes;
                match cursor.advance(hash, frames, 1) {
                    Ok((work, StableRevisionStatus::Progress)) => { turn.work = work; None }
                    Ok((work, StableRevisionStatus::Complete)) => { turn.work = work; Some(Ok(*hash)) }
                    Ok((_, StableRevisionStatus::NeedFrames(_))) => Some(Err("revision frame quote changed")),
                    Err(error) => Some(Err(error)),
                }
            }
            Err(error) => {
                turn.copy_required = close_bytes;
                if copy < close_bytes { return Poll::Pending; }
                Some(Err(error))
            }
        };
        if let Some(completed) = completed {
            cursor.begin_close();
            frames.begin_close();
            *result = Some(completed);
            turn.work = 1;
            turn.copied += close_bytes;
        }
        Poll::Pending
    }).await;
    drop(active);
    (snapshot, path, result)
}
