//! 🌳 Ticket-local resumable radix membership over an explicitly admitted node owner.
#[derive(Clone, Copy, Default, Debug)]
pub struct Node { pub children: [Option<usize>; 2] }
#[derive(Clone, Copy, Default)]
pub struct Grant { pub work: u64, pub capacity: usize, pub release: usize }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reply<T> { Pending, Ready(T) }
/// 🧱 Each operation must account for its own actual work, allocation and release before mutation.
pub trait NodeOwner {
    type Error;
    type Control<'a>;
    fn admit(&mut self, control: &mut Self::Control<'_>) -> Result<bool, Self::Error>;
    fn read(&mut self, index: usize, control: &mut Self::Control<'_>) -> Result<Reply<Node>, Self::Error>;
    fn append(&mut self, node: Node, control: &mut Self::Control<'_>) -> Result<Reply<usize>, Self::Error>;
    fn link(&mut self, index: usize, side: usize, child: usize, control: &mut Self::Control<'_>) -> Result<Reply<()>, Self::Error>;
    fn close_step(&mut self, control: &mut Self::Control<'_>) -> Result<Reply<()>, Self::Error>;
    fn terminal_is_empty(&self) -> bool;
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step { Pending, Progress, Inserted, Present, Closed }
#[derive(Clone, Copy)]
enum Phase { Idle, Root, Walk { index: usize, remaining: u32 }, Allocate { parent: usize, side: usize, remaining: u32 }, Link { parent: usize, side: usize, child: usize, remaining: u32 }, Closing, Closed }
/// 🧭 A pending child remains owned by storage until its parent link is admitted or close drains it.
pub struct RadixMembership<S: NodeOwner> { storage: S, root: Option<usize>, key: usize, phase: Phase }
impl<S: NodeOwner> RadixMembership<S> {
    pub fn new(storage: S) -> Self { Self { storage, root: None, key: 0, phase: Phase::Idle } }
    pub fn begin(&mut self, key: usize) -> bool {
        if !matches!(self.phase, Phase::Idle) { return false; }
        self.key = key;
        self.phase = match self.root { Some(index) => Phase::Walk { index, remaining: usize::BITS }, None => Phase::Root };
        true
    }
    pub fn step(&mut self, control: &mut S::Control<'_>) -> Result<Step, S::Error> {
        if !self.storage.admit(control)? { return Ok(Step::Pending); }
        match self.phase {
            Phase::Idle => Ok(Step::Pending),
            Phase::Root => match self.storage.append(Node::default(), control)? {
                Reply::Pending => Ok(Step::Pending),
                Reply::Ready(index) => { self.root = Some(index); self.phase = Phase::Walk { index, remaining: usize::BITS }; Ok(Step::Progress) }
            },
            Phase::Walk { index, remaining } => {
                if remaining == 0 { self.phase = Phase::Idle; return Ok(Step::Present); }
                match self.storage.read(index, control)? {
                    Reply::Pending => Ok(Step::Pending),
                    Reply::Ready(node) => {
                        let side = (self.key >> (remaining - 1)) & 1;
                        self.phase = match node.children[side] { Some(child) => Phase::Walk { index: child, remaining: remaining - 1 }, None => Phase::Allocate { parent: index, side, remaining: remaining - 1 } };
                        Ok(Step::Progress)
                    }
                }
            },
            Phase::Allocate { parent, side, remaining } => match self.storage.append(Node::default(), control)? {
                Reply::Pending => Ok(Step::Pending),
                Reply::Ready(child) => { self.phase = Phase::Link { parent, side, child, remaining }; Ok(Step::Progress) }
            },
            Phase::Link { parent, side, child, remaining } => match self.storage.link(parent, side, child, control)? {
                Reply::Pending => Ok(Step::Pending),
                Reply::Ready(()) if remaining == 0 => { self.phase = Phase::Idle; Ok(Step::Inserted) },
                Reply::Ready(()) => { self.phase = Phase::Walk { index: child, remaining }; Ok(Step::Progress) }
            },
            Phase::Closing => match self.storage.close_step(control)? {
                Reply::Pending => Ok(Step::Pending),
                Reply::Ready(()) if self.storage.terminal_is_empty() => { self.root = None; self.phase = Phase::Closed; Ok(Step::Closed) },
                Reply::Ready(()) => Ok(Step::Progress),
            },
            Phase::Closed => Ok(Step::Closed),
        }
    }
    pub fn begin_close(&mut self) { if !matches!(self.phase, Phase::Closed) { self.phase = Phase::Closing; } }
    pub fn terminal_is_empty(&self) -> bool { matches!(self.phase, Phase::Closed) && self.storage.terminal_is_empty() }
}
