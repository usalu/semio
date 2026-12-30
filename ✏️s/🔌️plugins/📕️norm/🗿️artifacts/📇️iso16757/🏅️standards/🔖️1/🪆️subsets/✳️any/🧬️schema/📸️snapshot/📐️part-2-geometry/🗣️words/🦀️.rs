//! 🗣️ The English and German words of the port tokens of ISO 16757-2 §5.5, the primitives and their dimensions, one table for the checks, the scene and the windows.

/// 🗣️ An English word with its German twin.
pub type Word = (&'static str, &'static str);

/// 💧️ The word of a port medium.
pub fn medium(medium: &str) -> Option<Word> {
    match medium {
        "water" => Some(("water", "Wasser")),
        "air" => Some(("air", "Luft")),
        "oil" => Some(("oil", "Öl")),
        "steam" => Some(("steam", "Dampf")),
        "glycol" => Some(("glycol", "Glykol")),
        "refrigerant" => Some(("refrigerant", "Kältemittel")),
        "other" => Some(("other", "sonstiges")),
        _ => None,
    }
}

/// 🔌️ The word of a port type.
pub fn port_type(port_type: &str) -> Option<Word> {
    match port_type {
        "inlet" => Some(("inlet", "Eintritt")),
        "outlet" => Some(("outlet", "Austritt")),
        "inOutlet" => Some(("inlet and outlet", "Ein- und Austritt")),
        "sensor" => Some(("sensor", "Sensor")),
        "other" => Some(("other", "sonstige")),
        _ => None,
    }
}

/// 📏️ The word of a dimension of a primitive.
pub fn dimension(name: &str) -> Option<Word> {
    match name {
        "width" => Some(("width", "Breite")),
        "height" => Some(("height", "Höhe")),
        "depth" => Some(("depth", "Tiefe")),
        "radius" => Some(("radius", "Radius")),
        _ => None,
    }
}

/// 🧊️ The word of a primitive this application computes.
pub fn primitive(kind: &str) -> Option<Word> {
    match kind {
        "box" => Some(("box", "Quader")),
        "cylinder" => Some(("cylinder", "Zylinder")),
        "sphere" => Some(("sphere", "Kugel")),
        _ => None,
    }
}
