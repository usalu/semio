//! 🧹️ Cleanup fault, maintenance status and close status vocabulary of the runtime lifecycle.

use semio_plugin_decl_app::ArtifactApp;
use semio_framework::{Fault, FaultCode, FaultFrom, FaultOrigin};
use semio_framework_value::{FromValue, ToValue};
use semio_plugin_plugin_program::{Plugin, PluginProgram};
use semio_plugin_reactor_app::PluginApp;
/// 🩺️ The single cause taxonomy shared by both supervisory cleanup loops (live maintenance and
/// close), replacing the bare magic `u8` fault constants: every store site names its own cause,
/// so the one decode site per loop can emit a distinct `plugin.internal.*` wire fault code
/// instead of collapsing thirteen unrelated conditions into one opaque string. The language
/// neutral examples are `🩺️runtime-fault-vectors.json`; native tests and the React window-fault
/// classifier compare their observed outcomes against those examples.
#[doc(hidden)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum RuntimeCleanupFault {
    Clock = 0,
    ClockRegression = 1,
    InteractiveCeiling = 2,
    ZeroProgress = 3,
    AlreadyClosing = 4,
    AdmissionRejected = 5,
    Resume = 6,
    PriorOutcome = 7,
    MissingSession = 8,
    AbiMismatch = 9,
    Checkout = 10,
    CheckedOutJob = 11,
    TakeOutcome = 12,
    OwnerPoisoned = 13,
    InstancePoisoned = 14,
    InstanceNotDrained = 15,
    MaintenancePoisoned = 16,
    MaintenanceNotDrained = 17,
}
/// 🔎️ Fixed close-outcome provenance retained while the original session drains.
#[doc(hidden)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum RuntimeClosePriorOutcome { Unknown = 0, Callback = 1, Qualification = 2, ReceiptQualification = 3, ContinuationWithoutCause = 4, WorkerFault = 5, Cancelled = 6 }
impl RuntimeClosePriorOutcome {
    /// 🧭️ Preserves the same precedence used when selecting the original continuation failure.
    pub const fn continuation(callback: bool, qualification: bool, receipt: bool) -> Self {
        if callback { Self::Callback } else if qualification { Self::Qualification } else if receipt { Self::ReceiptQualification } else { Self::ContinuationWithoutCause }
    }
    /// 🏷️ Provides allocation-free detail without copying the retained worker outcome.
    pub const fn label(raw: u8) -> &'static str {
        match raw { 1 => "continuation callback", 2 => "continuation qualification", 3 => "continuation receipt qualification", 4 => "continuation without cause", 5 => "worker fault", 6 => "worker cancelled", _ => "prior outcome unavailable" }
    }
}
/// 🩺️ Wire projection of one {@link RuntimeCleanupFault}: the fixture key, the emitted
/// `Fault::code`, and the human sentence spliced into `Fault::message`.
#[doc(hidden)]
pub struct RuntimeCleanupFaultVector {
    pub slug: &'static str,
    pub code: &'static str,
    pub detail: &'static str,
}
#[doc(hidden)]
pub const RUNTIME_CLEANUP_FAULTS: [RuntimeCleanupFault; 18] = [
    RuntimeCleanupFault::Clock,
    RuntimeCleanupFault::ClockRegression,
    RuntimeCleanupFault::InteractiveCeiling,
    RuntimeCleanupFault::ZeroProgress,
    RuntimeCleanupFault::AlreadyClosing,
    RuntimeCleanupFault::AdmissionRejected,
    RuntimeCleanupFault::Resume,
    RuntimeCleanupFault::PriorOutcome,
    RuntimeCleanupFault::MissingSession,
    RuntimeCleanupFault::AbiMismatch,
    RuntimeCleanupFault::Checkout,
    RuntimeCleanupFault::CheckedOutJob,
    RuntimeCleanupFault::TakeOutcome,
    RuntimeCleanupFault::OwnerPoisoned,
    RuntimeCleanupFault::InstancePoisoned,
    RuntimeCleanupFault::InstanceNotDrained,
    RuntimeCleanupFault::MaintenancePoisoned,
    RuntimeCleanupFault::MaintenanceNotDrained,
];
const RUNTIME_CLEANUP_FAULT_VECTORS: [RuntimeCleanupFaultVector; 18] = [
    RuntimeCleanupFaultVector { slug: "clock", code: "plugin.internal.clock", detail: "no monotonic clock reading at turn start" },
    RuntimeCleanupFaultVector { slug: "clock-regression", code: "plugin.internal.clock-regression", detail: "the monotonic clock ran backwards across the turn" },
    RuntimeCleanupFaultVector { slug: "interactive-ceiling", code: "plugin.internal.interactive-ceiling", detail: "the turn overran the interactive step ceiling" },
    RuntimeCleanupFaultVector { slug: "zero-progress", code: "plugin.internal.zero-progress", detail: "the cleanup pump made no progress for its whole stall credit" },
    RuntimeCleanupFaultVector { slug: "already-closing", code: "plugin.internal.already-closing", detail: "a close is already in flight for this instance" },
    RuntimeCleanupFaultVector { slug: "admission-rejected", code: "plugin.internal.admission-rejected", detail: "the cleanup job session was refused admission and has now drained" },
    RuntimeCleanupFaultVector { slug: "resume", code: "plugin.internal.resume", detail: "the cleanup job session refused to resume after its outcome drained" },
    RuntimeCleanupFaultVector { slug: "prior-outcome", code: "plugin.internal.prior-outcome", detail: "a prior step outcome faulted or was cancelled" },
    RuntimeCleanupFaultVector { slug: "missing-session", code: "plugin.internal.missing-session", detail: "the cleanup pump lost the job session it was driving" },
    RuntimeCleanupFaultVector { slug: "abi-mismatch", code: "plugin.internal.abi-mismatch", detail: "the component step trapped, so its exports no longer match the host abi" },
    RuntimeCleanupFaultVector { slug: "checkout", code: "plugin.internal.checkout", detail: "the cleanup job session produced no checkout after a step" },
    RuntimeCleanupFaultVector { slug: "checked-out-job", code: "plugin.internal.checked-out-job", detail: "the checked out cleanup job body was unreachable" },
    RuntimeCleanupFaultVector { slug: "take-outcome", code: "plugin.internal.take-outcome", detail: "the cleanup job session produced no step outcome" },
    RuntimeCleanupFaultVector { slug: "owner-poisoned", code: "plugin.internal.owner-poisoned", detail: "the instance owner lock was poisoned by a panicking turn" },
    RuntimeCleanupFaultVector { slug: "instance-poisoned", code: "plugin.internal.instance-poisoned", detail: "the app instance lock was poisoned by a panicking turn" },
    RuntimeCleanupFaultVector { slug: "instance-not-drained", code: "plugin.internal.instance-not-drained", detail: "the app instance still held terminal state at retirement" },
    RuntimeCleanupFaultVector { slug: "maintenance-poisoned", code: "plugin.internal.maintenance-poisoned", detail: "the maintenance pump lock was poisoned by a panicking turn" },
    RuntimeCleanupFaultVector { slug: "maintenance-not-drained", code: "plugin.internal.maintenance-not-drained", detail: "the maintenance pump still held terminal state at retirement" },
];
/// 🪦️ Consecutive faulted or cancelled live cleanup jobs tolerated as ordinary terminals before the run itself is a fault: a cancelled or faulted prior outcome ends only its own job, the next turn starts a fresh one.
#[doc(hidden)]
pub const RUNTIME_LIVE_PRIOR_OUTCOME_LIMIT: u32 = 8;
/// 🪦️ The live pump's verdict on ONE finished cleanup job: a clean job clears the run, a faulted or cancelled one is a normal terminal (`Ready`) until [`RUNTIME_LIVE_PRIOR_OUTCOME_LIMIT`] of them follow each other.
#[doc(hidden)]
pub fn runtime_live_prior_outcome_status(faulted: bool, consecutive: &std::sync::atomic::AtomicU32, pending: RuntimeMaintenanceStatus) -> RuntimeMaintenanceStatus {
    if !faulted {
        consecutive.store(0, std::sync::atomic::Ordering::SeqCst);
        return pending;
    }
    if consecutive.fetch_add(1, std::sync::atomic::Ordering::SeqCst).saturating_add(1) >= RUNTIME_LIVE_PRIOR_OUTCOME_LIMIT {
        RuntimeMaintenanceStatus::Fault(RuntimeCleanupFault::PriorOutcome)
    } else {
        RuntimeMaintenanceStatus::Ready
    }
}
impl RuntimeCleanupFault {
    pub const fn vector(self) -> &'static RuntimeCleanupFaultVector {
        &RUNTIME_CLEANUP_FAULT_VECTORS[self as usize]
    }
    fn from_index(index: u8) -> Option<Self> {
        RUNTIME_CLEANUP_FAULTS.get(index as usize).copied()
    }
}
/// 🩺️ Live maintenance-loop status stored in `RuntimeAppCell::maintenance_status`. The three
/// non-fault states keep their historic `0..2` encoding; every fault is `3 + cause`, so the
/// atomic carries the discriminator the decode site needs without a second word.
#[doc(hidden)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RuntimeMaintenanceStatus {
    Ready,
    Queued,
    Running,
    Fault(RuntimeCleanupFault),
}
const RUNTIME_MAINTENANCE_FAULT_BASE: u8 = 3;
impl RuntimeMaintenanceStatus {
    pub const fn repr(self) -> u8 {
        match self {
            Self::Ready => 0,
            Self::Queued => 1,
            Self::Running => 2,
            Self::Fault(cause) => RUNTIME_MAINTENANCE_FAULT_BASE + cause as u8,
        }
    }
    pub fn from_repr(repr: u8) -> Self {
        match repr {
            0 => Self::Ready,
            1 => Self::Queued,
            2 => Self::Running,
            other => Self::Fault(RuntimeCleanupFault::from_index(other - RUNTIME_MAINTENANCE_FAULT_BASE).expect("maintenance status repr is written only by this module")),
        }
    }
    pub const fn cause(self) -> Option<RuntimeCleanupFault> {
        match self {
            Self::Fault(cause) => Some(cause),
            _ => None,
        }
    }
}
/// 🩺️ Close-worker status stored in `RuntimeCloseWorkerState::status`, laid out like
/// {@link RuntimeMaintenanceStatus} with two extra terminal states before the fault base.
#[doc(hidden)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RuntimeCloseStatus {
    Ready,
    Queued,
    Running,
    Complete,
    ExternalWait,
    DeadlineYield,
    Fault(RuntimeCleanupFault),
}
const RUNTIME_CLOSE_FAULT_BASE: u8 = 6;
impl RuntimeCloseStatus {
    pub const fn repr(self) -> u8 {
        match self {
            Self::Ready => 0,
            Self::Queued => 1,
            Self::Running => 2,
            Self::Complete => 3,
            Self::ExternalWait => 4,
            Self::DeadlineYield => 5,
            Self::Fault(cause) => RUNTIME_CLOSE_FAULT_BASE + cause as u8,
        }
    }
    pub fn from_repr(repr: u8) -> Self {
        match repr {
            0 => Self::Ready,
            1 => Self::Queued,
            2 => Self::Running,
            3 => Self::Complete,
            4 => Self::ExternalWait,
            5 => Self::DeadlineYield,
            other => Self::Fault(RuntimeCleanupFault::from_index(other - RUNTIME_CLOSE_FAULT_BASE).expect("close status repr is written only by this module")),
        }
    }
    pub const fn cause(self) -> Option<RuntimeCleanupFault> {
        match self {
            Self::Fault(cause) => Some(cause),
            _ => None,
        }
    }
}
/// 🩺️ The one decoded wire fault both cleanup loops emit — `origin`/`code`/`severity`/`message`
/// keep their shape, the discrimination lives entirely in `code`, and the message always names
/// the instance, the variant slug, and the measured turn cost against the interactive ceiling.
#[doc(hidden)]
pub fn runtime_cleanup_fault(scope: &str, cause: RuntimeCleanupFault, instance_id: u32, elapsed_us: u64) -> Fault {
    runtime_cleanup_fault_with_reading(scope, cause, instance_id, elapsed_us, "")
}
/// 🔎️ [`runtime_cleanup_fault`] naming the last maintenance reading (`blocked: <reason>`, `awaiting-input: <reason>`, `zero-progress receipt`) and the last instance owner that progressed, so a stall verdict says what it waited behind.
#[doc(hidden)]
pub fn runtime_cleanup_fault_with_reading(scope: &str, cause: RuntimeCleanupFault, instance_id: u32, elapsed_us: u64, reading: &str) -> Fault {
    let vector = cause.vector();
    let elapsed = if elapsed_us == RUNTIME_CLEANUP_UNMEASURED_US { "unmeasured".to_string() } else { format!("{elapsed_us}us") };
    Fault::new(
        FaultOrigin::Plugin,
        FaultCode::new(vector.code),
        format!("runtime {scope} cleanup faulted for instance {instance_id}: {} [{}] (elapsed {elapsed}, ceiling {}us){}", vector.detail, vector.slug, semio_framework_trace::INTERACTIVE_STEP_CEILING_US, if reading.is_empty() { String::new() } else { format!(" (last reading: {reading})") }),
    )
}
/// 🚪️ Whether a wire fault code is one of the cleanup taxonomy's own verdicts — i.e. whether it
/// names ONE instance's cleanup ladder rather than the reactor turn that drives every instance of
/// this actor. The reactor turn asks before deciding whether a close-cleanup failure may abort it:
/// an instance-scoped verdict is contained (its lifetime is already retired and already out of
/// quarantine), anything else — a busy runtime authority, a poisoned borrow — still ends the turn.
pub fn runtime_cleanup_fault_is_instance_scoped(code: &str) -> bool {
    RUNTIME_CLEANUP_FAULT_VECTORS.iter().any(|vector| vector.code == code)
}
/// ⏱️ Sentinel the two cleanup loops already store when the clock itself failed, so the decoded
/// message says `unmeasured` instead of printing `u64::MAX` microseconds as if it were a reading.
#[doc(hidden)]
pub const RUNTIME_CLEANUP_UNMEASURED_US: u64 = u64::MAX;
#[doc(hidden)]
pub const RUNTIME_MAINTENANCE_ZERO_PROGRESS_LIMIT: u32 = 256;

/// 🩺️ Classifies only framework-owned close-worker fault literals.
pub fn close_worker_reason(detail: &[u8]) -> u8 {
    match detail {
        b"plugin close cell authority is poisoned" => 1,
        b"plugin close result-page authority is poisoned" => 2,
        b"plugin maintenance session authority is poisoned" => 3,
        b"plugin app close authority is poisoned" => 4,
        b"plugin close reported Complete without a terminal-empty app witness" => 5,
        detail if detail == semio_framework_job::ORIGINAL_WORKER_FAULT => 6,
        _ => 0,
    }
}
/// 🏷️ Exposes only a fixed, bounded close-worker reason.
pub fn close_worker_reason_label(reason: u8) -> &'static str {
    match reason {
        1 => "close cell authority poisoned",
        2 => "close result-page authority poisoned",
        3 => "maintenance session authority poisoned",
        4 => "app close authority poisoned",
        5 => "close terminal witness disagreement",
        6 => "worker terminal fault",
        _ => "worker detail withheld",
    }
}
