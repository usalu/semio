//! 🧳️ Artifact, ui, context resource and prompt tools.

extern crate semio_os_kernel as store;

#[path = "../🗿️artifact/🦀️.rs"]
pub mod artifact;

#[cfg(test)]
#[path = "../🗿️artifact/🧪️tests/🔬️quick/🦀️.rs"]
pub mod artifact_quick;

#[path = "../🧠️context/🦀️.rs"]
pub mod context;

#[path = "../🧭️discovery-tools/🦀️.rs"]
pub mod discovery_tools;

#[cfg(test)]
#[path = "../🧠️context/🧪️tests/🔬️quick/🦀️.rs"]
pub mod context_quick;

#[path = "../💬️prompts/🦀️.rs"]
pub mod prompts;

#[cfg(test)]
#[path = "../💬️prompts/🧪️tests/🔬️quick/🦀️.rs"]
pub mod prompts_quick;

#[path = "../🎥️view/🦀️.rs"]
pub mod view;
#[cfg(test)]
#[path = "../🎥️view/🧪️tests/🔬️quick/🦀️.rs"]
mod view_quick;
#[path = "../🕰️history/🦀️.rs"]
pub mod history;

#[path = "../🖥️ui/🦀️.rs"]
pub mod ui;

#[cfg(test)]
#[path = "../🖥️ui/🧪️tests/🔬️quick/🦀️.rs"]
pub mod ui_quick;
