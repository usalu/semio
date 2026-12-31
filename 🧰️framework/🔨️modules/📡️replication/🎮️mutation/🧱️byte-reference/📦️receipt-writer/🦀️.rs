//! 📦️ A source-bound, receipt-gated incremental writer of the existing byte tree.
use super::{ByteReference, BYTE_CHUNK_BYTES, BYTE_FILE_MAXIMUM_BYTES, BYTE_NODE_CHILDREN};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError};
use semio_framework_value::retained_clone::OriginalSourceTurnIssuerIdentity;

const TURN_BYTES: usize = 256;
const TOP_BYTES: usize = ((BYTE_FILE_MAXIMUM_BYTES as usize + BYTE_CHUNK_BYTES * BYTE_NODE_CHILDREN - 1) / (BYTE_CHUNK_BYTES * BYTE_NODE_CHILDREN)) * 32;

/// 🪜️ The next independently funded action, or a host receipt that must settle first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ByteTreeReceiptAction { Append(usize), Hash(usize), Link, Seal, AwaitReceipt, Ready, Cancelled }

/// 📏️ Physical and semantic authority for one complete action.
#[derive(Clone, Copy, Debug)]
pub struct ByteTreeReceiptQuote { pub action: ByteTreeReceiptAction, pub demand: RetirementDemand, pub work: u64 }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Target { Chunk, Node, Root }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State { Open, Hash(Target, usize, bool), Waiting(Target, [u8; 32], bool), Done([u8; 32]), Cancelled }

/// 🪢️ Retains each original blob until its exact external receipt is settled.
pub struct ByteTreeReceiptWriter {
    issuer: OriginalSourceTurnIssuerIdentity,
    chunk: [u8; BYTE_CHUNK_BYTES],
    chunk_len: usize,
    nodes: [u8; BYTE_CHUNK_BYTES],
    node_len: usize,
    top: [u8; TOP_BYTES],
    top_len: usize,
    total: u64,
    carry_leaf: Option<[u8; 32]>,
    carry_node: Option<[u8; 32]>,
    hasher: semio_framework_hash::Hasher,
    finishing: bool,
    state: State,
}

fn invalid(message: &'static str) -> ValueError { ValueError::invariant(message) }
fn demand(bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() } }
fn progress(d: RetirementDemand) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: d.copy_bytes, ..Default::default() } }

impl ByteTreeReceiptWriter {
    /// 📏️ Quotes the complete fixed owner initialization and move.
    pub fn admission_quote() -> (RetirementDemand, u64) { (demand(std::mem::size_of::<Self>()), std::mem::size_of::<Self>() as u64) }
    /// 📬️ Quotes acknowledgement of one already-issued blob.
    pub fn receipt_quote() -> (RetirementDemand, u64) { (demand(std::mem::size_of::<State>() + 2 * std::mem::size_of::<Option<[u8; 32]>>() + 3 * std::mem::size_of::<usize>()), 1) }
    /// ✅️ Quotes the finalization flag.
    pub fn finish_quote() -> (RetirementDemand, u64) { (demand(std::mem::size_of::<bool>()), 1) }
    /// 🛑️ Quotes cancellation or reclaim metadata.
    pub fn control_quote() -> (RetirementDemand, u64) { (demand(std::mem::size_of::<State>()), 1) }

    /// 🌱️ Creates the fixed bounded owner only after its complete physical move is funded.
    pub fn admit(effect: &mut RetainedAllocationEffect<'_>) -> Result<(Option<Self>, RetainedCloneProgress), ValueError> {
        let issuer = effect.work_source_turn().ok_or_else(|| invalid("byte tree requires its original Source"))?.issuer();
        let (d, work) = Self::admission_quote();
        if !effect.funds(d, work)? { return Ok((None, Default::default())); }
        if !effect.performed(work)? { return Err(invalid("byte tree admission is unfunded")); }
        Ok((Some(Self { issuer, chunk: [0; BYTE_CHUNK_BYTES], chunk_len: 0, nodes: [0; BYTE_CHUNK_BYTES], node_len: 0, top: [0; TOP_BYTES], top_len: 0, total: 0, carry_leaf: None, carry_node: None, hasher: semio_framework_hash::Hasher::new(), finishing: false, state: State::Open }), progress(d)))
    }

    fn validate(&self, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        if effect.work_source_turn().is_none_or(|turn| turn.issuer() != self.issuer) { return Err(invalid("byte tree original Source changed")); }
        Ok(())
    }
    fn data(&self, target: Target) -> &[u8] { match target { Target::Chunk => &self.chunk[..self.chunk_len], Target::Node => &self.nodes[..self.node_len], Target::Root => &self.top[..self.top_len] } }

    /// 📐️ Quotes the next action without moving source bytes or creating a host request.
    pub fn quote(&self, input: usize) -> ByteTreeReceiptQuote {
        let (action, bytes, work) = match self.state {
            State::Waiting(..) => (ByteTreeReceiptAction::AwaitReceipt, 0, 0),
            State::Done(..) => (ByteTreeReceiptAction::Ready, 0, 0),
            State::Cancelled => (ByteTreeReceiptAction::Cancelled, 0, 0),
            State::Hash(target, at, _) => { let n = (self.data(target).len() - at).min(TURN_BYTES); (ByteTreeReceiptAction::Hash(n), std::mem::size_of::<semio_framework_hash::Hasher>() + std::mem::size_of::<State>(), n as u64 + 1) },
            State::Open if self.carry_node.is_some() || self.carry_leaf.is_some() => {
                if self.carry_node.is_none() && self.node_len == BYTE_CHUNK_BYTES {
                    (ByteTreeReceiptAction::Link, std::mem::size_of::<State>() + std::mem::size_of::<semio_framework_hash::Hasher>(), std::mem::size_of::<semio_framework_hash::Hasher>() as u64)
                } else {
                    (ByteTreeReceiptAction::Link, 32 + std::mem::size_of::<usize>() + std::mem::size_of::<Option<[u8; 32]>>(), 32)
                }
            },
            State::Open if self.finishing && self.chunk_len == 0 && self.total <= BYTE_CHUNK_BYTES as u64 && self.node_len == 32 && self.top_len == 0 => (ByteTreeReceiptAction::Seal, std::mem::size_of::<State>(), 1),
            State::Open if self.finishing || (input > 0 && self.chunk_len == BYTE_CHUNK_BYTES) => (ByteTreeReceiptAction::Seal, std::mem::size_of::<semio_framework_hash::Hasher>() + std::mem::size_of::<State>(), std::mem::size_of::<semio_framework_hash::Hasher>() as u64),
            State::Open => { let n = input.min(TURN_BYTES).min(BYTE_CHUNK_BYTES - self.chunk_len); (ByteTreeReceiptAction::Append(n), n + std::mem::size_of::<usize>() + std::mem::size_of::<u64>(), n as u64) },
        };
        ByteTreeReceiptQuote { action, demand: if work == 0 { Default::default() } else { demand(bytes) }, work }
    }

    /// ⏭️ Performs at most one quoted append, hash fragment, link or seal action.
    pub fn step(&mut self, input: &[u8], effect: &mut RetainedAllocationEffect<'_>) -> Result<(usize, RetainedCloneProgress), ValueError> {
        self.validate(effect)?;
        if self.finishing && !input.is_empty() { return Err(invalid("byte tree is finishing")); }
        if (input.len() as u64) > BYTE_FILE_MAXIMUM_BYTES.saturating_sub(self.total) { return Err(invalid("byte tree input exceeds its extent")); }
        let q = self.quote(input.len());
        if q.work == 0 || !effect.funds(q.demand, q.work)? { return Ok((0, Default::default())); }
        if !effect.performed(q.work)? { return Err(invalid("byte tree action is unfunded")); }
        let mut used = 0;
        match q.action {
            ByteTreeReceiptAction::Append(n) => { self.chunk[self.chunk_len..self.chunk_len + n].copy_from_slice(&input[..n]); self.chunk_len += n; self.total += n as u64; used = n; },
            ByteTreeReceiptAction::Hash(n) => {
                let State::Hash(target, at, root) = self.state else { return Err(invalid("byte tree hash state changed")); };
                let end = at + n;
                match target { Target::Chunk => self.hasher.update(&self.chunk[at..end]), Target::Node => self.hasher.update(&self.nodes[at..end]), Target::Root => self.hasher.update(&self.top[at..end]) };
                if end == self.data(target).len() { self.state = State::Waiting(target, *self.hasher.finalize().as_bytes(), root); }
                else { self.state = State::Hash(target, end, root); }
            },
            ByteTreeReceiptAction::Link => {
                if let Some(hash) = self.carry_node.take() {
                    if self.top_len + 32 > TOP_BYTES { return Err(invalid("byte tree top extent overflow")); }
                    self.top[self.top_len..self.top_len + 32].copy_from_slice(&hash); self.top_len += 32;
                } else if self.node_len == BYTE_CHUNK_BYTES {
                    self.hasher = semio_framework_hash::Hasher::new(); self.state = State::Hash(Target::Node, 0, false);
                } else if let Some(hash) = self.carry_leaf.take() {
                    self.nodes[self.node_len..self.node_len + 32].copy_from_slice(&hash); self.node_len += 32;
                }
            },
            ByteTreeReceiptAction::Seal => {
                if self.finishing && self.chunk_len == 0 && self.total <= BYTE_CHUNK_BYTES as u64 && self.node_len == 32 && self.top_len == 0 {
                    let mut root = [0; 32]; root.copy_from_slice(&self.nodes[..32]); self.state = State::Done(root);
                    return Ok((0, progress(q.demand)));
                }
                let (target, root) = if self.chunk_len > 0 { (Target::Chunk, self.finishing && self.node_len == 0 && self.top_len == 0) }
                    else if self.node_len > 0 { (Target::Node, self.top_len == 0) }
                    else if self.top_len > 0 { (Target::Root, true) }
                    else { return Err(invalid("empty byte tree cannot be sealed")); };
                self.hasher = semio_framework_hash::Hasher::new(); self.state = State::Hash(target, 0, root);
            },
            _ => return Err(invalid("byte tree action cannot advance")),
        }
        Ok((used, progress(q.demand)))
    }

    /// ✅️ Starts finalization once all offered input has been consumed.
    pub fn finish(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        self.validate(effect)?;
        if self.finishing || self.total == 0 || !matches!(self.state, State::Open) || self.carry_leaf.is_some() || self.carry_node.is_some() { return Err(invalid("byte tree cannot finish now")); }
        let d = Self::finish_quote().0;
        if !effect.funds(d, 1)? { return Ok(Default::default()); }
        if !effect.performed(1)? { return Err(invalid("byte tree finish is unfunded")); }
        self.finishing = true; Ok(progress(d))
    }

    /// 📤️ Borrows the one completed blob until its correlated host response arrives.
    pub fn pending(&self) -> Option<([u8; 32], &[u8])> { if let State::Waiting(target, hash, _) = self.state { Some((hash, self.data(target))) } else { None } }

    /// 📬️ Accepts only the exact settled address; the caller authenticates the host response.
    pub fn acknowledge(&mut self, address: [u8; 32], effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        self.validate(effect)?;
        let State::Waiting(target, hash, root) = self.state else { return Err(invalid("byte tree receipt is absent")); };
        if hash != address { return Err(invalid("byte tree receipt changed address")); }
        let d = Self::receipt_quote().0;
        if !effect.funds(d, 1)? { return Ok(Default::default()); }
        if !effect.performed(1)? { return Err(invalid("byte tree receipt is unfunded")); }
        match target { Target::Chunk => self.chunk_len = 0, Target::Node => self.node_len = 0, Target::Root => self.top_len = 0 };
        if root { self.state = State::Done(hash); }
        else { match target { Target::Chunk => self.carry_leaf = Some(hash), Target::Node => self.carry_node = Some(hash), Target::Root => return Err(invalid("byte tree root is not final")) }; self.state = State::Open; }
        Ok(progress(d))
    }

    /// 🔗️ The canonical reference is available only after its root receipt settled.
    pub fn reference(&self) -> Option<ByteReference> { if let State::Done(root) = self.state { Some(ByteReference { root, byte_size: self.total }) } else { None } }

    /// ♻️ The owner can enter controlled retirement only after completion or cancellation.
    pub fn terminal_is_empty(&self) -> bool { matches!(self.state, State::Done(..) | State::Cancelled) }

    /// 🛑️ Cancels only after an in-flight host receipt has been settled or reclaimed by its owner.
    pub fn cancel(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        self.validate(effect)?;
        if matches!(self.state, State::Waiting(..)) { return Err(invalid("byte tree receipt must settle before cancellation")); }
        let d = Self::control_quote().0;
        if !effect.funds(d, 1)? { return Ok(Default::default()); }
        if !effect.performed(1)? { return Err(invalid("byte tree cancellation is unfunded")); }
        self.state = State::Cancelled; Ok(progress(d))
    }

    /// ♻️ Withdraws a blob only after its host request has been cancelled and reclaimed.
    pub fn abandon(&mut self, address: [u8; 32], effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        self.validate(effect)?;
        let State::Waiting(_, hash, _) = self.state else { return Err(invalid("byte tree receipt is absent")); };
        if hash != address { return Err(invalid("byte tree reclaimed address changed")); }
        let d = Self::control_quote().0;
        if !effect.funds(d, 1)? { return Ok(Default::default()); }
        if !effect.performed(1)? { return Err(invalid("byte tree reclaim is unfunded")); }
        self.state = State::Cancelled; Ok(progress(d))
    }
}

impl semio_framework_value::retirement::RetireOwned for ByteTreeReceiptWriter {
    type RetirementCursor = semio_framework_value::retirement::Leaf<Self>;
    fn retirement_ready(&self) -> bool { self.terminal_is_empty() }
    fn retirement_seed(self) -> Self::RetirementCursor {
        assert!(matches!(self.state, State::Done(..) | State::Cancelled), "byte tree must settle its receipts before retirement");
        semio_framework_value::retirement::leaf(self)
    }
    fn retirement_birth_bytes(&self) -> Option<usize> { matches!(self.state, State::Done(..) | State::Cancelled).then_some(semio_framework_value::retirement::leaf_birth_bytes::<Self>()) }
    fn retirement_cold_bytes(&self) -> Option<usize> { None }
    fn controlled_retirement_supported() -> bool { true }
    fn retirement_element_copy_bytes() -> usize { std::mem::size_of::<Self>() }
}
