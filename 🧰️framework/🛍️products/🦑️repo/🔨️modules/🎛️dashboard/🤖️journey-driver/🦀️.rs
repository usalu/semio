//! 🤖️ The driver of the dashboard journeys: an isolated fixture workspace with its own daemon, the pseudo-terminal that runs the real `semio` and the relay that cuts its transport. The journeys themselves are the subject handlers of the journeys case.
//!
//! @see ../🧪️tests/🧭️journeys/🥒️.feature
//! @see https://docs.rs/portable-pty
//! @see https://docs.rs/vt100

pub use semio_framework_test_fixtures;

#[path = "🧰️steps/🦀️.rs"]
pub mod steps;
#[path = "🖥️terminal/🦀️.rs"]
pub mod terminal;
#[path = "🏗️workspace/🦀️.rs"]
pub mod workspace;
#[cfg(unix)]
#[path = "📡️relay/🦀️.rs"]
pub mod relay;
#[path = "🧭️journeys/🦀️.rs"]
pub mod journeys;
#[path = "🏋️load/🦀️.rs"]
pub mod load;
