//! 📚️ The example registry — the ONE array every remodeling example registers in, and the only thing
//! `🎮️commands/🎬️set-active-example` and the manifest read. Before it existed the two committed example
//! leaves were mounted `pub mod`s nothing referenced.
//!
//! ➕️ To add an example: mount its leaf in `📦️packages/🦀️rust/🦀️.rs` and append ONE row to
//! [`REMODELING_EXAMPLES`]. Nothing else in the crate needs touching — the manifest action, the
//! command bridge and the boot document all read this array.

use semio_plugin::ExampleSource;
use semio_ui_locale::LocalizedLabel;

//#region 🔖️Registry
/// 📚️ One registered example: the id the `setActiveExample` action carries, the committed text, and the
/// picker chrome. Every committed `.dsl.semio` snapshot loads through the same document codec;
/// [`REMODELING_EXAMPLE_BOOT_ID`] names the one that boots the editor.
pub struct RemodelingExample {
    pub id: &'static str,
    pub text: &'static str,
    pub icon: &'static str,
    pub label_en: &'static str,
    pub label_de: &'static str,
}

/// 📚️ Every committed example of this subset, in picker order. **Append-only** — see this module's doc.
pub const REMODELING_EXAMPLES: &[RemodelingExample] = &[
    RemodelingExample { id: semio_s_artifact_remodel_remodeling_examples::examples::demo::ID, text: semio_s_artifact_remodel_remodeling_examples::examples::demo::PRIMARY_TEXT, icon: semio_s_artifact_remodel_remodeling_examples::examples::demo::ICON, label_en: "Demo", label_de: "Demo" },
    RemodelingExample {
        id: crate::examples::app_remodeling_demo_session::ID,
        text: crate::examples::app_remodeling_demo_session::PRIMARY_TEXT,
        icon: crate::examples::app_remodeling_demo_session::ICON,
        label_en: "Demo Session",
        label_de: "Demo-Sitzung",
    },
    RemodelingExample { id: semio_s_artifact_remodel_remodeling_examples::examples::synthetic_orbit::ID, text: semio_s_artifact_remodel_remodeling_examples::examples::synthetic_orbit::PRIMARY_TEXT, icon: semio_s_artifact_remodel_remodeling_examples::examples::synthetic_orbit::ICON, label_en: "Synthetic Orbit", label_de: "Synthetischer Orbit" },
    RemodelingExample { id: "authored-window", text: semio_s_artifact_remodel_remodeling_examples::examples::demo::PRIMARY_TEXT, icon: "box", label_en: "Authored window", label_de: "Modelliertes Fenster" },
    RemodelingExample { id: "authored-door", text: semio_s_artifact_remodel_remodeling_examples::examples::demo::PRIMARY_TEXT, icon: "box", label_en: "Authored door", label_de: "Modellierte Tür" },
    RemodelingExample { id: "authored-timber-wall", text: semio_s_artifact_remodel_remodeling_examples::examples::demo::PRIMARY_TEXT, icon: "box", label_en: "Authored prefabricated timber wall", label_de: "Modellierte Holzfertigwand" },
    RemodelingExample { id: "authored-ribbed-plate", text: semio_s_artifact_remodel_remodeling_examples::examples::demo::PRIMARY_TEXT, icon: "box", label_en: "Authored ribbed plate", label_de: "Modellierte Rippenplatte" },
    RemodelingExample { id: "authored-two-dwellings", text: semio_s_artifact_remodel_remodeling_examples::examples::demo::PRIMARY_TEXT, icon: "box", label_en: "Authored two dwellings: 2 windows, 2 doors, 3 timber walls, 6 ribbed plates", label_de: "Modellierter Zweifamilienbau: 2 Fenster, 2 Türen, 3 Holzwände, 6 Rippenplatten" },
];

/// 📚️ Every registered example as a `&'static [ExampleSource]` — the exact borrow
/// `SubsetDeclaration.examples` takes, built once because `ExampleSource` owns `String`s.
pub fn example_source_slice() -> &'static [ExampleSource] {
    static SOURCES: std::sync::OnceLock<Vec<ExampleSource>> = std::sync::OnceLock::new();
    SOURCES.get_or_init(example_sources).as_slice()
}

/// 🚀️ The example the editor boots on when its committed text parses — otherwise
/// `default_remodeling_scene()` stands in, exactly the fallback shape `🧱️block`'s
/// `default_block2d_snapshot()` uses.
pub const REMODELING_EXAMPLE_BOOT_ID: &str = "demo";

/// 🔍️ The committed text of one registered example, or `None` for an unregistered id.
pub fn example_text(id: &str) -> Option<&'static str> {
    REMODELING_EXAMPLES.iter().find(|example| example.id == id).map(|example| example.text)
}

/// 🏷️ Picker chrome for one registered example.
pub fn example_label(example: &RemodelingExample) -> LocalizedLabel {
    LocalizedLabel::native(example.label_en, example.label_de)
}

/// 📚️ Every registered example as an `ExampleSource` — the shape `App::example_source` and
/// `SubsetDeclaration.examples` both consume once this plugin's root moves onto the declaration tree
/// (see `create_remodeling_app`'s SDK-gap note).
pub fn example_sources() -> Vec<ExampleSource> {
    REMODELING_EXAMPLES.iter().map(|example| ExampleSource::new(example.id, example_label(example), example.text, example.icon)).collect()
}

/// 🚀️ The boot document: the registered boot example's text parsed as a scene, or the artifact's own
/// default scene when that text is absent or no longer parses.
pub fn boot_snapshot() -> semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot {
    example_text(REMODELING_EXAMPLE_BOOT_ID).and_then(|text| semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::io::text::snapshot::parse_dsl(text).ok()).unwrap_or_else(semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::default_remodeling_scene)
}
//#endregion 🔖️Registry

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
