//! 📚️ Example `volcano-crater`.

use semio_plugin::ExampleSource;
use semio_ui_locale::LocalizedLabel;

pub const ID: &str = "volcano-crater";
pub fn label() -> LocalizedLabel {
    LocalizedLabel::native("Volcano Crater", "Vulkankrater")
}
pub const ICON: &str = "file";
pub fn source() -> ExampleSource {
    static PRIMARY_TEXT: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
        let document = crate::standards::v1::subsets::any::io::text::snapshot::authored_terrain_document(
            include_str!("../../🖼️assets/🌋️volcano-crater/🗣️.dsl.semio"),
            include_str!("../../🖼️assets/🌋️volcano-crater/🏔️elevation.json"),
            include_str!("../../🖼️assets/🌋️volcano-crater/🌍️scenery.json"),
        ).expect("bundled volcano-crater terrain assets");
        <crate::GisTerrainSnapshot as pack::snapshot::ArtifactDsl>::print_dsl(&document)
    });
    ExampleSource::new(ID, label(), PRIMARY_TEXT.as_str(), ICON)
}
