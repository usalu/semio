//! 🏷️ Every label of the DWG editor in English and German.

use crate::editor::dwg_ac1024::interaction::format_number;
use semio_ui_locale::{Locale, LocalizedLabel};

/// 🗣️ The text of `locale`.
pub fn pick(locale: Locale, en: &'static str, de: &'static str) -> &'static str {
    match locale {
        Locale::De => de,
        _ => en,
    }
}

/// 🏷️ A label in both languages.
pub fn label(en: &'static str, de: &'static str) -> LocalizedLabel {
    LocalizedLabel::native(en, de)
}

/// 🧰️ The name of a tool in both languages, its icon and its key.
pub fn tool(id: &str) -> (&'static str, &'static str, &'static str, Option<&'static str>) {
    match id {
        "select" => ("Select", "Auswählen", "mouse-pointer-2", Some("v")),
        "pan" => ("Pan", "Schwenken", "hand", None),
        "zoom-window" => ("Zoom Window", "Zoomfenster", "scan-line", Some("z")),
        "line" => ("Line", "Linie", "minus", Some("l")),
        "polyline" => ("Polyline", "Polylinie", "spline", Some("p")),
        "rectangle" => ("Rectangle", "Rechteck", "square", Some("r")),
        "polygon" => ("Polygon", "Polygon", "hexagon", Some("g")),
        "circle" => ("Circle", "Kreis", "circle", Some("c")),
        "arc" => ("Arc", "Bogen", "arc", Some("a")),
        "ellipse" => ("Ellipse", "Ellipse", "circle", Some("e")),
        "spline" => ("Spline", "Spline", "spline", None),
        "point" => ("Point", "Punkt", "square-dashed", None),
        "text" => ("Text", "Text", "type", Some("t")),
        "mtext" => ("Paragraph Text", "Absatztext", "type", None),
        "hatch" => ("Hatch", "Schraffur", "square-dashed", Some("h")),
        "leader" => ("Leader", "Führungslinie", "pencil", None),
        "dimension-angular" => ("Angular Dimension", "Winkelbemaßung", "arc", None),
        "dimension-radius" => ("Radius Dimension", "Radiusbemaßung", "circle", None),
        "dimension-diameter" => ("Diameter Dimension", "Durchmesserbemaßung", "circle", None),
        "insert" => ("Insert Block", "Block einfügen", "box", Some("i")),
        "dimension-linear" => ("Linear Dimension", "Lineare Bemaßung", "minus", Some("d")),
        "dimension-aligned" => ("Aligned Dimension", "Ausgerichtete Bemaßung", "minus", None),
        "move" => ("Move", "Verschieben", "move", Some("m")),
        "copy" => ("Copy", "Kopieren", "box", Some("k")),
        "rotate" => ("Rotate", "Drehen", "move", Some("o")),
        "scale" => ("Scale", "Skalieren", "move", Some("s")),
        "mirror" => ("Mirror", "Spiegeln", "move", Some("n")),
        "offset" => ("Offset", "Versetzen", "combine", Some("f")),
        "trim" => ("Trim", "Stutzen", "eraser", Some("x")),
        "extend" => ("Extend", "Dehnen", "pencil", Some("w")),
        "fillet" => ("Fillet", "Abrunden", "arc", Some("u")),
        "chamfer" => ("Chamfer", "Fase", "hexagon", Some("j")),
        "break" => ("Break", "Brechen", "eraser", Some("b")),
        "align" => ("Align", "Ausrichten", "move", None),
        "measure-distance" => ("Measure Distance", "Abstand messen", "minus", Some("q")),
        "measure-area" => ("Measure Area", "Fläche messen", "square-dashed", None),
        "measure-angle" => ("Measure Angle", "Winkel messen", "arc", None),
        _ => ("Tool", "Werkzeug", "hand", None),
    }
}

/// 🧲️ The name of a snap or tracking aid.
pub fn snap(locale: Locale, id: &str) -> &'static str {
    match id {
        "endpoint" => pick(locale, "Endpoint", "Endpunkt"),
        "midpoint" => pick(locale, "Midpoint", "Mittelpunkt"),
        "center" => pick(locale, "Center", "Zentrum"),
        "quadrant" => pick(locale, "Quadrant", "Quadrant"),
        "intersection" => pick(locale, "Intersection", "Schnittpunkt"),
        "perpendicular" => pick(locale, "Perpendicular", "Lotfußpunkt"),
        "tangent" => pick(locale, "Tangent", "Tangente"),
        "nearest" => pick(locale, "Nearest", "Nächster Punkt"),
        "node" => pick(locale, "Node", "Knoten"),
        "insertion" => pick(locale, "Insertion", "Einfügepunkt"),
        "grid" => pick(locale, "Grid", "Raster"),
        "ortho" => "Ortho",
        "polar" => "Polar",
        _ => "",
    }
}

/// 📏️ The last measurement or search position, empty when there is none.
pub fn readout(locale: Locale, kind: &str, values: &[f64]) -> String {
    let number = |at: usize| format_number(values.get(at).copied().unwrap_or_default());
    match kind {
        "distance" => format!("{} {}  ΔX {}  ΔY {}  {} {}°  {} {}", pick(locale, "L", "Länge"), number(0), number(1), number(2), pick(locale, "∠", "Winkel"), number(3), pick(locale, "Σ", "Summe"), number(4)),
        "area" => format!("{} {}  {} {}", pick(locale, "A", "Fläche"), number(0), pick(locale, "P", "Umfang"), number(1)),
        "angle" => format!("{} {}°", pick(locale, "∠", "Winkel"), number(0)),
        "find" => format!("{} {} {} {}", pick(locale, "Match", "Treffer"), number(0), pick(locale, "of", "von"), number(1)),
        _ => String::new(),
    }
}

/// 💬️ What the last step has to tell, empty when there is nothing.
pub fn notice(locale: Locale, key: &str, count: u32) -> String {
    match key {
        "locked-skipped" => format!("{count} {}", pick(locale, "locked object(s) skipped", "gesperrte(s) Objekt(e) übersprungen")),
        "no-blocks" => pick(locale, "This drawing has no blocks to insert.", "Diese Zeichnung hat keine Blöcke zum Einfügen.").into(),
        "not-found" => pick(locale, "No text found.", "Kein Text gefunden.").into(),
        _ => String::new(),
    }
}

/// 🚫️ The refusals of the editor itself in both languages.
pub const REFUSALS: &[(&str, &str, &str, &str)] = &[
    ("frozen-current", "stdio.dwg.frozen-current", "A frozen layer cannot be the current layer. Thaw it first.", "Ein gefrorener Layer kann nicht aktueller Layer sein. Zuerst tauen."),
    ("empty-text", "stdio.dwg.empty-text", "The text is empty.", "Der Text ist leer."),
    ("nothing-to-trim", "stdio.dwg.nothing-to-trim", "There is nothing to trim here.", "Hier gibt es nichts zu stutzen."),
    ("nothing-to-extend", "stdio.dwg.nothing-to-extend", "There is nothing to extend here.", "Hier gibt es nichts zu dehnen."),
    ("no-boundary", "stdio.dwg.no-boundary", "The selection has no closed boundary to hatch.", "Die Auswahl hat keine geschlossene Umgrenzung zum Schraffieren."),
];

/// 🗂️ The name of an entity class.
pub fn kind(locale: Locale, class_name: &str) -> String {
    let (en, de) = match class_name {
        "LINE" => ("Line", "Linie"),
        "LWPOLYLINE" => ("Polyline", "Polylinie"),
        "CIRCLE" => ("Circle", "Kreis"),
        "ARC" => ("Arc", "Bogen"),
        "ELLIPSE" => ("Ellipse", "Ellipse"),
        "SPLINE" => ("Spline", "Spline"),
        "POINT" => ("Point", "Punkt"),
        "TEXT" => ("Text", "Text"),
        "MTEXT" => ("Paragraph text", "Absatztext"),
        "HATCH" => ("Hatch", "Schraffur"),
        "INSERT" | "MINSERT" => ("Block reference", "Blockreferenz"),
        "DIMENSION" => ("Dimension", "Bemaßung"),
        "LEADER" => ("Leader", "Führungslinie"),
        "SOLID" | "TRACE" => ("Filled area", "Gefüllte Fläche"),
        "VIEWPORT" => ("Viewport", "Ansichtsfenster"),
        other => return other.to_string(),
    };
    pick(locale, en, de).into()
}
