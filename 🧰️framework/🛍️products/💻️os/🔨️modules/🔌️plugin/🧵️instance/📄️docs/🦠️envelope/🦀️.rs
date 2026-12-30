//! 🦠️ Envelope jobs of the instance docs: envelope ingress and decode, store replacement, document archive loads and the maintenance ladder that drives them, compiled apart from the media transfers of `instance-docs`.

extern crate semio_os_kernel as store;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as pack;

#[path = "📥️staging/🦠️envelope-jobs/🦀️.rs"]
pub mod envelope_jobs;
#[path = "📥️staging/⏪️time-travel/🦀️.rs"]
pub mod time_travel;
#[path = "📥️staging/🚪️ingress/🦀️.rs"]
pub mod ingress;
#[path = "📥️staging/🗝️envelope-ladder/🦀️.rs"]
pub mod envelope_ladder;
#[path = "📥️staging/🧷️command-routes/🦀️.rs"]
pub mod command_routes;
#[path = "📥️staging/🧾️typed-operations/🦀️.rs"]
pub mod typed_operations;
#[path = "📥️staging/🪜️maintenance-ladder/🦀️.rs"]
pub mod maintenance_ladder;

#[path = "📥️staging/replay-ingress.rs"]
mod replay_ingress;
pub use replay_ingress::ReplayIngressPoll;
#[path = "📥️staging/replay-channel.rs"]
mod replay_channel;

#[path = "📥️staging/projection-mount.rs"]
pub mod projection_mount;
#[path = "📥️staging/projection-owner.rs"]
mod projection_owner;
#[path = "📥️staging/projection-output.rs"]
mod projection_output;

pub use envelope_jobs::EnvelopeJobs;
