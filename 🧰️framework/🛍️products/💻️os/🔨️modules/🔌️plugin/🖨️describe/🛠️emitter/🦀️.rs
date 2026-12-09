//! 🛠️ The pure model of the build-time descriptor emitter: its closed selection, publication request and pin, the freshness of its compiler receipt, the prerequisite rebuild and the sealed release handoff. The emitter binary itself lives in `../📦️packages/🦀️rust`; the Cargo component pass that builds it is a later stage and reaches this model only through the ports [`prerequisite::EmitterPorts`], [`freshness::FileDigests`], [`freshness::CargoProjection`] and [`release_handoff::ReleaseAuthority`].
//! @see 🧬️schema/🔣️.json
//! @see 🧪️tests/🧫️fixtures/🔣️.json (vectors recorded from the TypeScript emitter modules)

#[path = "🗣️text/🦀️.rs"]
pub mod text;
#[path = "🧭️path/🦀️.rs"]
pub mod path;
#[path = "📋️contract/🦀️.rs"]
pub mod contract;
#[path = "🌡️freshness/🦀️.rs"]
pub mod freshness;
#[path = "🥾️prerequisite/🦀️.rs"]
pub mod prerequisite;
#[path = "🤝️release-handoff/🦀️.rs"]
pub mod release_handoff;
#[path = "🔏️sealed/🦀️.rs"]
pub mod sealed;

pub use semio_framework_io_ordered_json::Json;
pub use text::Text;

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
