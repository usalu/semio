//! 📚️ The bundled nest2d problems this subset ships: rectangular cabinet panels, a garment marker
//! with curved pieces and a leather hide with defects, quality zones and part-in-hole candidates.

/// 📇️ Every bundled example, in the order the editor's example picker offers them.
pub fn sources() -> Vec<semio_plugin::ExampleSource> {
    vec![super::cabinet_panels::source(), super::sweatshirt_marker::source(), super::leather_hide::source(), super::curved_rails::source()]
}

/// 🗂️ The same roster as a `&'static` slice, for the subset declaration's `examples` field.
pub fn example_source_slice() -> &'static [semio_plugin::ExampleSource] {
    static SOURCES: std::sync::OnceLock<Vec<semio_plugin::ExampleSource>> = std::sync::OnceLock::new();
    SOURCES.get_or_init(sources).as_slice()
}

/// 📄️ Every bundled example's document, in picker order.
pub fn documents() -> Vec<crate::Nest2dSnapshot> {
    vec![super::cabinet_panels::document(), super::sweatshirt_marker::document(), super::leather_hide::document(), super::curved_rails::document()]
}

#[cfg(test)]
#[path = "🧪️tests/🧩️outcome/🦀️.rs"]
mod outcome;
