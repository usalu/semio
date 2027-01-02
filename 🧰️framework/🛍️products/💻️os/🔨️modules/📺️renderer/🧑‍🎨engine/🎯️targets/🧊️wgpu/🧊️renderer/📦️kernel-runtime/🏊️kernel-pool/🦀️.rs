//! 🏊️ Kernel pool: the kernel pool state implementation, request queue, pool futures and the pool runner.
use super::*;

#[path = "activation-generation.rs"]
mod activation_generation;
#[path = "🏗️pool-construction-and-product-replay/🦀️.rs"]
mod pool_construction_and_product_replay;

#[path = "📼️job-replay-and-command-maintenance/🦀️.rs"]
mod job_replay_and_command_maintenance;

#[path = "🧩️app-lifecycle-and-realm-close/🦀️.rs"]
mod app_lifecycle_and_realm_close;

#[path = "🔄️exchange-and-turn-settling/🦀️.rs"]
mod exchange_and_turn_settling;

#[path = "🎛️runtime-observation/🦀️.rs"]
mod runtime_observation;

#[path = "🛰️background-settle/🔒️publication-barrier.rs"]
mod publication_barrier;
pub use publication_barrier::PublicationLease;

#[path = "🛰️background-settle/🦀️.rs"]
mod background_settle;
#[path = "🛰️background-settle/custody.rs"]
mod operation_custody;
#[path = "🛰️background-settle/native-range-packet.rs"]
mod native_range_packet;
pub use native_range_packet::{NativeRangeHostSourceWitness, NativeRangeLease, NativeRangeLeaseIdentity, NativeRangePacket, prepare_native_range};
#[path = "🛰️background-settle/window-custody.rs"]
mod window_custody;
#[doc(hidden)]
pub use window_custody::{FundedWindowScope, WindowRegistry, WindowWitness};
#[doc(hidden)]
pub use operation_custody::{preview_activation, PreviewActivation, activate as activate_operation_custody, owns as owns_operation_activation, try_owns as try_owns_operation_activation, try_owns_quoted as try_owns_operation_activation_quoted, capture as capture_operation_witness, bind_window as bind_operation_window, OperationWitness, RetainedTerminalWitness, retire as retire_operation_custody, birth as record_operation_birth, cancel as cancel_operation_custody, terminal as observe_operation_terminal, refuse as refuse_operation_custody};
pub use background_settle::{begin_background_checkout, serve_guest_blob, take_background_publication, take_query_publication, BackgroundCheckout, BackgroundQueryFence, BackgroundPublication, RetainedTerminalPage, BackgroundSettle, INLINE_SETTLE_SLICE};
use background_settle::{hands_over, publish_completions};

#[path = "🚀️turn-dispatch-and-pool-runner/🦀️.rs"]
mod turn_dispatch_and_pool_runner;
pub use turn_dispatch_and_pool_runner::run_kernel_pool;
