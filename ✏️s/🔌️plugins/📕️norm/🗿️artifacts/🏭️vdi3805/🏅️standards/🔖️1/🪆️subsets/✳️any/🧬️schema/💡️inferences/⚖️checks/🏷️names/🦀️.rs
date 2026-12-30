//! 🏷️ Names: how a stored choice, attribute key, language or field reads in a report or drawing text, in English and German. A value this program does not know is quoted as it is stored.

use semio_s_artifact_norm_vdi3805_model::{CONNECTION_TYPE_ROWS, PRESSURE_CLASS_ROWS};
use semio_s_plugin_norm_compliance::{LocalizedCopy, UnitId};

/// 🏷️ `(stored code, English name, German name)`.
pub type CodeName = (&'static str, &'static str, &'static str);

pub const FUEL_TYPE_NAMES: &[CodeName] = &[
    ("gas", "Natural gas", "Erdgas"),
    ("oil", "Fuel oil", "Heizöl"),
    ("electric", "Electric", "Elektrisch"),
    ("biomass", "Biomass", "Biomasse"),
    ("district", "District heat", "Fernwärme"),
];

pub const CONNECTION_MEDIUM_NAMES: &[CodeName] = &[
    ("water", "Water", "Wasser"),
    ("air", "Air", "Luft"),
    ("glycol", "Glycol mixture", "Glykolgemisch"),
    ("steam", "Steam", "Dampf"),
    ("refrigerant", "Refrigerant", "Kältemittel"),
];

pub const TYPE_CODE_NAMES: &[CodeName] = &[
    ("STD", "Standard", "Standard"),
    ("STD-A", "Standard A", "Standard A"),
    ("STD-B", "Standard B", "Standard B"),
    ("TYPE-A", "Type A", "Typ A"),
    ("TYPE-B", "Type B", "Typ B"),
    ("TYPE-C", "Type C", "Typ C"),
    ("DEFAULT", "Default", "Vorgabe"),
];

const LANGUAGE_NAMES: &[CodeName] = &[("de", "German", "Deutsch"), ("en", "English", "Englisch")];

/// 🔑️ An attribute of a sheet: its key in record 210, its field in the typed attributes (empty without one), the unit of each, and its name.
pub struct AttributeName {
    pub key: &'static str,
    pub key_unit: &'static str,
    pub field: &'static str,
    pub field_unit: &'static str,
    pub en: &'static str,
    pub de: &'static str,
}

const fn attribute(key: &'static str, key_unit: &'static str, field: &'static str, field_unit: &'static str, en: &'static str, de: &'static str) -> AttributeName {
    AttributeName { key, key_unit, field, field_unit, en, de }
}

pub const ATTRIBUTE_NAMES: &[AttributeName] = &[
    attribute("dn", "", "dn", "", "Nominal diameter DN", "Nennweite DN"),
    attribute("kvs", "m³/h", "kvsM3S", "m³/s", "Flow coefficient kvs", "Durchflusskoeffizient kvs"),
    attribute("pressure_class", "", "pressureClass", "", "Pressure class", "Druckstufe"),
    attribute("connection_type", "", "connectionType", "", "Connection type", "Anschlussart"),
    attribute("authority_min", "", "authorityMin", "", "Minimum authority", "Kleinste Ventilautorität"),
    attribute("authority_max", "", "authorityMax", "", "Maximum authority", "Größte Ventilautorität"),
    attribute("standard_output_w", "W", "standardOutputW", "W", "Standard output", "Normwärmeleistung"),
    attribute("n", "", "heatExponentN", "", "Heat exponent n", "Heizexponent n"),
    attribute("length_m", "m", "lengthM", "m", "Radiator length", "Heizkörperlänge"),
    attribute("height_m", "m", "heightM", "m", "Radiator height", "Heizkörperhöhe"),
    attribute("depth_m", "m", "depthM", "m", "Radiator depth", "Heizkörpertiefe"),
    attribute("dn_suction", "", "dnSuction", "", "Suction DN", "Saugseitige DN"),
    attribute("dn_discharge", "", "dnDischarge", "", "Discharge DN", "Druckseitige DN"),
    attribute("nominal_flow_m3_s", "m³/s", "nominalFlowM3S", "m³/s", "Nominal flow", "Nennvolumenstrom"),
    attribute("nominal_head_m", "m", "nominalHeadM", "m", "Nominal head", "Nennförderhöhe"),
    attribute("motor_power_w", "W", "motorPowerW", "W", "Motor power", "Motorleistung"),
    attribute("hydraulic_efficiency", "", "hydraulicEfficiency", "", "Hydraulic efficiency", "Hydraulischer Wirkungsgrad"),
    attribute("nominal_heat_output_w", "W", "nominalHeatOutputW", "W", "Nominal heat output", "Nennwärmeleistung"),
    attribute("fuel_type", "", "fuelType", "", "Fuel type", "Energieträger"),
    attribute("flow_temp_max_c", "°C", "flowTempMaxC", "°C", "Maximum flow temperature", "Maximale Vorlauftemperatur"),
    attribute("return_temp_min_c", "°C", "returnTempMinC", "°C", "Minimum return temperature", "Minimale Rücklauftemperatur"),
    attribute("product_group", "", "", "", "Product group", "Produktgruppe"),
    attribute("type_code", "", "", "", "Type code", "Typcode"),
    attribute("filter_class", "", "", "", "Filter class", "Filterklasse"),
    attribute("airflow_m3_s", "m³/s", "", "", "Air flow", "Luftvolumenstrom"),
    attribute("pressure_drop_pa", "Pa", "", "", "Pressure drop", "Druckverlust"),
];

/// 🧭️ `(last part of a field path, English name, German name)` of every other field a report names.
const FIELD_NAMES: &[CodeName] = &[
    ("catalog", "Catalogue", "Katalog"),
    ("products", "Products", "Produkte"),
    ("manufacturer", "Manufacturer code", "Herstellercode"),
    ("charset", "Character set", "Zeichensatz"),
    ("recordCount", "Record count", "Satzanzahl"),
    ("id", "Id", "ID"),
    ("articleNumber", "Article number", "Artikelnummer"),
    ("manufacturerCode", "Manufacturer code", "Herstellercode"),
    ("productGroup", "Product group", "Produktgruppe"),
    ("title", "Titles", "Titel"),
    ("records", "Native records", "Nativsätze"),
    ("family", "Record family", "Satzart"),
    ("geometryRef", "Geometry reference", "Geometriereferenz"),
    ("functionRefs", "Curve references", "Kennlinienreferenzen"),
    ("attributes", "Sheet attributes", "Blattmerkmale"),
    ("accessories", "Accessories", "Zubehör"),
    ("accessoryId", "Accessory product id", "Zubehör-Produkt-ID"),
    ("components", "Components", "Komponenten"),
    ("componentId", "Component product id", "Komponenten-Produkt-ID"),
    ("extensions", "Extensions", "Erweiterungen"),
    ("geometry", "Geometries", "Geometrien"),
    ("curves", "Characteristic curves", "Kennlinien"),
    ("points", "Curve points", "Kennlinienpunkte"),
    ("editionProfile", "Edition profile", "Ausgabenprofil"),
    ("statedZeros", "Stated zeros", "Bestätigte Nullen"),
    ("minX", "Smallest x", "Kleinstes x"),
    ("minY", "Smallest y", "Kleinstes y"),
    ("minZ", "Smallest z", "Kleinstes z"),
    ("maxX", "Largest x", "Größtes x"),
    ("maxY", "Largest y", "Größtes y"),
    ("maxZ", "Largest z", "Größtes z"),
    ("position[0]", "Position x", "Lage x"),
    ("position[1]", "Position y", "Lage y"),
    ("position[2]", "Position z", "Lage z"),
    ("direction[0]", "Direction x", "Richtung x"),
    ("direction[1]", "Direction y", "Richtung y"),
    ("direction[2]", "Direction z", "Richtung z"),
    ("diameterMm", "Diameter", "Durchmesser"),
    ("xUnit.siFactor", "SI factor of the x unit", "SI-Faktor der x-Einheit"),
    ("yUnit.siFactor", "SI factor of the y unit", "SI-Faktor der y-Einheit"),
    ("x", "x", "x"),
    ("y", "y", "y"),
];

/// 📍️ `(list, English name of one row, German name of one row)`.
const ROW_NAMES: &[CodeName] = &[
    ("products", "product", "Produkt"),
    ("records", "record", "Satz"),
    ("functionRefs", "curve reference", "Kennlinienreferenz"),
    ("accessories", "accessory", "Zubehör"),
    ("components", "component", "Komponente"),
    ("geometry", "geometry", "Geometrie"),
    ("connections", "connection", "Anschluss"),
    ("curves", "characteristic curve", "Kennlinie"),
    ("points", "point", "Punkt"),
];

/// 💬️ Stored text as it stands, marked as a quotation.
pub fn quoted(text: &str) -> LocalizedCopy {
    if text.is_empty() { LocalizedCopy::new("(empty)", "(leer)") } else { LocalizedCopy::new(format!("`{text}`"), format!("`{text}`")) }
}

fn found(names: &[CodeName], code: &str) -> Option<LocalizedCopy> {
    names.iter().find(|(known, _, _)| *known == code).map(|(_, en, de)| LocalizedCopy::new(*en, *de))
}

fn named(names: &[CodeName], code: &str) -> LocalizedCopy {
    found(names, code).unwrap_or_else(|| quoted(code))
}

pub fn fuel_type_name(code: &str) -> LocalizedCopy {
    named(FUEL_TYPE_NAMES, code)
}

pub fn connection_medium_name(code: &str) -> LocalizedCopy {
    named(CONNECTION_MEDIUM_NAMES, code)
}

pub fn connection_type_name(code: &str) -> LocalizedCopy {
    named(CONNECTION_TYPE_ROWS, code)
}

pub fn pressure_class_name(code: &str) -> LocalizedCopy {
    PRESSURE_CLASS_ROWS.iter().find(|(known, _)| *known == code).map_or_else(|| quoted(code), |(_, bar)| LocalizedCopy::new(format!("PN {bar}"), format!("PN {bar}")))
}

pub fn language_name(locale: &str) -> LocalizedCopy {
    named(LANGUAGE_NAMES, locale)
}

fn with_details(row: &AttributeName, details: [&LocalizedCopy; 2]) -> LocalizedCopy {
    let told = |name: &str, pick: fn(&LocalizedCopy) -> &str| {
        let held: Vec<&str> = details.into_iter().map(pick).filter(|detail| !detail.is_empty()).collect();
        if held.is_empty() { name.to_owned() } else { format!("{name} ({})", held.join(", ")) }
    };
    LocalizedCopy::new(told(row.en, |detail| detail.en.as_ref()), told(row.de, |detail| detail.de.as_ref()))
}

fn attribute_told(key: &str, with_key: bool) -> LocalizedCopy {
    let stored = quoted(key);
    let Some(row) = ATTRIBUTE_NAMES.iter().find(|row| row.key.eq_ignore_ascii_case(key)) else {
        return LocalizedCopy::new(format!("Attribute {}", stored.en), format!("Attribut {}", stored.de));
    };
    let told = if with_key { LocalizedCopy::new(format!("key {}", stored.en), format!("Schlüssel {}", stored.de)) } else { LocalizedCopy::new("", "") };
    with_details(row, [&LocalizedCopy::new(row.key_unit, row.key_unit), &told])
}

/// 🔑️ An attribute with its unit and the key under which record 210 stores it, for texts whose reader looks it up in the file: "Air flow (m³/s, key `airflow_m3_s`)".
pub fn attribute_name(key: &str) -> LocalizedCopy {
    attribute_told(key, true)
}

/// 🏷️ An attribute of record 210 with its unit alone: "Air flow (m³/s)"; an unknown key is quoted.
pub fn attribute_label(key: &str) -> LocalizedCopy {
    attribute_told(key, false)
}

/// 🏷️ A field of the typed attributes with the unit it is entered in: `nominalFlowM3S` reads "Nominal flow (m³/s)".
pub fn attribute_field_name(field: &str) -> LocalizedCopy {
    let none = LocalizedCopy::new("", "");
    ATTRIBUTE_NAMES.iter().find(|row| !row.field.is_empty() && row.field == field).map_or_else(|| quoted(field), |row| with_details(row, [&LocalizedCopy::new(row.field_unit, row.field_unit), &none]))
}

/// 🔢️ The value of an attribute by its name when the attribute has a list of choices, quoted otherwise.
pub fn attribute_value_name(key: &str, value: &str) -> LocalizedCopy {
    match key.to_ascii_lowercase().as_str() {
        "fuel_type" => fuel_type_name(value),
        "connection_type" => connection_type_name(value),
        "pressure_class" => pressure_class_name(value),
        "type_code" => named(TYPE_CODE_NAMES, value),
        _ => quoted(value),
    }
}

/// 🎚️ The choices of the attribute `key` of record 210 with their names, in the order of the list; none for a free entry.
pub fn attribute_choices(key: &str) -> Vec<(&'static str, LocalizedCopy)> {
    let codes: Vec<&'static str> = match key.to_ascii_lowercase().as_str() {
        "fuel_type" => FUEL_TYPE_NAMES.iter().map(|row| row.0).collect(),
        "connection_type" => CONNECTION_TYPE_ROWS.iter().map(|row| row.0).collect(),
        "pressure_class" => PRESSURE_CLASS_ROWS.iter().map(|row| row.0).collect(),
        "type_code" => TYPE_CODE_NAMES.iter().map(|row| row.0).collect(),
        _ => Vec::new(),
    };
    codes.into_iter().map(|code| (code, attribute_value_name(key, code))).collect()
}

/// 📐️ A stored unit in the one notation of the pictures and reports: `m3/h` reads "m³/h", an unknown unit stays as stored.
pub fn unit_sign(symbol: &str) -> &str {
    UnitId::lookup(symbol).map_or(symbol, |unit| unit.symbol())
}

/// ✂️ The parts of a field path; a point inside brackets belongs to the id there.
fn parts(path: &str) -> Vec<&str> {
    let (mut parts, mut start, mut depth) = (Vec::new(), 0, 0usize);
    for (at, sign) in path.char_indices() {
        match sign {
            '[' => depth += 1,
            ']' => depth = depth.saturating_sub(1),
            '.' if depth == 0 => {
                parts.push(&path[start..at]);
                start = at + 1;
            }
            _ => {}
        }
    }
    parts.push(&path[start..]);
    parts
}

fn row_name(part: &str) -> Option<LocalizedCopy> {
    let (list, row) = part.strip_suffix(']')?.split_once('[')?;
    let (_, en, de) = ROW_NAMES.iter().find(|(known, _, _)| *known == list)?;
    let place = match row.parse::<usize>() {
        Ok(index) => LocalizedCopy::new((index + 1).to_string(), (index + 1).to_string()),
        Err(_) => quoted(row.strip_prefix("id=").unwrap_or(row)),
    };
    Some(LocalizedCopy::new(format!("{en} {}", place.en), format!("{de} {}", place.de)))
}

/// 🧭️ The field at `path` in words, from its row to its name: `catalog.products[0].configuration.attributes.kvsM3S` reads "product 1, Flow coefficient kvs".
pub fn field_name(path: &str) -> LocalizedCopy {
    let parts = parts(path);
    let mut words: Vec<LocalizedCopy> = parts.iter().filter_map(|part| row_name(part)).collect();
    if let Some(last) = parts.last().filter(|last| row_name(last).is_none()) {
        let owner = parts.len().checked_sub(2).map_or("", |at| parts[at]);
        let own = if owner == "parameters" {
            let stored = quoted(last);
            LocalizedCopy::new(format!("parameter {}", stored.en), format!("Parameter {}", stored.de))
        } else {
            let typed = ATTRIBUTE_NAMES.iter().find(|row| row.field == *last).map(|row| LocalizedCopy::new(row.en, row.de));
            typed.or_else(|| found(FIELD_NAMES, &format!("{owner}.{last}"))).unwrap_or_else(|| named(FIELD_NAMES, last))
        };
        words.push(own);
    }
    let joined = |pick: fn(&LocalizedCopy) -> &str| words.iter().map(pick).collect::<Vec<_>>().join(", ");
    LocalizedCopy::new(joined(|word| word.en.as_ref()), joined(|word| word.de.as_ref()))
}

#[cfg(test)]
#[path = "../../🧪️tests/🏷️names/🦀️.rs"]
mod tests;
