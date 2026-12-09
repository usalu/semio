//! 📇️ The replica state model in Rust, the twin of `./🟦️.ts` and the table classes of `../🟦️.ts`: the path book, the compact tables with their incremental manifest digest, the case folds, the queue, and the loader and writer of `state.ckp` and `state.wal`. Every vector of the checkpoint fixture of `../💾️state` runs against it.
//! @see ./🟦️.ts

#[path = "🪣️directories/🦀️.rs"]
pub mod directories;
#[path = "🔠️folds/🦀️.rs"]
pub mod folds;
#[path = "📥️load/🦀️.rs"]
pub mod load;
#[path = "📖️path/🦀️.rs"]
pub mod path;
#[path = "🗂️table/🦀️.rs"]
pub mod table;
#[path = "🧮️terms/🦀️.rs"]
pub mod terms;

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
