//! 🧵️ Job machines compose the genuine context protocol and retained domain owners.
pub use semio_framework_job_context::*;
pub use semio_framework_job_park::*;
pub use semio_framework_job_capture::*;
pub use semio_framework_job_native_turn::*;
pub use semio_framework_job_return::*;
pub use semio_framework_job_native_encoding::*;
#[cfg(any(test,feature="testkit"))]
pub use semio_framework_job_testing_caller::OriginalJobFixtureCaller;
use semio_framework_value_retained_clone::{ValueError,ValueRefusalKind};
use std::mem::{ManuallyDrop,MaybeUninit};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool,AtomicPtr,AtomicU8,AtomicU32,AtomicU64,AtomicUsize,Ordering};
use semio_framework_trace::Watchdog;
#[path="📥️snapshot/🧬️schema/🦀️.rs"]
mod original_snapshot_intake;
pub use original_snapshot_intake::{OriginalSnapshotIntake,OriginalSnapshotIntakeProducer};
#[path="📬️outcome/📮️return/🦀️.rs"]
mod original_payload_return;
pub use original_payload_return::{OriginalJobPageReturnRegistry,OriginalJobPageReservation,OriginalSuppliedJobPage,OriginalContiguousJobBytes,OriginalJobBytesReturnRegistry,OriginalJobBytesReservation,OriginalSuppliedJobBytes};
#[path="📬️outcome/📦️builder/📮️return/🦀️.rs"]
mod builder_supplied_page_return;
pub use builder_supplied_page_return::RetainedPayloadBuilderSupply;
#[path="🧮️totals/🦀️.rs"]
mod retained_totals;
pub use retained_totals::RetainedCloneTotal;
#[path="📬️outcome/👷️worker/🦀️.rs"]
mod original_worker_payload;
pub use original_worker_payload::{OriginalWorkerPayload,OriginalWorkerPageReservation,ORIGINAL_WORKER_FAULT};
#[path="📥️field/🔢️float/🦀️.rs"]
mod original_float_field;
pub use original_float_field::OriginalFloatFieldWork;
#[path="🏭️construction/🦀️.rs"]
mod original_construction;
pub use original_construction::{OriginalConstructionDemand,OriginalConstructionAdmission,OriginalConstructionStatus,OriginalConstructionFailure,OriginalConstructionOrigin,OriginalConstructionReason,original_construction_reserve,original_construction_step_floor,original_construction_settled_quote,original_receiving_scope_quote,ORIGINAL_RECEIVING_ACKNOWLEDGEMENT_ACTIONS,original_construction_settled_turn_quote,original_decoder_teardown_quote,ORIGINAL_DECODER_TEARDOWN_STEPS,original_construction_settle_overhead,admit_original_construction,admit_original_construction_resumable_step,admit_original_construction_settled};
#[path="🚦️clock-stride-and-job-protocol/▶️drive/🦀️.rs"]
mod original_driver;
pub use original_driver::drive_step;
#[path="🔎️reconcile/🧬️schema/🦀️.rs"]
pub mod reconcile;
#[path="🔀️supersede/🦀️.rs"]
mod supersede;
pub use supersede::{begin_supersede,supersede_epoch};
#[path="🚧️turn-verdict/🦀️.rs"]
mod turn_refusal;
pub use turn_refusal::{injected_fault,arm_fault_injections,FaultInjections,InjectionSite,FAULT_INJECTION_ENV,contained_fault,contained_value_fault,turn_verdict,TurnPatience,TurnRefusal,TurnVerdict,TURN_DEMAND_EXCEEDS_CODE,TURN_IDLE_LIMIT,TURN_OPERATION_REFUSED_CODE,TURN_OUT_OF_MEMORY_CODE,TURN_STALLED_CODE};
#[path="📮️spawn-ack/🦀️.rs"]
mod spawn_ack;
pub use spawn_ack::{SpawnAck,SpawnRefusal,SPAWN_REFUSAL_LIMIT,SPAWN_REFUSED_CODE,notify_spawn_refused,register_spawn_refusal_observer};

#[cfg(feature="testkit")]
#[path="🧪️testing/🛑️cancel-probe/🦀️.rs"]
pub mod cancel_probe;

#[cfg(test)]
use semio_framework_value_testing_allocator as _;

#[cfg(test)]
#[path="🧪️tests/🔬️clock-stride/🦀️.rs"]
mod clock_stride_tests;

#[cfg(test)]
#[path="🕰️clock-identity-and-budget/🧪️tests/🔁️commit-policy/🦀️.rs"]
mod commit_policy_tests;

#[path="🛬️nested-receiving/🦀️.rs"]
mod original_nested_receiving;
pub use original_nested_receiving::{run_nested_receiving,run_nested_native_receiving,recover_nested_receiving,settle_nested_receiving};
