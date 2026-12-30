//! 🏷️ DIN 4108 FieldSpec lookup — SI display units + human en/de choice labels (`[]` wildcards).

use semio_s_artifact_norm_din4108_scene::{choices, design_cases::Din4108Cases};
use semio_s_plugin_norm_compliance::design_case::{CaseCatalogue, InputChoice};
use semio_s_plugin_norm_app_surface::{case_input_field_meta, lookup_norm_field_meta, NormFieldChoice, FieldSpec, UnitId};

const fn offered<const N: usize>(choices: &[InputChoice]) -> [NormFieldChoice; N] {
    let mut list = [NormFieldChoice { value: "", label_en: "", label_de: "" }; N];
    let mut index = 0;
    while index < N {
        list[index] = NormFieldChoice { value: choices[index].value, label_en: choices[index].en, label_de: choices[index].de };
        index += 1;
    }
    list
}

const CLIMATE: &[NormFieldChoice] = &offered::<{ choices::CLIMATE.len() }>(choices::CLIMATE);
const USAGE: &[NormFieldChoice] = &offered::<{ choices::USAGE.len() }>(choices::USAGE);
const BOOL: &[NormFieldChoice] = &offered::<{ choices::BOOL.len() }>(choices::BOOL);
const HEAVINESS: &[NormFieldChoice] = &offered::<{ choices::HEAVINESS.len() }>(choices::HEAVINESS);
const NIGHT: &[NormFieldChoice] = &offered::<{ choices::NIGHT.len() }>(choices::NIGHT);
const ORIENT: &[NormFieldChoice] = &offered::<{ choices::ORIENT.len() }>(choices::ORIENT);
const KIND: &[NormFieldChoice] = &offered::<{ choices::KIND.len() }>(choices::KIND);
const ADJACENT: &[NormFieldChoice] = &offered::<{ choices::ADJACENT.len() }>(choices::ADJACENT);
const BB2: &[NormFieldChoice] = &offered::<{ choices::BB2.len() }>(choices::BB2);
const MATERIAL: &[NormFieldChoice] = &offered::<{ choices::MATERIAL.len() }>(choices::MATERIAL);
const APPLICATION: &[NormFieldChoice] = &offered::<{ choices::APPLICATION.len() }>(choices::APPLICATION);
const COMPRESSIVE: &[NormFieldChoice] = &offered::<{ choices::COMPRESSIVE.len() }>(choices::COMPRESSIVE);
const WATER: &[NormFieldChoice] = &offered::<{ choices::WATER.len() }>(choices::WATER);
const TENSILE: &[NormFieldChoice] = &offered::<{ choices::TENSILE.len() }>(choices::TENSILE);
const ACOUSTIC: &[NormFieldChoice] = &offered::<{ choices::ACOUSTIC.len() }>(choices::ACOUSTIC);

pub(crate) const TABLE: &[(&str, FieldSpec)] = &[
    ("cases", FieldSpec::new("Design cases", "Nachweisfälle")),
    ("cases[].id", FieldSpec::new("Case id", "Fall-Id")),
    ("cases[].labelEn", FieldSpec::new("Case label (English)", "Fallbezeichnung (Englisch)")),
    ("cases[].labelDe", FieldSpec::new("Case label (German)", "Fallbezeichnung (Deutsch)")),
    ("cases[].entryId", FieldSpec::new("Catalogue entry", "Katalogeintrag")),
    ("cases[].numbers", FieldSpec::new("Case numbers", "Fallzahlen")),
    ("cases[].numbers[].id", FieldSpec::new("Number id", "Zahlen-Id")),
    ("cases[].numbers[].value", FieldSpec::new("Number value", "Zahlenwert")),
    ("cases[].texts", FieldSpec::new("Case texts", "Falltexte")),
    ("cases[].texts[].id", FieldSpec::new("Text id", "Text-Id")),
    ("cases[].texts[].value", FieldSpec::new("Text value", "Textwert")),
    ("climateZone", FieldSpec::choice("Climate zone", "Klimazone", CLIMATE)),
    ("usage", FieldSpec::choice("Usage", "Nutzung", USAGE)),
    ("tIntC", FieldSpec::quantity("Indoor air temperature", "Raumlufttemperatur", UnitId::Celsius)),
    ("rhInt", FieldSpec::quantity("Indoor relative humidity", "Relative Raumluftfeuchte", UnitId::One)),
    ("hasMechanicalVentilation", FieldSpec::choice("Mechanical ventilation", "Mechanische Lüftung", BOOL)),
    ("airtightnessN50", FieldSpec::quantity("Airtightness n₅₀", "Luftdichtheit n₅₀", UnitId::PerHour)),
    ("bb2DetailsConform", FieldSpec::choice("Beiblatt 2 details conform", "Beiblatt-2-Details konform", BOOL)),
    ("zones", FieldSpec::new("Thermal zones", "Thermische Zonen")),
    ("zones[].id", FieldSpec::new("Zone id", "Zonen-Id")),
    ("zones[].floorAreaM2", FieldSpec::quantity("Floor area", "Fußbodenfläche", UnitId::SquareMetre)),
    ("zones[].heaviness", FieldSpec::choice("Thermal heaviness", "Bauweise", HEAVINESS)),
    ("zones[].nightVentilation", FieldSpec::choice("Night ventilation", "Nachtlüftung", NIGHT)),
    ("zones[].windows", FieldSpec::new("Windows", "Fenster")),
    ("zones[].windows[].id", FieldSpec::new("Window id", "Fenster-Id")),
    ("zones[].windows[].orientation", FieldSpec::choice("Orientation", "Orientierung", ORIENT)),
    ("zones[].windows[].inclinationDeg", FieldSpec::quantity("Inclination", "Neigung", UnitId::Degree)),
    ("zones[].windows[].areaM2", FieldSpec::quantity("Area", "Fläche", UnitId::SquareMetre)),
    ("zones[].windows[].gValue", FieldSpec::quantity("Total solar energy transmittance g", "Gesamtenergiedurchlassgrad g", UnitId::One)),
    ("zones[].windows[].shadingFc", FieldSpec::quantity("Shading reduction factor F_c", "Abminderungsfaktor F_c", UnitId::One)),
    ("elements", FieldSpec::new("Envelope elements", "Hüllflächen")),
    ("elements[].id", FieldSpec::new("Element id", "Bauteil-Id")),
    ("elements[].kind", FieldSpec::choice("Element kind", "Bauteilart", KIND)),
    ("elements[].zoneId", FieldSpec::new("Zone id", "Zonen-Id")),
    ("elements[].orientationDeg", FieldSpec::quantity("Orientation angle", "Orientierungswinkel", UnitId::Degree)),
    ("elements[].inclinationDeg", FieldSpec::quantity("Inclination", "Neigung", UnitId::Degree)),
    ("elements[].adjacent", FieldSpec::choice("Adjacent space", "Angrenzender Bereich", ADJACENT)),
    ("elements[].areaM2", FieldSpec::quantity("Area", "Fläche", UnitId::SquareMetre)),
    ("elements[].deltaUG", FieldSpec::quantity("Air void correction ΔU_g (0 if none)", "Luftschichtkorrektur ΔU_g (0, falls keine)", UnitId::WattPerSquareMetreKelvin)),
    ("elements[].deltaUF", FieldSpec::quantity("Fastener correction ΔU_f (0 if none)", "Befestigungskorrektur ΔU_f (0, falls keine)", UnitId::WattPerSquareMetreKelvin)),
    ("elements[].deltaUR", FieldSpec::quantity("Inverted roof correction ΔU_r (0 if none)", "Umkehrdachkorrektur ΔU_r (0, falls keine)", UnitId::WattPerSquareMetreKelvin)),
    ("elements[].layers", FieldSpec::new("Layers (interior→exterior)", "Schichten (innen→außen)")),
    ("elements[].layers[].id", FieldSpec::new("Layer id", "Schicht-Id")),
    ("elements[].layers[].materialId", FieldSpec::choice("Material", "Baustoff", MATERIAL)),
    ("elements[].layers[].thicknessM", FieldSpec::quantity("Thickness", "Dicke", UnitId::Metre)),
    ("elements[].layers[].lambda", FieldSpec::quantity("Design thermal conductivity λ", "Bemessungswärmeleitfähigkeit λ", UnitId::WattPerMetreKelvin)),
    ("elements[].layers[].mu", FieldSpec::quantity("Water vapour resistance factor μ", "Wasserdampf-Diffusionswiderstandszahl μ", UnitId::One)),
    ("elements[].layers[].density", FieldSpec::quantity("Density", "Rohdichte", UnitId::KilogramPerCubicMetre)),
    ("elements[].layers[].applicationType", FieldSpec::choice("DIN 4108-10 application type", "DIN 4108-10 Anwendungsgebiet", APPLICATION)),
    ("elements[].layers[].compressiveClass", FieldSpec::choice("Compressive property class", "Druckfestigkeitsklasse", COMPRESSIVE)),
    ("elements[].layers[].waterClass", FieldSpec::choice("Water-absorption class", "Wasseraufnahmeklasse", WATER)),
    ("elements[].layers[].tensileClass", FieldSpec::choice("Tensile property class", "Zugfestigkeitsklasse", TENSILE)),
    ("elements[].layers[].acousticClass", FieldSpec::choice("Acoustic property class", "Schwingungsgruppe", ACOUSTIC)),

    ("elements[].layers[].segments", FieldSpec::new("Inhomogeneous segments (ISO 6946 §6.7)", "Inhomogene Abschnitte (ISO 6946 §6.7)")),
    ("elements[].layers[].segments[].id", FieldSpec::new("Segment id", "Abschnitt-Id")),
    ("elements[].layers[].segments[].materialId", FieldSpec::choice("Segment material", "Baustoff des Abschnitts", MATERIAL)),
    ("elements[].layers[].segments[].fraction", FieldSpec::quantity("Area fraction", "Flächenanteil", UnitId::One)),
    ("elements[].layers[].segments[].lambda", FieldSpec::quantity("Segment λ", "Abschnitt λ", UnitId::WattPerMetreKelvin)),
    ("elements[].layers[].segments[].mu", FieldSpec::quantity("Segment μ", "Abschnitt μ", UnitId::One)),
    ("elements[].layers[].segments[].density", FieldSpec::quantity("Segment density", "Abschnittsrohdichte", UnitId::KilogramPerCubicMetre)),
    ("thermalBridges", FieldSpec::new("Thermal bridges", "Wärmebrücken")),
    ("thermalBridges[].id", FieldSpec::new("Bridge id", "Wärmebrücken-Id")),
    ("thermalBridges[].psi", FieldSpec::quantity("Linear thermal transmittance ψ", "Längenbezogener Wärmedurchgangskoeffizient ψ", UnitId::WattPerMetreKelvin)),
    ("thermalBridges[].lengthM", FieldSpec::quantity("Length", "Länge", UnitId::Metre)),
    ("thermalBridges[].bb2Type", FieldSpec::choice("Beiblatt 2 equivalence category", "Beiblatt-2-Äquivalenzkategorie", BB2)),
];

/// 🏷️ Exact / `[]`-wildcard metadata for the DIN 4108 envelope subject.
fn describe_din4108_field(path: &str) -> Option<FieldSpec> {
    case_input_field_meta(Din4108Cases::vocabulary(), path).or_else(|| lookup_norm_field_meta(TABLE, path))
}

/// 🛡️ Descriptive field metadata admitted by the family's actual native setter vocabulary.
pub fn din4108_field_meta(path: &str) -> Option<FieldSpec> {
    semio_s_plugin_norm_app_surface::admit_list_meta(
        semio_s_plugin_norm_app_surface::admit_field_meta(
        describe_din4108_field(path),
        semio_s_artifact_norm_din4108_mutations::EDIT_RULES.can_set_field(path),
        ),
        semio_s_artifact_norm_din4108_mutations::EDIT_RULES.can_insert_item(path),
        semio_s_artifact_norm_din4108_mutations::EDIT_RULES.can_remove_item(path, semio_s_artifact_norm_din4108_mutations::ID_REMOVALS.iter().map(|rule| rule.path)),
    )
}
