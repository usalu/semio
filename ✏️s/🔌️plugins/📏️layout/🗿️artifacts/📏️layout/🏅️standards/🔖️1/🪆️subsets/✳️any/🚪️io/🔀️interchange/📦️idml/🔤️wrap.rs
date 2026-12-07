//! 🔤️ One wire vocabulary for IDML text-wrap import and export.

const MODES: [(&str, &str); 3] = [
    ("none", "None"),
    ("box", "BoundingBoxTextWrap"),
    ("contour", "Contour"),
];

pub(super) fn encode(mode: &str) -> Option<&'static str> {
    MODES.iter().find_map(|&(layout, idml)| (layout == mode).then_some(idml))
}

pub(super) fn decode(mode: &str) -> Option<&'static str> {
    MODES.iter().find_map(|&(layout, idml)| (idml == mode).then_some(layout))
}
