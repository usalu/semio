//! 🚫️ The refusals every raster paint tool shares, with their notices and the session colour and selection readers.

use crate::config::RasterConfig;
use semio_s_artifact_raster_raster_model::{find_layer, layer_protection, layer_visible};
use semio_s_artifact_raster_raster_model::RasterLayerNode;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_plugin::Fault;

/// 🏷️ A raster tool refusal under its named code `raster.<area>.<name>`, localized through [`raster_fault_notices`].
pub fn raster_fault(code: &'static str) -> Fault {
    Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(code), code)
}

/// 📣️ The en/de notices of the raster tool refusals (design §20.12): strokes, fills, filters, transforms and the retained route.
pub fn raster_fault_notices() -> &'static [(&'static str, semio_ui_locale::LocalizedLabel)] {
    use semio_ui_locale::LocalizedLabel;
    static NOTICES: std::sync::LazyLock<[(&str, LocalizedLabel); 27]> = std::sync::LazyLock::new(|| {
        [
            ("raster.paint.stroke-too-long", LocalizedLabel::native("The stroke grew past 131072 points and was discarded. Draw it in shorter strokes.", "Der Strich wurde länger als 131072 Punkte und deshalb verworfen. In kürzeren Strichen zeichnen.")),
            ("raster.stroke.phase-invalid", LocalizedLabel::native("This stroke step is not known.", "Dieser Strichschritt ist unbekannt.")),
            ("raster.stroke.window-required", LocalizedLabel::native("A streamed stroke needs an open composite window.", "Ein gestreamter Strich braucht ein geöffnetes Kompositionsfenster.")),
            ("raster.stroke.gesture-required", LocalizedLabel::native("A streamed stroke needs its press.", "Ein gestreamter Strich braucht seinen Tastendruck.")),
            ("raster.paint.points-invalid", LocalizedLabel::native("The stroke has no valid points.", "Der Strich hat keine gültigen Punkte.")),
            ("raster.paint.tool-invalid", LocalizedLabel::native("Only the brush, the pencil and the eraser paint strokes.", "Nur Pinsel, Bleistift und Radierer malen Striche.")),
            ("raster.paint.content-layer", LocalizedLabel::native("Painting changes pixels. Choose Turn into pixels first; the text or shape is then no longer editable.", "Malen ändert Pixel. Zuerst „In Pixel umwandeln“ wählen; Text oder Form sind danach nicht mehr bearbeitbar.")),
            ("raster.paint.layer-hidden", LocalizedLabel::native("Show the layer to paint on it.", "Die Ebene einblenden, um darauf zu malen.")),
            ("raster.paint.alpha-locked", LocalizedLabel::native("The layer's transparent pixels are locked. Unlock them to erase or clear.", "Die transparenten Pixel der Ebene sind gesperrt. Zum Radieren oder Leeren entsperren.")),
            ("raster.paint.target-missing", LocalizedLabel::native("The selected layer has nothing to paint: no pixels, or no mask while painting the mask.", "Die gewählte Ebene hat nichts zum Malen: keine Pixel, oder keine Maske beim Malen der Maske.")),
            ("raster.brush.color-invalid", LocalizedLabel::native("The brush colour is not a valid #rrggbb colour.", "Die Pinselfarbe ist keine gültige #rrggbb-Farbe.")),
            ("raster.fill.seed-invalid", LocalizedLabel::native("The fill starts outside the layer's pixels.", "Die Füllung beginnt außerhalb der Pixel der Ebene.")),
            ("raster.fill.invalid", LocalizedLabel::native("The selection cannot be filled.", "Die Auswahl lässt sich nicht füllen.")),
            ("raster.fill.tolerance-invalid", LocalizedLabel::native("The colour tolerance must lie between 0 and 255.", "Die Farbtoleranz muss zwischen 0 und 255 liegen.")),
            ("raster.filter.invalid", LocalizedLabel::native("This filter or one of its parameters is not valid.", "Dieser Filter oder einer seiner Parameter ist ungültig.")),
            ("raster.filter.unchanged", LocalizedLabel::native("Nothing to change: this amount leaves the pixels as they are.", "Nichts zu ändern: Diese Stärke lässt die Pixel unverändert.")),
            ("raster.gradient.invalid", LocalizedLabel::native("A gradient needs two different points.", "Ein Verlauf braucht zwei verschiedene Punkte.")),
            ("raster.paint-tool.invalid", LocalizedLabel::native("This tool setting is not valid.", "Diese Werkzeugeinstellung ist ungültig.")),
            ("raster.retouch.invalid", LocalizedLabel::native("This retouch stroke is not valid.", "Dieser Retuschestrich ist ungültig.")),
            ("raster.retouch.pixels-only", LocalizedLabel::native("Retouching changes pixels; switch from painting the mask to the pixels.", "Retusche ändert Pixel; vom Malen der Maske zu den Pixeln wechseln.")),
            ("raster.filter.pixels-only", LocalizedLabel::native("Filters change pixels; switch from painting the mask to the pixels.", "Filter ändern Pixel; vom Malen der Maske zu den Pixeln wechseln.")),
            ("raster.transform.invalid", LocalizedLabel::native("This rotation, size or crop is not valid for the image.", "Diese Drehung, Größe oder dieser Zuschnitt ist für das Bild ungültig.")),
            ("raster.transform.pixels-only", LocalizedLabel::native("Transforms change pixels; switch from painting the mask to the pixels.", "Transformationen ändern Pixel; vom Malen der Maske zu den Pixeln wechseln.")),
            ("raster.import.png-file", LocalizedLabel::native("Choose a PNG within the import size limit.", "Eine PNG-Datei innerhalb der Importgrößengrenze wählen.")),
            ("raster.import.base64", LocalizedLabel::native("The imported file bytes are invalid.", "Die importierten Dateibytes sind ungültig.")),
            ("raster.import.png", LocalizedLabel::native("The file is not a supported PNG.", "Die Datei ist kein unterstütztes PNG.")),
            ("raster.document.too-large", LocalizedLabel::native("The image has too many layers and assets for this action.", "Das Bild hat zu viele Ebenen und Assets für diese Aktion.")),
        ]
    });
    &*NOTICES
}

/// 🔤️ Why `layer_id` cannot take paint, fills or filters: they change pixels, and a text or shape layer keeps the source
/// its pixels are rendered from. `None` when it has none or the mask is the paint target.
pub fn paint_target_refusal(layer_id: &str, document: &RasterSnapshot, config: &RasterConfig) -> Option<Fault> {
    rewrite_target_refusal(layer_id, document, config).or_else(|| {
        (config.paint_target == "pixels" && matches!(find_layer(&document.layers, layer_id), Some(RasterLayerNode::Pixel { content: Some(_), .. }))).then(|| raster_fault("raster.paint.content-layer"))
    })
}

/// 🚫️ Why `layer_id` cannot take a repaint of the session's paint target on `document`: no such layer, a hidden or
/// locked one, a layer without pixels or, painting the mask, without a mask; `None` when it can.
pub fn rewrite_target_refusal(layer_id: &str, document: &RasterSnapshot, config: &RasterConfig) -> Option<Fault> {
    let Some(layer) = find_layer(&document.layers, layer_id) else { return Some(Fault::from("raster-layer-not-found")) };
    if !layer_visible(layer) {
        return Some(raster_fault("raster.paint.layer-hidden"));
    }
    if !layer_protection(&document.layers, layer_id).is_some_and(|protection| protection.editable) {
        return Some(Fault::from("raster-layer-locked"));
    }
    let paints = match (config.paint_target.as_str(), layer) {
        ("mask", RasterLayerNode::Pixel { mask, .. } | RasterLayerNode::Group { mask, .. }) => mask.is_some(),
        ("pixels", RasterLayerNode::Pixel { .. }) => true,
        _ => false,
    };
    (!paints).then(|| raster_fault("raster.paint.target-missing"))
}

/// 🎨️ `#rrggbb` as four unit channels, opaque.
pub fn hex_color(value: &str) -> Option<Vec<f64>> {
    crate::config::valid_brush_color(value).then(|| {
        let rgb = u32::from_str_radix(&value[1..], 16).unwrap_or(0);
        vec![f64::from((rgb >> 16) & 0xff) / 255.0, f64::from((rgb >> 8) & 0xff) / 255.0, f64::from(rgb & 0xff) / 255.0, 1.0]
    })
}

/// ✂️ The session's pixel selection as the leaf's runs, when it selects THIS layer's target.
pub fn selection(config: &RasterConfig, layer_id: &str) -> Result<Option<semio_s_artifact_raster_raster_model::RasterSelectionSpans>, Fault> {
    let Some(selection) = config.pixel_selection.as_ref().filter(|selection| selection.layer_id == layer_id && selection.target == config.paint_target) else { return Ok(None) };
    selection.validate()?;
    Ok(Some(selection.spans.clone()))
}

