//! ⌨️ The names the entry line understands in English and German, short and long.
//! [Command aliases](https://en.wikipedia.org/wiki/Command-line_interface)

/// 🗣️ What a typed name asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DwgTyped {
    /// 🧰️ Arm a tool.
    Tool(&'static str),
    /// 🎬️ Run a command.
    Command(&'static str),
}

const TOOL_NAMES: &[(&str, &[&str])] = &[
    ("select", &["select", "sel", "auswählen", "wählen"]),
    ("pan", &["pan", "p", "schwenken"]),
    ("zoom-window", &["zoom", "z", "zoomfenster"]),
    ("line", &["line", "l", "linie"]),
    ("polyline", &["polyline", "pline", "pl", "polylinie", "plinie"]),
    ("rectangle", &["rectangle", "rec", "rechteck"]),
    ("polygon", &["polygon", "pol", "vieleck"]),
    ("circle", &["circle", "c", "kreis", "k"]),
    ("arc", &["arc", "a", "bogen"]),
    ("ellipse", &["ellipse", "el"]),
    ("spline", &["spline", "spl"]),
    ("point", &["point", "po", "punkt"]),
    ("text", &["text", "t"]),
    ("mtext", &["mtext", "mt", "absatztext"]),
    ("hatch", &["hatch", "h", "schraffur"]),
    ("leader", &["leader", "führung", "führungslinie"]),
    ("insert", &["insert", "i", "einfügen"]),
    ("dimension-linear", &["dimlinear", "dli", "bemlinear"]),
    ("dimension-aligned", &["dimaligned", "dal", "bemausg"]),
    ("dimension-angular", &["dimangular", "dan", "bemwinkel"]),
    ("dimension-radius", &["dimradius", "dra", "bemradius"]),
    ("dimension-diameter", &["dimdiameter", "ddi", "bemdurchm"]),
    ("move", &["move", "m", "schieben", "verschieben"]),
    ("copy", &["copy", "co", "cp", "kopieren"]),
    ("rotate", &["rotate", "ro", "drehen"]),
    ("scale", &["scale", "sc", "skalieren", "varia"]),
    ("mirror", &["mirror", "mi", "spiegeln"]),
    ("offset", &["offset", "o", "versetzen", "versatz"]),
    ("trim", &["trim", "tr", "stutzen"]),
    ("extend", &["extend", "ex", "dehnen"]),
    ("fillet", &["fillet", "f", "abrunden"]),
    ("chamfer", &["chamfer", "cha", "fase", "fasen"]),
    ("break", &["break", "br", "brechen"]),
    ("align", &["align", "al", "ausrichten"]),
    ("measure-distance", &["distance", "dist", "di", "abstand"]),
    ("measure-area", &["area", "fläche"]),
    ("measure-angle", &["angle", "winkel"]),
];

const COMMAND_NAMES: &[(&str, &[&str])] = &[
    ("erase-selection", &["erase", "e", "delete", "löschen"]),
    ("explode-selection", &["explode", "x", "auflösen", "ursprung"]),
    ("join-selection", &["join", "j", "verbinden"]),
    ("reverse-selection", &["reverse", "umkehren"]),
    ("array-rectangular", &["array", "arrayrect", "reihe"]),
    ("array-polar", &["arraypolar", "polarreihe"]),
    ("zoom-extents", &["extents", "ze", "alles"]),
    ("zoom-selection", &["zs", "auswahlzoom"]),
    ("zoom-in", &["zoomin", "vergrössern"]),
    ("zoom-out", &["zoomout", "verkleinern"]),
    ("select-all-objects", &["all", "alle"]),
    ("hide-selection", &["hide", "ausblenden"]),
    ("show-all-hidden", &["show", "unhide", "einblenden"]),
    ("isolate-selection", &["isolate", "isolieren"]),
];

/// 🔎️ The request named `name`, ignoring case.
pub fn parse(name: &str) -> Option<DwgTyped> {
    let name = name.trim().to_lowercase();
    let find = |table: &'static [(&'static str, &'static [&'static str])]| table.iter().find(|(id, names)| *id == name || names.contains(&name.as_str())).map(|(id, _)| *id);
    find(TOOL_NAMES).map(DwgTyped::Tool).or_else(|| find(COMMAND_NAMES).map(DwgTyped::Command))
}
