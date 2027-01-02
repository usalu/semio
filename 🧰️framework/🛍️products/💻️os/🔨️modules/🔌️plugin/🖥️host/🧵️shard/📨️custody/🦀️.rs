//! 📨️ Original shard Event custody and its native wire vocabulary.
use semio_framework_actor::{ActorId,OriginalActorGuestReturn,Envelope,JobCheckpoint,JobOperation,JobPublication,JobReplayRequest,JobTurn,Payload,ShardTransport};
pub use semio_framework_actor::RetainedTurnInput;
use semio_framework::kernel::{Budget,Effect,Event,JobPlacement,RequestOutcome,TurnResult};
use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress};
use std::mem::size_of;
pub const ORIGINAL_RANGE_SOURCE_BYTES:usize=156;
#[path="../🎟️grant/📨️event/range-wire.rs"] mod range_wire;
#[path="../📨️shard-frame-and-budget-bridge/🦀️.rs"] mod frame;
pub use frame::{IssuedShardRetainedRecipient,IssuedShardTurn,ShardFrame,to_actor_turn_result,turn_budget_from_grant,turn_events,SHARD_TURN_ADMITTED_JOBS_MAXIMUM,to_actor_turn_result_in_place};
#[path="outcome.rs"] mod outcome;
pub use outcome::ShardOutcome;
#[path="../🎟️grant/📨️event/🦀️.rs"] pub mod original_event;
#[path="../🪪️identity/🦀️.rs"] pub mod identity;
#[path="../🎟️grant/🦀️.rs"] pub mod grant;
