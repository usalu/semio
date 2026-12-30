//! 🧩️ What the glTF editor and viewer share: the interaction domain, localisation, the outliner, findings, statistics, view configuration and node math. Nothing here mutates the document.

use semio_ui_locale::Locale;

/// 🕹️ The one selection domain of the viewport, the outliner and the inspector.
pub const DOMAIN: &str = "gltf";
/// 🎯️ Its only granularity: an entity row id such as `node-3` or `material-0`.
pub const GRANULARITY: &str = "entity";

/// 🌐️ The text of the active language; English and German are both required.
pub fn text<'a>(locale: Locale, en: &'a str, de: &'a str) -> &'a str {
    match locale {
        Locale::De => de,
        _ => en,
    }
}

/// 🏷️ The id of an entity row.
pub fn entity_id(family: &str, index: usize) -> String {
    format!("{family}-{index}")
}

/// 🔎️ The index an entity id names when it belongs to `family`.
pub fn entity_index(id: &str, family: &str) -> Option<usize> {
    id.strip_prefix(family)?.strip_prefix('-')?.parse().ok()
}

#[path = "🚨️faults/🦀️.rs"]
pub mod faults;
#[path = "🧲️gizmo/🦀️.rs"]
pub mod gizmo;
#[path = "👓️view/🦀️.rs"]
pub mod view;
#[path = "🧬️lineage/🦀️.rs"]
pub mod lineage;
#[path = "🗃️cache/🦀️.rs"]
pub mod cache;
#[path = "🪟️windows/🦀️.rs"]
pub mod windows;
#[path = "🧮️math/🦀️.rs"]
pub mod math;
#[path = "🌳️outline/🦀️.rs"]
pub mod outline;
#[path = "🎚️config/🦀️.rs"]
pub mod config;
#[path = "📷️camera/🦀️.rs"]
pub mod camera;
#[path = "🪟️viewport/🦀️.rs"]
pub mod viewport;
#[path = "🌲️panels/🦀️.rs"]
pub mod panels;

#[path = "🖼️thumbnail/🦀️.rs"]
pub mod thumbnail;
