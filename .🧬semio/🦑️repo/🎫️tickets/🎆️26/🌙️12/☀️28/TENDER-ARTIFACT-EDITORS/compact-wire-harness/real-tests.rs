#[path = "../../../../../../../../🧰️framework/🔨️modules/🎒️pack/🔤️json/🧪️tests/🥣️companion/🧰️support/🦀️.rs"] mod support;
#[path = "../../../../../../../../🧰️framework/🔨️modules/🎒️pack/🔤️json/🧪️tests/🥣️companion/📨️wire/🦀️.rs"] mod original_wire;
pub use semio_framework_pack_json::*;
pub use support::{fx, fp, warm};

pub fn text(relative: &str) -> &'static str {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(file!()).parent().unwrap().join("../../../../../../../../🧰️framework/🔨️modules/🎒️pack/🔤️json").join(relative);
    Box::leak(std::fs::read_to_string(path).unwrap().into_boxed_str())
}

#[cfg(test)]
#[path = "retained-tender.rs"]
mod retained_tender;

extern crate self as semio_plugin;
#[path = "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/📃️document/revision.rs"] mod revision;
pub mod app { pub use crate::revision::*; }
#[path = "../../../../../../../../✏️s/🔌️plugins/📑️tender/🗿️artifacts/tendering/🧬️native/🧬️mutations/📝️replace-document/🔎️scan.rs"] mod scan;
#[path = "../../../../../../../../✏️s/🔌️plugins/📑️tender/🗿️artifacts/tendering/🧬️native/🧬️mutations/📝️replace-document/🧭️plan.rs"] mod plan;

#[path = "../../../../../../../../✏️s/🔌️plugins/📑️tender/🗿️artifacts/tendering/🧬️native/🧬️mutations/📝️replace-document/🔤️wire-text.rs"] mod wire_text;
