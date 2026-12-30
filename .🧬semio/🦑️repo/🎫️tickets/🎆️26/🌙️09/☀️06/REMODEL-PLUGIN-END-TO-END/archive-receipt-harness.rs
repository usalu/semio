//! 🧪️ Standalone receipt law against the production archive receipt module.
extern crate self as semio_framework_value;

#[derive(Default)]
pub struct RetainedCloneProgress {
    pub copied_items: usize,
    pub copied_bytes: usize,
    pub retained_capacity_bytes: usize,
    pub released_bytes: usize,
}

#[path = "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📦️archive/🛬️ingress/🧾️receipt/🦀️.rs"]
mod receipt;
