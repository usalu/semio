//! 🧾️ What a target format cannot hold of one raster document, as diagnostics in English and German.
use semio_framework_diagnostic::{Diagnostic, FaultCode, FaultScope, Severity, TextSpan};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_model::RasterLayerNode;

/// 🗒️ Stable code, English and German sentence of each loss.
pub const RASTER_EXPORT_LOSSES: [(&str, &str, &str); 4] = [
    ("raster.export.layers-flattened", "Layers, masks, blend modes and adjustments are flattened into one image.", "Ebenen, Masken, Mischmodi und Anpassungen werden zu einem Bild zusammengefasst."),
    ("raster.export.guides-dropped", "Guides are not stored in this format.", "Hilfslinien werden in diesem Format nicht gespeichert."),
    ("raster.export.alpha-dropped", "This format has no transparency.", "Dieses Format kennt keine Transparenz."),
    ("raster.export.lossy", "This format compresses with loss, so pixel values change.", "Dieses Format komprimiert verlustbehaftet, daher ändern sich Pixelwerte."),
];

/// 🔎️ The losses of writing `snapshot` as the stdio kind `kind`; `transparent` says whether the composite has a pixel that is not opaque. JSON holds everything.
pub fn raster_export_losses(kind: &str, snapshot: &RasterSnapshot, transparent: bool) -> Vec<Diagnostic> {
    if kind == "stdio.json" {
        return Vec::new();
    }
    let layered = snapshot.layers.len() > 1 || snapshot.layers.iter().any(|layer| !matches!(layer, RasterLayerNode::Pixel { .. }));
    let holds = [layered && kind != "stdio.psd", !snapshot.guides.is_empty(), transparent && matches!(kind, "stdio.bmp" | "stdio.jpg" | "stdio.gif"), kind == "stdio.jpg"];
    RASTER_EXPORT_LOSSES.iter().zip(holds).filter(|(_, lost)| *lost).map(|((code, en, de), _)| Diagnostic { code: FaultCode::new(*code), severity: Severity::Warning, span: TextSpan::at(1, 1), message: format!("{en} / {de}"), expected: None, scope: FaultScope::default() }).collect()
}
