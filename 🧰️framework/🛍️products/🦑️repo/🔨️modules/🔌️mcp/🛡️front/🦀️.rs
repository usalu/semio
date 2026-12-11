//! 🛡️ The repo MCP front: a small, dependency-free process that owns the client's stdio session while backends come and go. It answers the handshake and the tool listing at once, binds the backend lazily, replays the handshake into every new backend, holds requests while the backend restarts (with progress, bounded) and reports typed bilingual faults when the backend genuinely cannot run. The contract is `🛡️front/README.md`.

#[path = "🔬️scan/🦀️.rs"]
pub mod scan;

#[path = "🗣️texts/🦀️.rs"]
pub mod texts;

#[path = "🧭️supervisor/🦀️.rs"]
mod supervisor;
pub use supervisor::{run, Config, Spawner};

#[path = "🚪️launch/🦀️.rs"]
pub mod launch;
