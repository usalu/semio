//! 🏷️ VDI 3805 FieldSpec lookup — SI display units + en/de labels for the structured inputs editor.

use semio_s_plugin_norm_app_surface::{lookup_norm_field_meta, NormFieldChoice, FieldSpec, UnitId};

const PN: &[NormFieldChoice] = &[
    NormFieldChoice { value: "PN6", label_en: "PN 6", label_de: "PN 6" },
    NormFieldChoice { value: "PN10", label_en: "PN 10", label_de: "PN 10" },
    NormFieldChoice { value: "PN16", label_en: "PN 16", label_de: "PN 16" },
    NormFieldChoice { value: "PN25", label_en: "PN 25", label_de: "PN 25" },
    NormFieldChoice { value: "PN40", label_en: "PN 40", label_de: "PN 40" },
];
const FUEL: &[NormFieldChoice] = &[
    NormFieldChoice { value: "gas", label_en: "Natural gas", label_de: "Erdgas" },
    NormFieldChoice { value: "oil", label_en: "Fuel oil", label_de: "Heizöl" },
    NormFieldChoice { value: "electric", label_en: "Electric", label_de: "Elektrisch" },
    NormFieldChoice { value: "biomass", label_en: "Biomass", label_de: "Biomasse" },
    NormFieldChoice { value: "district", label_en: "District heat", label_de: "Fernwärme" },
];
const CONNECTION: &[NormFieldChoice] = &[
    NormFieldChoice { value: "flange", label_en: "Flanged", label_de: "Flansch" },
    NormFieldChoice { value: "thread", label_en: "Threaded", label_de: "Gewinde" },
    NormFieldChoice { value: "weld", label_en: "Welded", label_de: "Schweißanschluss" },
    NormFieldChoice { value: "press", label_en: "Press fit", label_de: "Pressverbindung" },
];
const FILTER: &[NormFieldChoice] = &[
    NormFieldChoice { value: "G4", label_en: "Coarse G4", label_de: "Grob G4" },
    NormFieldChoice { value: "M5", label_en: "Medium M5", label_de: "Mittel M5" },
    NormFieldChoice { value: "M6", label_en: "Medium M6", label_de: "Mittel M6" },
    NormFieldChoice { value: "F7", label_en: "Fine F7", label_de: "Fein F7" },
    NormFieldChoice { value: "F8", label_en: "Fine F8", label_de: "Fein F8" },
    NormFieldChoice { value: "F9", label_en: "Fine F9", label_de: "Fein F9" },
    NormFieldChoice { value: "ePM1", label_en: "ePM1", label_de: "ePM1" },
    NormFieldChoice { value: "ePM2_5", label_en: "ePM2.5", label_de: "ePM2,5" },
    NormFieldChoice { value: "ePM10", label_en: "ePM10", label_de: "ePM10" },
];
const TYPE_CODE: &[NormFieldChoice] = &[
    NormFieldChoice { value: "STD", label_en: "Standard", label_de: "Standard" },
    NormFieldChoice { value: "STD-A", label_en: "Standard A", label_de: "Standard A" },
    NormFieldChoice { value: "STD-B", label_en: "Standard B", label_de: "Standard B" },
    NormFieldChoice { value: "TYPE-A", label_en: "Type A", label_de: "Typ A" },
    NormFieldChoice { value: "TYPE-B", label_en: "Type B", label_de: "Typ B" },
    NormFieldChoice { value: "TYPE-C", label_en: "Type C", label_de: "Typ C" },
    NormFieldChoice { value: "DEFAULT", label_en: "Default", label_de: "Vorgabe" },
];
const MEDIUM: &[NormFieldChoice] = &[
    NormFieldChoice { value: "water", label_en: "Water", label_de: "Wasser" },
    NormFieldChoice { value: "air", label_en: "Air", label_de: "Luft" },
    NormFieldChoice { value: "glycol", label_en: "Glycol mixture", label_de: "Glykolgemisch" },
    NormFieldChoice { value: "steam", label_en: "Steam", label_de: "Dampf" },
    NormFieldChoice { value: "refrigerant", label_en: "Refrigerant", label_de: "Kältemittel" },
];
const EDITION: &[NormFieldChoice] = &[
    NormFieldChoice { value: "legacy", label_en: "Previous edition", label_de: "Vorherige Ausgabe" },
    NormFieldChoice { value: "current", label_en: "Current edition", label_de: "Aktuelle Ausgabe" },
];
const ATTR_KIND: &[NormFieldChoice] = &[
    NormFieldChoice { value: "valveHeating", label_en: "Heating control valve", label_de: "Heizungsstellventil" },
    NormFieldChoice { value: "radiator", label_en: "Radiator", label_de: "Heizkörper" },
    NormFieldChoice { value: "pumpHeating", label_en: "Heating pump", label_de: "Heizungspumpe" },
    NormFieldChoice { value: "heatGenerator", label_en: "Heat generator", label_de: "Wärmeerzeuger" },
    NormFieldChoice { value: "generic", label_en: "Generic product", label_de: "Generisches Produkt" },
];

const fn m(label_en: &'static str, label_de: &'static str, unit: Option<UnitId>) -> FieldSpec {
    match unit {
        Some(unit) => FieldSpec::quantity(label_en, label_de, unit),
        None => FieldSpec::new(label_en, label_de),
    }
}

/// 🔒️ `spec` shown with its label and without a picker, for a value that follows from other entries.
const fn derived(spec: FieldSpec) -> FieldSpec {
    FieldSpec { read_only: true, ..spec }
}

/// 🔬️ `spec` shown with `precision` decimals, for values far below one.
const fn fine(spec: FieldSpec, precision: u8) -> FieldSpec {
    FieldSpec { precision, ..spec }
}

const TABLE: &[(&str, FieldSpec)] = &[
    ("catalog", m("Catalogue", "Katalog", None)),
    ("catalog.file", m("Catalogue file header", "Katalogdateikopf", None)),
    ("catalog.file.headerVersion", m("Header version", "Kopfversion", None)),
    ("catalog.file.manufacturer", m("Manufacturer code", "Herstellercode", None)),
    ("catalog.file.buildingSystemNumber", m("Building system number", "Gewerknummer", None)),
    ("catalog.file.buildingSystemNumber.systemCode", m("System code", "Systemcode", None)),
    ("catalog.file.buildingSystemNumber.subsystem", m("Subsystem", "Teilsystem", None)),
    ("catalog.file.buildingSystemNumber.sequence", m("Sequence", "Laufnummer", None)),
    ("catalog.file.created", m("Created date", "Erstellungsdatum", None)),
    ("catalog.file.charset", m("Character set", "Zeichensatz", None)),
    ("catalog.file.recordCount", m("Record count", "Satzanzahl", None)),
    ("catalog.file.extensions", m("Header extensions", "Kopferweiterungen", None)),
    ("catalog.file.extensions.fields", m("Extension fields", "Erweiterungsfelder", None)),
    ("limits.maxFileBytes", m("Max file bytes", "Max. Dateibytes", Some(UnitId::Byte))),
    ("limits.maxRecords", m("Max records", "Max. Datensätze", None)),
    ("limits.maxFieldLength", m("Max field length", "Max. Feldlänge", Some(UnitId::Byte))),
    ("limits.maxNestingDepth", m("Max nesting depth", "Max. Verschachtelungstiefe", None)),
    ("catalog.extensions", m("Catalogue extensions", "Katalogerweiterungen", None)),
    ("catalog.extensions.fields", m("Catalogue extension fields", "Katalog-Erweiterungsfelder", None)),
    ("catalog.products[]", m("Product", "Produkt", None)),
    ("catalog.products[].id", m("Product id", "Produkt-ID", None)),
    ("catalog.products[].identity", m("Product identity", "Produktidentität", None)),
    ("catalog.products[].identity.articleNumber", m("Article number", "Artikelnummer", None)),
    ("catalog.products[].identity.manufacturerCode", m("Manufacturer code", "Herstellercode", None)),
    ("catalog.products[].identity.productGroup", m("Product group", "Produktgruppe", None)),
    ("catalog.products[].title[]", m("Title", "Titel", None)),
    ("catalog.products[].title[].locale", m("Title language", "Titelsprache", None)),
    ("catalog.products[].title[].text", m("Title text", "Titeltext", None)),
    ("catalog.products[].sheet", m("Sheet (Blatt)", "Blatt", None)),
    ("catalog.products[].records[]", m("Native record", "Nativsatz", None)),
    ("catalog.products[].records[].family", m("Record family", "Satzfamilie", None)),
    ("catalog.products[].records[].fields[]", m("Record field", "Satzfeld", None)),
    ("catalog.products[].records[].extensions", m("Record extensions", "Satzerweiterungen", None)),
    ("catalog.products[].configuration", m("Configuration", "Konfiguration", None)),
    ("catalog.products[].configuration.id", m("Configuration id", "Konfigurations-ID", None)),
    ("catalog.products[].configuration.geometryRef", m("Geometry reference", "Geometriereferenz", None)),
    ("catalog.products[].configuration.functionRefs[]", m("Curve reference", "Kennlinienreferenz", None)),
    ("catalog.products[].configuration.attributes", m("Sheet attributes", "Blattattribute", None)),
    ("catalog.products[].configuration.attributes.kind", derived(FieldSpec::choice("Attribute kind", "Attributart", ATTR_KIND))),
    ("catalog.products[].configuration.attributes.dn", m("Nominal diameter DN", "Nennweite DN", None)),
    ("catalog.products[].configuration.attributes.kvsM3S", fine(m("Flow coefficient kvs", "Durchflusskoeffizient kvs", Some(UnitId::CubicMetrePerSecond)), 7)),
    ("catalog.products[].configuration.attributes.pressureClass", FieldSpec::choice("Pressure class", "Druckstufe", PN)),
    ("catalog.products[].configuration.attributes.connectionType", FieldSpec::choice("Connection type", "Anschlussart", CONNECTION)),
    ("catalog.products[].configuration.attributes.authorityMin", m("Minimum authority", "Kleinste Ventilautorität", None)),
    ("catalog.products[].configuration.attributes.authorityMax", m("Maximum authority", "Größte Ventilautorität", None)),
    ("catalog.products[].configuration.attributes.standardOutputW", m("Standard output", "Normwärmeleistung", Some(UnitId::Watt))),
    ("catalog.products[].configuration.attributes.heatExponentN", m("Heat exponent n", "Heizexponent n", None)),
    ("catalog.products[].configuration.attributes.lengthM", m("Radiator length", "Heizkörperlänge", Some(UnitId::Metre))),
    ("catalog.products[].configuration.attributes.heightM", m("Radiator height", "Heizkörperhöhe", Some(UnitId::Metre))),
    ("catalog.products[].configuration.attributes.depthM", m("Radiator depth", "Heizkörpertiefe", Some(UnitId::Metre))),
    ("catalog.products[].configuration.attributes.nominalFlowM3S", fine(m("Nominal flow", "Nennvolumenstrom", Some(UnitId::CubicMetrePerSecond)), 7)),
    ("catalog.products[].configuration.attributes.dnSuction", m("Suction DN", "Saugseitige DN", None)),
    ("catalog.products[].configuration.attributes.dnDischarge", m("Discharge DN", "Druckseitige DN", None)),
    ("catalog.products[].configuration.attributes.nominalHeadM", m("Nominal head", "Nennförderhöhe", Some(UnitId::Metre))),
    ("catalog.products[].configuration.attributes.motorPowerW", m("Motor power", "Motorleistung", Some(UnitId::Watt))),
    ("catalog.products[].configuration.attributes.hydraulicEfficiency", m("Hydraulic efficiency", "Hydraulischer Wirkungsgrad", None)),
    ("catalog.products[].configuration.attributes.qhCurveRef", m("Q-H curve reference", "Q-H-Kennlinienreferenz", None)),
    ("catalog.products[].configuration.attributes.nominalHeatOutputW", m("Nominal heat output", "Nennwärmeleistung", Some(UnitId::Watt))),
    ("catalog.products[].configuration.attributes.fuelType", FieldSpec::choice("Fuel type", "Energieträger", FUEL)),
    ("catalog.products[].configuration.attributes.flowTempMaxC", m("Maximum flow temperature", "Maximale Vorlauftemperatur", Some(UnitId::Celsius))),
    ("catalog.products[].configuration.attributes.returnTempMinC", m("Minimum return temperature", "Minimale Rücklauftemperatur", Some(UnitId::Celsius))),
    ("catalog.products[].configuration.attributes.entries[]", m("Generic attribute", "Generisches Attribut", None)),
    ("catalog.products[].configuration.attributes.entries[].key", m("Attribute key", "Attributschlüssel", None)),
    ("catalog.products[].configuration.attributes.entries[].value", m("Attribute value", "Attributwert", None)),
    ("catalog.products[].configuration.attributes.entries[].unit", m("Attribute unit", "Attributeinheit", None)),
    ("catalog.products[].configuration.attributes.entries[key=filter_class].value", FieldSpec::choice("Filter class", "Filterklasse", FILTER)),
    ("catalog.products[].configuration.attributes.entries[key=type_code].value", FieldSpec::choice("Type code", "Typcode", TYPE_CODE)),
    ("catalog.products[].accessories[]", m("Accessory link", "Zubehörverknüpfung", None)),
    ("catalog.products[].accessories[].accessoryId", m("Accessory product id", "Zubehör-Produkt-ID", None)),
    ("catalog.products[].accessories[].required", m("Accessory required", "Zubehör erforderlich", None)),
    ("catalog.products[].accessories[].quantity", m("Accessory quantity", "Zubehöranzahl", None)),
    ("catalog.products[].components[]", m("Component link", "Komponentenverknüpfung", None)),
    ("catalog.products[].components[].componentId", m("Component product id", "Komponenten-Produkt-ID", None)),
    ("catalog.products[].components[].quantity", m("Component quantity", "Komponentenanzahl", None)),
    ("catalog.products[].extensions", m("Product extensions", "Produkterweiterungen", None)),
    ("geometry", m("Geometry", "Geometrie", None)),
    ("geometry[].id", m("Geometry id", "Geometrie-ID", None)),
    ("geometry[].bbox", m("Bounding box", "Begrenzungsrahmen", None)),
    ("geometry[].bbox.minX", m("Bounding box minimum X", "Kleinstes X des Begrenzungsrahmens", Some(UnitId::Metre))),
    ("geometry[].bbox.minY", m("Bounding box minimum Y", "Kleinstes Y des Begrenzungsrahmens", Some(UnitId::Metre))),
    ("geometry[].bbox.minZ", m("Bounding box minimum Z", "Kleinstes Z des Begrenzungsrahmens", Some(UnitId::Metre))),
    ("geometry[].bbox.maxX", m("Bounding box maximum X", "Größtes X des Begrenzungsrahmens", Some(UnitId::Metre))),
    ("geometry[].bbox.maxY", m("Bounding box maximum Y", "Größtes Y des Begrenzungsrahmens", Some(UnitId::Metre))),
    ("geometry[].bbox.maxZ", m("Bounding box maximum Z", "Größtes Z des Begrenzungsrahmens", Some(UnitId::Metre))),
    ("geometry[].connections[]", m("Geometry connection", "Geometrieanschluss", None)),
    ("geometry[].connections[].id", m("Connection id", "Anschluss-ID", None)),
    ("geometry[].connections[].medium", FieldSpec::choice("Connection medium", "Anschlussmedium", MEDIUM)),
    ("geometry[].connections[].position", m("Connection position", "Anschlussposition", Some(UnitId::Metre))),
    ("geometry[].connections[].position[]", m("Position coordinate X, Y, Z", "Positionskoordinate X, Y, Z", Some(UnitId::Metre))),
    ("geometry[].connections[].direction", m("Connection direction", "Anschlussrichtung", None)),
    ("geometry[].connections[].direction[]", m("Direction component X, Y, Z", "Richtungskomponente X, Y, Z", None)),
    ("geometry[].connections[].diameterMm", m("Connection diameter in mm", "Anschlussdurchmesser in mm", None)),
    ("geometry[].parameters", m("Geometry parameters", "Geometrieparameter", None)),
    ("curves", m("Characteristic curves", "Kennlinien", None)),
    ("curves[].id", m("Curve id", "Kennlinien-ID", None)),
    ("curves[].xUnit", m("X unit", "X-Einheit", None)),
    ("curves[].xUnit.symbol", m("X unit symbol", "Zeichen der X-Einheit", None)),
    ("curves[].xUnit.kind", m("X quantity", "X-Größe", None)),
    ("curves[].xUnit.delta", m("X is a difference", "X ist eine Differenz", None)),
    ("curves[].xUnit.siFactor", fine(m("X factor to SI", "X-Faktor nach SI", None), 10)),
    ("curves[].yUnit", m("Y unit", "Y-Einheit", None)),
    ("curves[].yUnit.symbol", m("Y unit symbol", "Zeichen der Y-Einheit", None)),
    ("curves[].yUnit.kind", m("Y quantity", "Y-Größe", None)),
    ("curves[].yUnit.delta", m("Y is a difference", "Y ist eine Differenz", None)),
    ("curves[].yUnit.siFactor", fine(m("Y factor to SI", "Y-Faktor nach SI", None), 10)),
    ("curves[].points[]", m("Curve point", "Kennlinienpunkt", None)),
    ("curves[].points[].x", m("Curve point x", "Kennlinienpunkt x", None)),
    ("curves[].points[].y", m("Curve point y", "Kennlinienpunkt y", None)),
    ("editionProfile[]", FieldSpec::choice("Edition profile of the sheet", "Ausgabenprofil des Blatts", EDITION)),
    ("editionProfile", m("Edition profile", "Ausgabenprofil", None)),
    ("correctionAsOf", m("Correction as of", "Berichtigungsstand", None)),
    ("correctionAsOf.year", m("Correction year", "Korrekturjahr", None)),
    ("correctionAsOf.month", m("Correction month", "Korrekturmonat", None)),
    ("strictMode", m("Strict mode", "Strenger Modus", None)),
];

/// 🗺️ `path` with the row of a map written like the row of a list; a map row reads the same by key and by selector.
fn table_path(path: &str) -> String {
    let row = |map: &str| {
        let row = path.strip_prefix(map)?.strip_prefix('.')?;
        Some(format!("{map}[]{}", &row[row.find(['.', '[']).unwrap_or(row.len())..]))
    };
    ["geometry", "curves", "editionProfile"].into_iter().find_map(row).unwrap_or_else(|| path.to_owned())
}

/// 🏷️ Exact-path / `[]`-wildcard metadata for manufacturer-catalogue fields; a row that names itself by a `key` may have its own entry.
fn describe_vdi3805_field(path: &str) -> Option<FieldSpec> {
    lookup_norm_field_meta(TABLE, &table_path(path))
}

/// 🛡️ Descriptive field metadata admitted by the family's actual native setter vocabulary.
pub fn vdi3805_field_meta(path: &str) -> Option<FieldSpec> {
    semio_s_plugin_norm_app_surface::admit_list_meta(
        semio_s_plugin_norm_app_surface::admit_field_meta(
        describe_vdi3805_field(path),
        semio_s_artifact_norm_vdi3805_mutations::can_set_field(path),
        ),
        semio_s_artifact_norm_vdi3805_mutations::can_insert_item(path),
        semio_s_artifact_norm_vdi3805_mutations::can_remove_item(path),
    )
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
