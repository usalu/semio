//! 🧵️ Direct editing in the 3D model window: pure geometry, planners and the pointer session over the framework's
//! engagement pointer. Nothing here touches the document; the editor reducer turns a finished plan into mutations.

#[path = "📐️geometry/🦀️.rs"]
pub mod geometry;
#[path = "🏗️building/🦀️.rs"]
pub mod building;
#[path = "🛠️plan/🦀️.rs"]
pub mod plan;
#[path = "🖱️session/🦀️.rs"]
pub mod session;

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
