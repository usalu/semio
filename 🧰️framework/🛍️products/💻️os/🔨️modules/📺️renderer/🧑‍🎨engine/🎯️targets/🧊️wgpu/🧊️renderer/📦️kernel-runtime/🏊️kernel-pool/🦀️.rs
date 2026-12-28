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
pub use background_settle::{serve_guest_blob, take_background_publication, take_query_publication, BackgroundPublication, BackgroundSettle, INLINE_SETTLE_SLICE};
use background_settle::{hands_over, publish_completions};

#[path = "🚀️turn-dispatch-and-pool-runner/🦀️.rs"]
mod turn_dispatch_and_pool_runner;
pub use turn_dispatch_and_pool_runner::run_kernel_pool;
