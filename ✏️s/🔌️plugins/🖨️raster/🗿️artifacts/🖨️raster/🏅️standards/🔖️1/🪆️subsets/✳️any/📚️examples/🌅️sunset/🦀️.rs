//! 📚️ Example `sunset`: the layered picture a first visit opens, written by [`🐍️.py`](🐍️.py).

use semio_s_artifact_raster_raster_model::RasterImageAsset;
use semio_plugin::ExampleSource;
use semio_ui_locale::LocalizedLabel;

pub const ID: &str = "sunset";
pub fn label() -> LocalizedLabel {
    LocalizedLabel::native("Sunset", "Abendrot")
}
pub const ICON: &str = "file";
pub const PRIMARY_TEXT: &str = include_str!("../../🖼️assets/🌅️sunset/🗣️.dsl.semio");

/// 🖼️ The committed pixels of every layer and mask the carrier names.
pub const MEDIA: [(&str, &[u8]); 8] = [
    ("sky", include_bytes!("../../🖼️assets/🌅️sunset/🖼️sky.png")),
    ("sun", include_bytes!("../../🖼️assets/🌅️sunset/🖼️sun.png")),
    ("hills-far", include_bytes!("../../🖼️assets/🌅️sunset/🖼️hills-far.png")),
    ("hills-near", include_bytes!("../../🖼️assets/🌅️sunset/🖼️hills-near.png")),
    ("glow", include_bytes!("../../🖼️assets/🌅️sunset/🖼️glow.png")),
    ("glow-mask", include_bytes!("../../🖼️assets/🌅️sunset/🖼️glow-mask.png")),
    ("card", include_bytes!("../../🖼️assets/🌅️sunset/🖼️card.png")),
    ("title", include_bytes!("../../🖼️assets/🌅️sunset/🖼️title.png")),
];

/// 🎞️ [`MEDIA`] as image assets keyed as the carrier keys them.
pub fn image_assets() -> impl Iterator<Item = (&'static str, RasterImageAsset)> {
    MEDIA.into_iter().map(|(key, data)| (key, RasterImageAsset { mime: "image/png".into(), data: data.to_vec() }))
}

pub fn source() -> ExampleSource {
    ExampleSource::new(ID, label(), PRIMARY_TEXT, ICON)
}
