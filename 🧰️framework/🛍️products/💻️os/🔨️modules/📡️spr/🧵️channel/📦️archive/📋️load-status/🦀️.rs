//! 🚦️ Bounded archive-load state and status wire data.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[derive(semio_framework_value::RetireOwned)]
pub enum DocumentArchiveLoadState {
    Pending,
    Running,
    Ready,
    Cancelled,
    Fault,
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[derive(semio_framework_value::RetireOwned)]
pub struct DocumentArchiveLoadStatus {
    pub operation: u64,
    pub state: DocumentArchiveLoadState,
    pub completed: u64,
    pub total: u64,
    /// ⏭️ Events this program holds that the archive lacks: 0 for a replacement, the merge's own count otherwise.
    pub ahead: u64,
    pub fault: Vec<u8>,
}

/// 🏁️ How one host-driven whole-document load ended (`📓️api-stepped-document-load.md` §2.3, ticket
/// 26/09/30/NON-DESTRUCTIVE-HISTORY-EDITING). `Cancelled` and `Fault` both left the previous document exactly as it was;
/// `Fault` carries the guest's encoded fault.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DocumentArchiveLoadOutcome {
    Ready,
    Cancelled,
    Fault(Vec<u8>),
}

/// 🚧️ An answer a load cannot go on from: the guest refused the admission, a poll or an acknowledgement (its encoded fault), or the
/// frame handed back answers some other command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DocumentArchiveLoadRefusal {
    Refused(Vec<u8>),
    Unanswered,
}

