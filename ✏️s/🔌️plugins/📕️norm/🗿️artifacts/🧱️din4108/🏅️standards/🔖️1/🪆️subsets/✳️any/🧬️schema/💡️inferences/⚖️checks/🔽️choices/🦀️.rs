//! 🔽️ The stored values a DIN 4108 document offers for choice, each with its English and German label: the properties window lists them, and every report sentence, scene label and window names a stored value by them.

use semio_s_plugin_norm_compliance::design_case::InputChoice;
use semio_s_plugin_norm_compliance::LocalizedCopy;

const fn choice(value: &'static str, en: &'static str, de: &'static str) -> InputChoice {
    InputChoice::new(value, en, de)
}

/// 🌡️ Summer climate regions of DIN 4108-2.
pub const CLIMATE: &[InputChoice] = &[
    choice("Zone1", "Summer climate region A (cool)", "Sommerklimaregion A (sommerkühl)"),
    choice("Zone2", "Summer climate region B (moderate)", "Sommerklimaregion B (gemäßigt)"),
    choice("Zone3", "Summer climate region C (hot)", "Sommerklimaregion C (sommerheiß)"),
];

/// 🏠️ Building usages.
pub const USAGE: &[InputChoice] = &[
    choice("residential", "Residential", "Wohngebäude"),
    choice("nonResidential", "Non-residential", "Nichtwohngebäude"),
];

/// ☑️ Yes and no.
pub const BOOL: &[InputChoice] = &[choice("true", "Yes", "Ja"), choice("false", "No", "Nein")];

/// 🧱️ Construction types of a thermal zone.
pub const HEAVINESS: &[InputChoice] = &[
    choice("heavy", "Heavy construction", "Schwere Bauweise"),
    choice("medium", "Medium construction", "Mittlere Bauweise"),
    choice("light", "Light construction", "Leichte Bauweise"),
];

/// 🌙️ Night ventilation of a thermal zone.
pub const NIGHT: &[InputChoice] = &[
    choice("none", "No night ventilation", "Keine Nachtlüftung"),
    choice("moderate", "Increased night ventilation", "Erhöhte Nachtlüftung"),
    choice("high", "High night ventilation", "Hohe Nachtlüftung"),
];

/// 🧭️ Window orientations.
pub const ORIENT: &[InputChoice] = &[
    choice("N", "North", "Nord"),
    choice("NE", "Northeast", "Nordost"),
    choice("E", "East", "Ost"),
    choice("SE", "Southeast", "Südost"),
    choice("S", "South", "Süd"),
    choice("SW", "Southwest", "Südwest"),
    choice("W", "West", "West"),
    choice("NW", "Northwest", "Nordwest"),
];

/// 🏗️ Kinds of envelope elements.
pub const KIND: &[InputChoice] = &[
    choice("wall", "Wall", "Wand"),
    choice("roof", "Roof", "Dach"),
    choice("floor", "Floor", "Fußboden"),
    choice("window", "Window", "Fenster"),
    choice("door", "Door", "Tür"),
    choice("frameOpaque", "Opaque frame part", "Opaker Rahmenanteil"),
    choice("rollerShutterBox", "Roller shutter box", "Rollladenkasten"),
];

/// ↔️ What an envelope element adjoins.
pub const ADJACENT: &[InputChoice] = &[
    choice("exterior", "Exterior", "Außenluft"),
    choice("ground", "Ground", "Erdreich"),
    choice("cellar", "Unheated cellar or unventilated crawl space", "Unbeheizter Keller oder nicht belüfteter Kriechkeller"),
    choice("garage", "Garage, passage or ventilated crawl space", "Garage, Durchfahrt oder belüfteter Kriechkeller"),
    choice("unheated", "Unheated space", "Unbeheizter Raum"),
    choice("otherHeated", "Other heated space", "Anderer beheizter Raum"),
];

/// 🌉️ Equivalence categories of Beiblatt 2.
pub const BB2: &[InputChoice] = &[
    choice("categoryA", "Beiblatt 2 category A (equivalent)", "Beiblatt 2 Kategorie A (äquivalent)"),
    choice("categoryB", "Beiblatt 2 category B (equivalent)", "Beiblatt 2 Kategorie B (äquivalent)"),
    choice("detailed", "Detailed ψ (not catalogue-equivalent)", "Detailliertes ψ (nicht katalogäquivalent)"),
];

/// 🔧️ Application types of DIN 4108-10.
pub const APPLICATION: &[InputChoice] = &[
    choice("DAD", "Roof external (DAD)", "Dach außenseitig (DAD)"),
    choice("DAA", "Roof under waterproofing (DAA)", "Dach unter Abdichtung (DAA)"),
    choice("DUK", "Inverted roof (DUK)", "Umkehrdach (DUK)"),
    choice("DZ", "Roof between rafters (DZ)", "Dach zwischen Sparren (DZ)"),
    choice("DI", "Ceiling or roof from below (DI)", "Decke oder Dach unterseitig (DI)"),
    choice("DEO", "Floor under screed (DEO)", "Fußboden unter Estrich (DEO)"),
    choice("DES", "Floor impact sound (DES)", "Fußboden Trittschall (DES)"),
    choice("WAB", "External wall behind cladding (WAB)", "Außenwand hinter Bekleidung (WAB)"),
    choice("WAA", "External wall behind waterproofing (WAA)", "Außenwand hinter Abdichtung (WAA)"),
    choice("WAP", "ETICS external wall (WAP)", "WDVS Außenwand (WAP)"),
    choice("WZ", "Two-leaf wall, cavity insulation (WZ)", "Zweischalige Wand, Kerndämmung (WZ)"),
    choice("WH", "Timber frame and panel construction (WH)", "Holzrahmen- und Holztafelbauweise (WH)"),
    choice("WI", "Internal wall insulation (WI)", "Innendämmung Wand (WI)"),
    choice("WTH", "Between party walls of houses (WTH)", "Zwischen Haustrennwänden (WTH)"),
    choice("WTR", "Wall between rooms (WTR)", "Raumtrennwand (WTR)"),
    choice("PW", "Wall against soil, outside the waterproofing (PW)", "Wand gegen Erdreich, außerhalb der Abdichtung (PW)"),
    choice("PB", "Under the floor slab, against soil (PB)", "Unter der Bodenplatte, gegen Erdreich (PB)"),
];

/// 🏋️ Compressive property classes.
pub const COMPRESSIVE: &[InputChoice] = &[
    choice("dh", "Compressive load dh (high)", "Druckbeanspruchung dh (hoch)"),
    choice("ds", "Compressive load ds (very high)", "Druckbeanspruchung ds (sehr hoch)"),
    choice("dm", "Compressive load dm (medium)", "Druckbeanspruchung dm (mittel)"),
    choice("dk", "Compressive load dk (none)", "Druckbeanspruchung dk (keine)"),
    choice("dx", "Compressive load dx (extremely high)", "Druckbeanspruchung dx (extrem hoch)"),
];

/// 💧️ Water-absorption classes.
pub const WATER: &[InputChoice] = &[
    choice("wk", "Water absorption wk", "Wasseraufnahme wk"),
    choice("wf", "Water absorption wf", "Wasseraufnahme wf"),
    choice("wd", "Water absorption wd", "Wasseraufnahme wd"),
];

/// 🪢️ Tensile property classes.
pub const TENSILE: &[InputChoice] = &[
    choice("tk", "Class tk (meaning not confirmed)", "Klasse tk (Bedeutung nicht bestätigt)"),
    choice("tf", "Class tf (meaning not confirmed)", "Klasse tf (Bedeutung nicht bestätigt)"),
];

/// 🔊️ Acoustic property classes.
pub const ACOUSTIC: &[InputChoice] = &[
    choice("sh", "Acoustic class sh", "Schwingungsgruppe sh"),
    choice("sm", "Acoustic class sm", "Schwingungsgruppe sm"),
    choice("sg", "Acoustic class sg", "Schwingungsgruppe sg"),
];

/// 🧱️ The materials with a design thermal conductivity.
pub const MATERIAL: &[InputChoice] = &[
    choice("mineral_wool", "Mineral wool", "Mineralwolle"),
    choice("glass_wool", "Glass wool", "Glaswolle"),
    choice("rock_wool", "Rock wool", "Steinwolle"),
    choice("eps", "EPS insulation", "EPS-Dämmstoff"),
    choice("eps_w", "EPS-W insulation", "EPS-W-Dämmstoff"),
    choice("xps", "XPS insulation", "XPS-Dämmstoff"),
    choice("pu", "PU insulation", "PU-Dämmstoff"),
    choice("pir", "PIR insulation", "PIR-Dämmstoff"),
    choice("brick", "Brick", "Mauerziegel"),
    choice("masonry", "Masonry", "Mauerwerk"),
    choice("concrete", "Concrete", "Beton"),
    choice("gypsum_plaster", "Gypsum plaster", "Gipsputz"),
    choice("gypsum", "Gypsum", "Gips"),
    choice("mineral_render", "Mineral render", "Mineralputz"),
    choice("screed", "Screed", "Estrich"),
    choice("pe_foil", "PE vapour barrier", "PE-Dampfbremse"),
    choice("timber", "Timber", "Bauholz"),
    choice("wood", "Wood", "Holz"),
    choice("softwood", "Softwood", "Nadelholz"),
    choice("osb", "OSB board", "OSB-Platte"),
    choice("aerated_concrete", "Aerated concrete", "Porenbeton"),
    choice("lime_sandstone", "Lime sandstone", "Kalksandstein"),
];

/// 🗂️ Every picker of the document with the values it offers.
pub const FIELDS: &[(&str, &[InputChoice])] = &[
    ("climateZone", CLIMATE),
    ("usage", USAGE),
    ("hasMechanicalVentilation", BOOL),
    ("bb2DetailsConform", BOOL),
    ("zones[].heaviness", HEAVINESS),
    ("zones[].nightVentilation", NIGHT),
    ("zones[].windows[].orientation", ORIENT),
    ("elements[].kind", KIND),
    ("elements[].adjacent", ADJACENT),
    ("elements[].layers[].materialId", MATERIAL),
    ("elements[].layers[].applicationType", APPLICATION),
    ("elements[].layers[].compressiveClass", COMPRESSIVE),
    ("elements[].layers[].waterClass", WATER),
    ("elements[].layers[].tensileClass", TENSILE),
    ("elements[].layers[].acousticClass", ACOUSTIC),
    ("elements[].layers[].segments[].materialId", MATERIAL),
    ("thermalBridges[].bb2Type", BB2),
];

/// 🏷️ The label of a stored value in both languages, the value itself when it is none of the offered ones.
pub fn label(choices: &[InputChoice], value: &str) -> LocalizedCopy {
    choices.iter().find(|choice| choice.value == value).map_or_else(|| LocalizedCopy::new(value, value), |choice| LocalizedCopy::new(choice.en, choice.de))
}

/// ☑️ Yes or no in both languages.
pub fn yes_no(flag: bool) -> LocalizedCopy {
    label(BOOL, if flag { "true" } else { "false" })
}

/// 📋️ The labels of several stored values as one list in both languages.
pub fn labels<'a>(choices: &[InputChoice], values: impl IntoIterator<Item = &'a str>) -> LocalizedCopy {
    let (en, de): (Vec<String>, Vec<String>) = values.into_iter().map(|value| label(choices, value)).map(|name| (name.en, name.de)).unzip();
    LocalizedCopy::new(en.join("; "), de.join("; "))
}
