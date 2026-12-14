//! 🚧️ The shared-worktree boundary in Rust, the twin of `./🟦️.ts`: the dependency-free gitignore matcher, the path policy, case folding, platform-independent NFC, the scanner and the file hash; every vector of `./🧪️tests/🧫️fixtures/🔣️.json` runs in both languages.
//! @see ./🧬️schema/🔣️.json

#[path = "🔠️case/🦀️.rs"]
pub mod case;
#[path = "🔤️fold/🦀️.rs"]
pub mod fold;
#[path = "🔐️hash/🦀️.rs"]
pub mod hash;
#[path = "🙈️ignore/🦀️.rs"]
pub mod ignore;
#[path = "🔤️normalize/🦀️.rs"]
pub mod normalize;
#[path = "🛂️policy/🦀️.rs"]
pub mod policy;
#[path = "🔍️scan/🦀️.rs"]
pub mod scan;

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
