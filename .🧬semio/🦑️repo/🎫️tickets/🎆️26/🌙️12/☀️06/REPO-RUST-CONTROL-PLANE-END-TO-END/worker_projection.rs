//! 🩺 Links the existing physical worker projection into the readiness probe.

mod store {
    pub use dashboard_archive::store::origin_names;
}

#[path = "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/📐️observation/🦀️.rs"]
mod readiness;
#[path = "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🩺️workers/🦀️.rs"]
pub mod workers;
