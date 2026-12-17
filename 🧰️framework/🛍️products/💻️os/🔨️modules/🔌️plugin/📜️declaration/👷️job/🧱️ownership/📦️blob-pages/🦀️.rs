//! 📦️ Scoped bounded blob page exchange shared by a reserved producer and its actor.
#[path = "exchange.rs"]
pub mod exchange;
#[path = "source.rs"]
pub mod guard;
#[path = "receipt.rs"]
pub mod reply;
