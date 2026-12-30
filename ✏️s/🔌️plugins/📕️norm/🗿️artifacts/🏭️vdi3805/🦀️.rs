//! 🔧️ VDI 3805 manufacturer product data for building services: Part 1 + sheets 2–100 — document entities.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

/// 📜 Language-neutral package declaration owned by this artifact.
pub const ARTIFACT_DEFINITION_SCHEMA: &str = include_str!("📜️artifact-definition.json");

/// 📦 Validates this artifact's independently compiled package identity.
pub fn package_descriptor() -> Result<semio_s_artifact_norm_contract::NormArtifactPackage, semio_s_artifact_norm_contract::PackageSchemaError> {
    semio_s_artifact_norm_contract::package_from_schema(ARTIFACT_DEFINITION_SCHEMA)
}

use semio_s_plugin_norm_compliance::NormError;
use std::collections::{BTreeMap, BTreeSet};
use semio_s_artifact_norm_vdi3805_model::{Domain, SheetId, SHEET_ENTRIES};
use semio_s_artifact_norm_vdi3805_model::EditionId;
use semio_s_artifact_norm_vdi3805_model::SchemaStatus;
use semio_s_artifact_norm_vdi3805_model::RecordFamilyId;
use semio_s_artifact_norm_vdi3805_model::SecurityLimits;
use semio_s_artifact_norm_vdi3805_model::VdiUnit;
use semio_s_artifact_norm_vdi3805_model::SheetEntry;
use semio_s_artifact_norm_vdi3805_model::CatalogueProduct;
use semio_s_artifact_norm_vdi3805_model::Vdi3805Snapshot;

// #region Shared
/// 🌐️ Locale-tagged text — re-exported from `crate::document`, the single canonical definition
/// shared across every norm artifact (kills this type's former duplicate here and in `iso16757`;
/// see `crate::document`'s `🔖️LocalizedText` region for the full rationale).

/// 🔢️ Typed manufacturer value.
#[derive(Clone, Debug, PartialEq, crate::value_derive::ToValue, crate::value_derive::FromValue)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(tag = "kind", rename_all = "camelCase"))]
#[value(tag = "kind", rename_all = "camelCase")]
pub enum VdiValue {
    Boolean { value: bool },
    Integer { value: i64 },
    Decimal { value: f64, unit: Option<VdiUnit> },
    Text { value: String },
    Enumeration { code: String },
    Range { min: f64, max: f64, unit: Option<VdiUnit> },
    List { items: Vec<VdiValue> },
    Null,
}

/// 🔗️ Hand `DslField` bridge for `VdiValue`: a deeply serde-tagged data enum embedded as a
/// `BTreeMap` VALUE type (`Configuration.parameters`), which mechanically requires `DslField` (map
/// values bind through `DslField`, not `DslVariants`) — `#[derive(dsl::DslEnum)]` only produces
/// `DslVariants`, so it can't satisfy that site. Binds through `Shape::Value` (the engine's existing
/// serde_json escape hatch), reusing the `Serialize`/`Deserialize` this type already has.
impl semio_framework_dsl_record::DslField for VdiValue {
    fn shape() -> semio_framework_dsl_record::Shape {
        semio_framework_dsl_record::Shape::Value
    }
    fn to_value(&self) -> semio_framework_dsl_record::FieldValue {
        semio_framework_dsl_record::FieldValue::Value(semio_framework_value::ToValue::to_value(self))
    }
    fn from_value(value: &semio_framework_dsl_record::FieldValue) -> Result<Self, String> {
        match value {
            semio_framework_dsl_record::FieldValue::Value(dsl_value) => {
                let normalized = crate::store::pack_rt::renormalize_whole_number_floats(dsl_value.clone());
                semio_framework_value::FromValue::from_value(normalized).map_err(|error|error.to_string())
            }
            other => Err(format!("expected Value, found {other:?}")),
        }
    }
}

// #endregion Shared

// #region Schema

/// 🩹️ Correction overlay descriptor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CorrectionOverlay {
    pub id: &'static str,
    pub sheet: SheetId,
    pub base_edition: EditionId,
    pub effective: EditionId,
    pub summary_de: &'static str,
    pub summary_en: &'static str,
}

impl CorrectionOverlay {
    pub fn applies_as_of(&self, as_of: EditionId) -> bool {
        as_of.key() >= self.effective.key()
    }
}

/// 📚️ Runtime edition registry.
#[derive(Clone, Debug, PartialEq)]
pub struct SchemaCatalog {
    sheets: Vec<SheetEntry>,
    corrections: &'static [CorrectionOverlay],
    filter: Option<SchemaStatus>,
}

/// 🩹️ Correction overlays applicable to individual sheets.
pub const CORRECTION_OVERLAYS: &[CorrectionOverlay] = &[
    CorrectionOverlay { id: "02-0001", sheet: SheetId(2), base_edition: EditionId::new(2021, 12), effective: EditionId::new(2022, 11), summary_de: "Grunddaten Heizungsarmaturen (Gültigkeit laut Berichtigungsverlauf)", summary_en: "Heating valve base data (effective date per correction history)" },
    CorrectionOverlay { id: "part-03-corr-2022-11", sheet: SheetId(3), base_edition: EditionId::new(2022, 11), effective: EditionId::new(2023, 1), summary_de: "Korrektur Blatt 3", summary_en: "Correction sheet 3" },
    CorrectionOverlay { id: "part-04-corr-2022-10", sheet: SheetId(4), base_edition: EditionId::new(2022, 10), effective: EditionId::new(2022, 12), summary_de: "Korrektur Blatt 4", summary_en: "Correction sheet 4" },
    CorrectionOverlay { id: "05-0003", sheet: SheetId(5), base_edition: EditionId::new(2020, 3), effective: EditionId::new(2021, 3), summary_de: "Satzart 710.04: Falzlüfter", summary_en: "Record 710.04: window rebate ventilators" },
    CorrectionOverlay { id: "05-0004", sheet: SheetId(5), base_edition: EditionId::new(2020, 3), effective: EditionId::new(2021, 3), summary_de: "Satzart 710.05: Dachhauben und Fassaden-Luftdurchlässe", summary_en: "Record 710.05: roof and facade air terminals" },
    CorrectionOverlay { id: "05-0005", sheet: SheetId(5), base_edition: EditionId::new(2020, 3), effective: EditionId::new(2021, 3), summary_de: "Satzart 710.06: Kennlinie", summary_en: "Record 710.06: airflow curve" },
    CorrectionOverlay { id: "05-0006", sheet: SheetId(5), base_edition: EditionId::new(2020, 3), effective: EditionId::new(2021, 3), summary_de: "Satzart 710.07: Überströmelemente", summary_en: "Record 710.07: air transfer elements" },
    CorrectionOverlay { id: "05-0015", sheet: SheetId(5), base_edition: EditionId::new(2020, 3), effective: EditionId::new(2021, 8), summary_de: "Satzart 710.08: elektrische Zusatzheizung", summary_en: "Record 710.08: supplementary electric heating" },
    CorrectionOverlay { id: "05-0016", sheet: SheetId(5), base_edition: EditionId::new(2020, 3), effective: EditionId::new(2021, 8), summary_de: "Satzart 710.81: Leistungskennlinie", summary_en: "Record 710.81: heater performance curve" },
    CorrectionOverlay { id: "05-0018", sheet: SheetId(5), base_edition: EditionId::new(2020, 3), effective: EditionId::new(2022, 9), summary_de: "Satzart 100: Wandluftdurchlass", summary_en: "Record 100: wall air terminal" },
    CorrectionOverlay { id: "part-06-corr-2021-08", sheet: SheetId(6), base_edition: EditionId::new(2021, 8), effective: EditionId::new(2021, 10), summary_de: "Korrektur Blatt 6", summary_en: "Correction sheet 6" },
    CorrectionOverlay { id: "part-07-corr-2021-07", sheet: SheetId(7), base_edition: EditionId::new(2021, 7), effective: EditionId::new(2021, 9), summary_de: "Korrektur Blatt 7", summary_en: "Correction sheet 7" },
    CorrectionOverlay { id: "part-08-corr-2020-06", sheet: SheetId(8), base_edition: EditionId::new(2020, 6), effective: EditionId::new(2020, 8), summary_de: "Korrektur Blatt 8", summary_en: "Correction sheet 8" },
    CorrectionOverlay { id: "part-09-corr-2020-05", sheet: SheetId(9), base_edition: EditionId::new(2020, 5), effective: EditionId::new(2020, 7), summary_de: "Korrektur Blatt 9", summary_en: "Correction sheet 9" },
    CorrectionOverlay { id: "part-11-corr-2019-03", sheet: SheetId(11), base_edition: EditionId::new(2019, 3), effective: EditionId::new(2019, 5), summary_de: "Korrektur Blatt 11", summary_en: "Correction sheet 11" },
    CorrectionOverlay { id: "part-12-corr-2019-02", sheet: SheetId(12), base_edition: EditionId::new(2019, 2), effective: EditionId::new(2019, 4), summary_de: "Korrektur Blatt 12", summary_en: "Correction sheet 12" },
    CorrectionOverlay { id: "part-13-corr-2019-01", sheet: SheetId(13), base_edition: EditionId::new(2019, 1), effective: EditionId::new(2019, 3), summary_de: "Korrektur Blatt 13", summary_en: "Correction sheet 13" },
    CorrectionOverlay { id: "part-14-corr-2018-12", sheet: SheetId(14), base_edition: EditionId::new(2018, 12), effective: EditionId::new(2019, 2), summary_de: "Korrektur Blatt 14", summary_en: "Correction sheet 14" },
    CorrectionOverlay { id: "part-15-corr-2018-11", sheet: SheetId(15), base_edition: EditionId::new(2018, 11), effective: EditionId::new(2019, 1), summary_de: "Korrektur Blatt 15", summary_en: "Correction sheet 15" },
    CorrectionOverlay { id: "part-16-corr-2018-10", sheet: SheetId(16), base_edition: EditionId::new(2018, 10), effective: EditionId::new(2018, 12), summary_de: "Korrektur Blatt 16", summary_en: "Correction sheet 16" },
    CorrectionOverlay { id: "18-0001", sheet: SheetId(18), base_edition: EditionId::new(2013, 9), effective: EditionId::new(2013, 9), summary_de: "Satzart 710.02: Korrekturfaktor und Rohrindex", summary_en: "Record 710.02: correction factor and pipe index" },
    CorrectionOverlay { id: "18-0002", sheet: SheetId(18), base_edition: EditionId::new(2013, 9), effective: EditionId::new(2013, 9), summary_de: "Satzart 710.02: Rand- und Aufenthaltszonen", summary_en: "Record 710.02: edge and occupied zones" },
    CorrectionOverlay { id: "18-0003", sheet: SheetId(18), base_edition: EditionId::new(2013, 9), effective: EditionId::new(2013, 9), summary_de: "Satzart 710.51: Materialermittlung Dämmung", summary_en: "Record 710.51: insulation material determination" },
    CorrectionOverlay { id: "18-0004", sheet: SheetId(18), base_edition: EditionId::new(2013, 9), effective: EditionId::new(2013, 9), summary_de: "Satzart 710.07: Registerelement-Feldpositionen", summary_en: "Record 710.07: register-element field positions" },
    CorrectionOverlay { id: "18-0006", sheet: SheetId(18), base_edition: EditionId::new(2013, 9), effective: EditionId::new(2014, 8), summary_de: "Satzart 700: Berechnung und Systemeigenschaften", summary_en: "Record 700: calculation and system capabilities" },
    CorrectionOverlay { id: "18-0007", sheet: SheetId(18), base_edition: EditionId::new(2013, 9), effective: EditionId::new(2014, 8), summary_de: "Satzart 710.82: Oberbodenbelag", summary_en: "Record 710.82: floor covering" },
    CorrectionOverlay { id: "18-0008", sheet: SheetId(18), base_edition: EditionId::new(2013, 9), effective: EditionId::new(2014, 8), summary_de: "Satzart 710.09: Wandmattenindex", summary_en: "Record 710.09: wall mat index" },
    CorrectionOverlay { id: "18-0009", sheet: SheetId(18), base_edition: EditionId::new(2013, 9), effective: EditionId::new(2014, 8), summary_de: "Satzart 800: optionale TGA-Nummer", summary_en: "Record 800: optional TGA number" },
    CorrectionOverlay { id: "18-0010", sheet: SheetId(18), base_edition: EditionId::new(2013, 9), effective: EditionId::new(2016, 2), summary_de: "Satzart 710.21: Leistungsdatenverweise", summary_en: "Record 710.21: performance data references" },
    CorrectionOverlay { id: "18-0011", sheet: SheetId(18), base_edition: EditionId::new(2013, 9), effective: EditionId::new(2016, 10), summary_de: "Satzart 710.21: berichtigte Verweispositionen", summary_en: "Record 710.21: corrected reference positions" },
    CorrectionOverlay { id: "18-0014", sheet: SheetId(18), base_edition: EditionId::new(2013, 9), effective: EditionId::new(2019, 4), summary_de: "Satzart 400: Betriebsart", summary_en: "Record 400: operating mode" },
    CorrectionOverlay { id: "18-0015", sheet: SheetId(18), base_edition: EditionId::new(2013, 9), effective: EditionId::new(2019, 4), summary_de: "Satzart 400: hydraulische und elektrische Betriebsart", summary_en: "Record 400: hydraulic and electric operating mode" },
    CorrectionOverlay { id: "18-0017", sheet: SheetId(18), base_edition: EditionId::new(2013, 9), effective: EditionId::new(2019, 4), summary_de: "Satzart 710.12: Verschraubungen", summary_en: "Record 710.12: pipe fittings" },
    CorrectionOverlay { id: "part-19-corr-2017-07", sheet: SheetId(19), base_edition: EditionId::new(2017, 7), effective: EditionId::new(2017, 9), summary_de: "Korrektur Blatt 19", summary_en: "Correction sheet 19" },
    CorrectionOverlay { id: "20-0005", sheet: SheetId(20), base_edition: EditionId::new(2017, 2), effective: EditionId::new(2019, 1), summary_de: "Satzart 710.04: elektrische Zusatzwärmequelle", summary_en: "Record 710.04: supplementary electric heater" },
    CorrectionOverlay { id: "20-0013", sheet: SheetId(20), base_edition: EditionId::new(2017, 2), effective: EditionId::new(2019, 1), summary_de: "Satzart 970.01: Anschlussbezeichnungen", summary_en: "Record 970.01: connection designations" },
    CorrectionOverlay { id: "20-0015", sheet: SheetId(20), base_edition: EditionId::new(2017, 2), effective: EditionId::new(2019, 1), summary_de: "Satzart 300: Aufstellung", summary_en: "Record 300: installation position" },
    CorrectionOverlay { id: "20-0016", sheet: SheetId(20), base_edition: EditionId::new(2017, 2), effective: EditionId::new(2019, 1), summary_de: "Satzart 400: Bauart", summary_en: "Record 400: construction type" },
    CorrectionOverlay { id: "23-0004", sheet: SheetId(23), base_edition: EditionId::new(2019, 3), effective: EditionId::new(2026, 6), summary_de: "Satzart 110: Produktserie", summary_en: "Record 110: product series" },
    CorrectionOverlay { id: "24-0001", sheet: SheetId(24), base_edition: EditionId::new(2019, 4), effective: EditionId::new(2020, 10), summary_de: "Satzart 710.12: Netz- und Signalanschluss", summary_en: "Record 710.12: mains and signal connections" },
    CorrectionOverlay { id: "24-0002", sheet: SheetId(24), base_edition: EditionId::new(2019, 4), effective: EditionId::new(2020, 10), summary_de: "Satzart 710.02: Drehwinkelbegrenzung und Drehsinn", summary_en: "Record 710.02: rotation limits and direction" },
    CorrectionOverlay { id: "24-0003", sheet: SheetId(24), base_edition: EditionId::new(2019, 4), effective: EditionId::new(2020, 10), summary_de: "Satzart 710.03: Signal-, Bus-, Sensor- und Adressbeschreibungen", summary_en: "Record 710.03: signal, bus, sensor and address descriptions" },
    CorrectionOverlay { id: "24-0004", sheet: SheetId(24), base_edition: EditionId::new(2019, 4), effective: EditionId::new(2020, 10), summary_de: "Satzart 710.04: Notstellfunktion, Notstellung und Sicherheitsstellung", summary_en: "Record 710.04: emergency function, emergency position and safety position" },
    CorrectionOverlay { id: "24-0005", sheet: SheetId(24), base_edition: EditionId::new(2019, 4), effective: EditionId::new(2020, 10), summary_de: "Satzart 970.01: AD wird ADP, MA wird MSA", summary_en: "Record 970.01: AD becomes ADP, MA becomes MSA" },
    CorrectionOverlay { id: "part-25-corr-2015-01", sheet: SheetId(25), base_edition: EditionId::new(2015, 1), effective: EditionId::new(2015, 3), summary_de: "Korrektur Blatt 25", summary_en: "Correction sheet 25" },
    CorrectionOverlay { id: "26-0001", sheet: SheetId(26), base_edition: EditionId::new(2018, 10), effective: EditionId::new(2019, 11), summary_de: "Satzart 700: Effizienzklasse A+++", summary_en: "Record 700: A+++ efficiency class" },
    CorrectionOverlay { id: "27-0001", sheet: SheetId(27), base_edition: EditionId::new(2025, 7), effective: EditionId::new(2025, 7), summary_de: "Satzart 100: Geräteartindex", summary_en: "Record 100: equipment type index" },
    CorrectionOverlay { id: "27-0004", sheet: SheetId(27), base_edition: EditionId::new(2025, 7), effective: EditionId::new(2025, 7), summary_de: "Satzart 700: Rohrabstand", summary_en: "Record 700: pipe spacing" },
    CorrectionOverlay { id: "27-0005", sheet: SheetId(27), base_edition: EditionId::new(2025, 7), effective: EditionId::new(2025, 7), summary_de: "Satzart 710.03: Anschlussvarianten", summary_en: "Record 710.03: connection variants" },
    CorrectionOverlay { id: "27-0006", sheet: SheetId(27), base_edition: EditionId::new(2025, 7), effective: EditionId::new(2025, 7), summary_de: "Satzart 710.31: Sammler-Leistungsdaten", summary_en: "Record 710.31: collector performance data" },
    CorrectionOverlay { id: "27-0007", sheet: SheetId(27), base_edition: EditionId::new(2025, 7), effective: EditionId::new(2025, 7), summary_de: "Satzart 710.32: Kopfstückbreite", summary_en: "Record 710.32: headpiece width" },
    CorrectionOverlay { id: "27-0008", sheet: SheetId(27), base_edition: EditionId::new(2025, 7), effective: EditionId::new(2025, 7), summary_de: "Satzart 710.04: Verbindungsart der Module", summary_en: "Record 710.04: module connection type" },
    CorrectionOverlay { id: "part-28-corr-2014-10", sheet: SheetId(28), base_edition: EditionId::new(2014, 10), effective: EditionId::new(2014, 12), summary_de: "Korrektur Blatt 28", summary_en: "Correction sheet 28" },
    CorrectionOverlay { id: "29-0001", sheet: SheetId(29), base_edition: EditionId::new(2020, 7), effective: EditionId::new(2026, 4), summary_de: "Funktion: Längenänderung bei Verbundrohr", summary_en: "Function: composite pipe length change" },
    CorrectionOverlay { id: "29-0002", sheet: SheetId(29), base_edition: EditionId::new(2020, 7), effective: EditionId::new(2026, 4), summary_de: "Funktion: temperatur- und druckabhängige Standzeit", summary_en: "Function: temperature- and pressure-dependent service life" },
    CorrectionOverlay { id: "29-0003", sheet: SheetId(29), base_edition: EditionId::new(2020, 7), effective: EditionId::new(2026, 4), summary_de: "Funktion: maximale Betriebstemperatur", summary_en: "Function: maximum operating temperature" },
    CorrectionOverlay { id: "29-0004", sheet: SheetId(29), base_edition: EditionId::new(2020, 7), effective: EditionId::new(2026, 4), summary_de: "Funktion: maximaler Betriebsdruck", summary_en: "Function: maximum operating pressure" },
    CorrectionOverlay { id: "29-0005", sheet: SheetId(29), base_edition: EditionId::new(2020, 7), effective: EditionId::new(2026, 4), summary_de: "Satzart 700: Mindestlebensdauer", summary_en: "Record 700: minimum service life" },
    CorrectionOverlay { id: "29-0006", sheet: SheetId(29), base_edition: EditionId::new(2020, 7), effective: EditionId::new(2026, 4), summary_de: "Satzart 710.02: Rohranschlussdaten", summary_en: "Record 710.02: pipe connection data" },
    CorrectionOverlay { id: "29-0007", sheet: SheetId(29), base_edition: EditionId::new(2020, 7), effective: EditionId::new(2026, 4), summary_de: "Satzart 710.22 entfällt", summary_en: "Record 710.22 withdrawn" },
    CorrectionOverlay { id: "29-0008", sheet: SheetId(29), base_edition: EditionId::new(2020, 7), effective: EditionId::new(2026, 4), summary_de: "Satzart 710.01: Rohrquerschnittsdaten", summary_en: "Record 710.01: pipe section data" },
    CorrectionOverlay { id: "part-30-corr-2013-08", sheet: SheetId(30), base_edition: EditionId::new(2013, 8), effective: EditionId::new(2013, 10), summary_de: "Korrektur Blatt 30", summary_en: "Correction sheet 30" },
    CorrectionOverlay { id: "part-31-corr-2013-07", sheet: SheetId(31), base_edition: EditionId::new(2013, 7), effective: EditionId::new(2013, 9), summary_de: "Korrektur Blatt 31", summary_en: "Correction sheet 31" },
    CorrectionOverlay { id: "32-0007", sheet: SheetId(32), base_edition: EditionId::new(2013, 11), effective: EditionId::new(2016, 11), summary_de: "Satzart 710.04: Stellantriebe je Raumthermostat", summary_en: "Record 710.04: actuators per room thermostat" },
    CorrectionOverlay { id: "32-0009", sheet: SheetId(32), base_edition: EditionId::new(2013, 11), effective: EditionId::new(2016, 11), summary_de: "Satzart 710.41: aufgegebene Zubehörfelder", summary_en: "Record 710.41: retired accessory fields" },
    CorrectionOverlay { id: "32-0016", sheet: SheetId(32), base_edition: EditionId::new(2013, 11), effective: EditionId::new(2019, 4), summary_de: "Satzart 710.08: Thermostate", summary_en: "Record 710.08: thermostats" },
    CorrectionOverlay { id: "32-0017", sheet: SheetId(32), base_edition: EditionId::new(2013, 11), effective: EditionId::new(2019, 4), summary_de: "Satzart 710.23: Materialermittlung", summary_en: "Record 710.23: material determination" },
    CorrectionOverlay { id: "32-0019", sheet: SheetId(32), base_edition: EditionId::new(2013, 11), effective: EditionId::new(2019, 7), summary_de: "Satzart 710.03: Abgänge", summary_en: "Record 710.03: outlets" },
    CorrectionOverlay { id: "32-0020", sheet: SheetId(32), base_edition: EditionId::new(2013, 11), effective: EditionId::new(2019, 7), summary_de: "Tabelle 2: Komponententypen", summary_en: "Table 2: component types" },
    CorrectionOverlay { id: "32-0021", sheet: SheetId(32), base_edition: EditionId::new(2013, 11), effective: EditionId::new(2019, 7), summary_de: "Satzart 710.31: Einstelldaten Abgang Verteiler", summary_en: "Record 710.31: manifold outlet settings" },
    CorrectionOverlay { id: "32-0022", sheet: SheetId(32), base_edition: EditionId::new(2013, 11), effective: EditionId::new(2019, 7), summary_de: "Satzart 710.32: Einstelldaten Abgang Sammler", summary_en: "Record 710.32: collector outlet settings" },
];

impl SchemaCatalog {
    fn build(filter: Option<SchemaStatus>) -> Self {
        let sheets: Vec<SheetEntry> = SHEET_ENTRIES.iter().filter(|s| filter.is_none_or(|f| s.status == f)).copied().collect();
        Self { sheets, corrections: CORRECTION_OVERLAYS, filter }
    }

    pub fn current() -> Self {
        Self::build(None)
    }

    pub fn with_status(status: SchemaStatus) -> Self {
        Self::build(Some(status))
    }

    pub fn sheets(&self) -> &[SheetEntry] {
        &self.sheets
    }

    pub fn sheet(&self, id: SheetId) -> Option<&SheetEntry> {
        self.sheets.iter().find(|s| s.id == id)
    }

    pub fn sheets_in_domain(&self, domain: Domain) -> Vec<&SheetEntry> {
        self.sheets.iter().filter(|s| s.domains.contains(&domain)).collect()
    }

    pub fn operative_sheets(&self) -> Vec<&SheetEntry> {
        self.sheets.iter().filter(|s| s.status.is_operative()).collect()
    }

    pub fn corrections_for_sheet(&self, sheet: SheetId) -> Vec<&'static CorrectionOverlay> {
        self.corrections.iter().filter(|c| c.sheet == sheet).collect()
    }

    pub fn reserved_numbers(&self) -> BTreeSet<u16> {
        self.sheets.iter().filter(|s| s.status == SchemaStatus::Reserved).map(|s| s.id.0).collect()
    }
}
// #endregion Schema

// #region Part1

// #endregion Part1

// #region Geometry

// #endregion Geometry

// #region Functions

// #endregion Functions

// #region Catalog

// #endregion Catalog

// #region Validate

// #endregion Validate

/// 📸️ Persisted snapshot — defined in `📸️snapshot/🧬️schema`, re-exported here.
// #region Session

/// 🏷️ Canonical DSL file extension for VDI 3805 documents.
pub const VDI3805_EXTENSION: &str = "vdi3805";


// #endregion Session

//#region 🪪️Declaration
/// 🔖️ This artifact's declaration (ticket 26/08/12/ARTIFACTS-ONLY-PLUGIN-ARCHITECTURE M1) — replaces
/// the old side-effecting `register()`/`register_pilot_languages()`/`register_artifact_schema()`/
/// `register_artifact_inferences()`/`register_io()`, each of which called a global registry directly
/// from the plugin root's `.setup()` fan-out (`register_norm_exports`, deleted by this same wave).
pub fn definition() -> Result<semio_plugin::ArtifactDefinition, semio_plugin::ArtifactDefinitionError> {
    package_descriptor().map_err(|error| semio_plugin::ArtifactDefinitionError::new("artifact.package-schema", error.to_string()))?;
    use semio_s_artifact_norm_contract::definition::{CapabilitySpec as C, ClaimSpec as Q, LocalizationSpec as L};
    const S: &[Q] = &[Q { namespace: "schema", value: "s.norm-product-data.vdi3805" }];
    const I: &[Q] = &[Q { namespace: "schema", value: "s.norm-product-data.vdi3805.inference" }];
    const M: &[Q] = &[Q { namespace: "dialect", value: "s.norm-product-data.vdi3805@1/*" }];
    const K: &[Q] = &[Q { namespace: "codec", value: "semio.norm.vdi3805/v1" }, Q { namespace: "codec-extension", value: "21:semio.norm.vdi3805/v1:vdi3805" }];
    const EN: &[L] = &[L { locale: "en", text: "VDI 3805 manufacturer product data" }];
    const DE: &[L] = &[L { locale: "de", text: "VDI 3805 Produktdaten der Technischen Gebäudeausrüstung" }];
    const ROWS: &[C] = &[
        C { identity: "s.norm-product-data.vdi3805.standard.v1", kind: "standard", descriptor: "v1", claims: &[], localizations: &[] },
        C { identity: "s.norm-product-data.vdi3805.standard.v1.profile.any", kind: "profile", descriptor: "any", claims: &[], localizations: &[] },
        C { identity: "s.norm-product-data.vdi3805.schema.artifact", kind: "schema", descriptor: "s.norm-product-data.vdi3805", claims: S, localizations: &[] },
        C { identity: "s.norm-product-data.vdi3805.inference.outline", kind: "inference", descriptor: "s.norm-product-data.vdi3805.inference", claims: I, localizations: &[] },
        C { identity: "s.norm-product-data.vdi3805.report", kind: "inference", descriptor: "s.norm-product-data.vdi3805.report", claims: &[Q { namespace: "schema", value: "s.norm-product-data.vdi3805.report" }], localizations: &[] },
        C { identity: "s.norm-product-data.vdi3805.composer.any", kind: "composer", descriptor: "s.norm-product-data.vdi3805@1/*", claims: M, localizations: &[] },
        C { identity: "s.norm-product-data.vdi3805.grammar.document", kind: "grammar", descriptor: "vdi3805.document", claims: &[Q { namespace: "grammar", value: "vdi3805.document" }], localizations: &[] },
        C { identity: "s.norm-product-data.vdi3805.grammar.op", kind: "grammar", descriptor: "vdi3805.op", claims: &[Q { namespace: "grammar", value: "vdi3805.op" }], localizations: &[] },
        C { identity: "s.norm-product-data.vdi3805.grammar.diff", kind: "grammar", descriptor: "vdi3805.diff", claims: &[Q { namespace: "grammar", value: "vdi3805.diff" }], localizations: &[] },
        C { identity: "s.norm-product-data.vdi3805.grammar.pack", kind: "grammar", descriptor: "vdi3805.pack", claims: &[Q { namespace: "grammar", value: "vdi3805.pack" }], localizations: &[] },
        C { identity: "s.norm-product-data.vdi3805.grammar.spr", kind: "grammar", descriptor: "vdi3805.spr", claims: &[Q { namespace: "grammar", value: "vdi3805.spr" }], localizations: &[] },
        C { identity: "s.norm-product-data.vdi3805.codec.document.v1", kind: "codec", descriptor: "semio.norm.vdi3805/v1:vdi3805", claims: K, localizations: &[] },
        C { identity: "s.norm-product-data.vdi3805.localization.en", kind: "localization", descriptor: "VDI 3805 manufacturer product data", claims: &[], localizations: EN },
        C { identity: "s.norm-product-data.vdi3805.localization.de", kind: "localization", descriptor: "VDI 3805 Produktdaten der Technischen Gebäudeausrüstung", claims: &[], localizations: DE },
    ];
    semio_s_artifact_norm_contract::definition::assemble_definition("s.norm-product-data.vdi3805", ROWS)
}

pub fn declaration(definition: semio_plugin::ArtifactDefinition) -> Result<semio_plugin::ArtifactDeclaration, semio_plugin::ArtifactDefinitionError> {
    semio_plugin::ArtifactDeclaration::builder(definition)
        .schema(semio_s_artifact_norm_vdi3805_schema::vdi3805_artifact_schema_descriptor())
        .snapshot_inference::<semio_s_artifact_norm_vdi3805_inferences::Vdi3805Inference, _>(semio_s_artifact_norm_vdi3805_inferences::vdi3805_artifact_inference_descriptor())
        .snapshot_inference::<semio_s_plugin_norm_compliance::NormReport<semio_s_artifact_norm_vdi3805_editor::Vdi3805Family>, _>(semio_s_plugin_norm_compliance::norm_report_descriptor::<semio_s_artifact_norm_vdi3805_editor::Vdi3805Family>())
        .composers(semio_s_artifact_norm_vdi3805_io::io_registry::entries())
        .io_entries(semio_s_artifact_norm_vdi3805_io::io_entries())
        .languages(pilot_languages())
        .document_codec::<semio_plugin::EditorApp<semio_s_artifact_norm_vdi3805_editor::Vdi3805PlayApp>>()
        .try_build()
}

/// 📌️ Handcrafted facet grammars (text) and protocols (binary) for in-process execution — built once
/// and leaked to a `&'static` slice since `dsl::passthrough_hooks` isn't `const fn`, mirroring the
/// `OnceLock`-backed `io_registry::entries()` convention below.
fn pilot_languages() -> &'static [semio_framework_dsl::LanguageSpec] {
    static LANGUAGES: std::sync::OnceLock<Vec<semio_framework_dsl::LanguageSpec>> = std::sync::OnceLock::new();
    LANGUAGES
        .get_or_init(|| {
            vec![
                semio_framework_dsl::LanguageSpec {
                    id: "vdi3805.document",
                    extension: Some("vdi3805"),
                    role: semio_framework_dsl::LanguageRole::Document,
                    grammar: Some(semio_s_artifact_norm_vdi3805_io::text::snapshot::COMPONENT_GRAMMAR_SEMIO),
                    grammar_path: Some(semio_s_artifact_norm_vdi3805_io::text::snapshot::COMPONENT_GRAMMAR_PATH),
                    protocol: Some(semio_s_artifact_norm_vdi3805_io::binary::snapshot::COMPONENT_PROTOCOL_SEMIO),
                    protocol_path: Some(semio_s_artifact_norm_vdi3805_io::binary::snapshot::COMPONENT_PROTOCOL_PATH),
                    hooks: semio_framework_dsl::passthrough_hooks("vdi3805.document"),
                },
                semio_framework_dsl::LanguageSpec {
                    id: "vdi3805.op",
                    extension: None,
                    role: semio_framework_dsl::LanguageRole::Ops,
                    grammar: Some(semio_s_artifact_norm_vdi3805_io::text::mutations::COMPONENT_GRAMMAR_SEMIO),
                    grammar_path: Some(semio_s_artifact_norm_vdi3805_io::text::mutations::COMPONENT_GRAMMAR_PATH),
                    protocol: Some(semio_s_artifact_norm_vdi3805_io::binary::mutations::COMPONENT_PROTOCOL_SEMIO),
                    protocol_path: Some(semio_s_artifact_norm_vdi3805_io::binary::mutations::COMPONENT_PROTOCOL_PATH),
                    hooks: semio_framework_dsl::passthrough_hooks("vdi3805.op"),
                },
                semio_framework_dsl::LanguageSpec {
                    id: "vdi3805.diff",
                    extension: None,
                    role: semio_framework_dsl::LanguageRole::Diff,
                    grammar: Some(semio_s_artifact_norm_vdi3805_io::text::diff::COMPONENT_GRAMMAR_SEMIO),
                    grammar_path: Some(semio_s_artifact_norm_vdi3805_io::text::diff::COMPONENT_GRAMMAR_PATH),
                    protocol: None,
                    protocol_path: None,
                    hooks: semio_framework_dsl::passthrough_hooks("vdi3805.diff"),
                },
                semio_framework_dsl::LanguageSpec {
                    id: "vdi3805.pack",
                    extension: None,
                    role: semio_framework_dsl::LanguageRole::Pack,
                    grammar: None,
                    grammar_path: None,
                    protocol: Some(semio_s_artifact_norm_vdi3805_io::binary::snapshot::COMPONENT_PROTOCOL_SEMIO),
                    protocol_path: Some(semio_s_artifact_norm_vdi3805_io::binary::snapshot::COMPONENT_PROTOCOL_PATH),
                    hooks: semio_framework_dsl::passthrough_hooks("vdi3805.pack"),
                },
                semio_framework_dsl::LanguageSpec {
                    id: "vdi3805.spr",
                    extension: None,
                    role: semio_framework_dsl::LanguageRole::Spr,
                    grammar: None,
                    grammar_path: None,
                    protocol: Some(semio_s_artifact_norm_vdi3805_io::binary::mutations::COMPONENT_PROTOCOL_SEMIO),
                    protocol_path: Some(semio_s_artifact_norm_vdi3805_io::binary::mutations::COMPONENT_PROTOCOL_PATH),
                    hooks: semio_framework_dsl::passthrough_hooks("vdi3805.spr"),
                },
            ]
        })
        .as_slice()
}
//#endregion 🪪️Declaration

// ---- Crate-root module paths: the crate's public surface ----

//#region 🪢️Mounts
#[cfg(test)]
#[path = "🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🧪️tests/🔬️unit/🦀️.rs"]
mod diff_unit;
#[cfg(test)]
#[path = "🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️compliance-report/🦀️.rs"]
mod inferences_compliance_report;
#[cfg(test)]
#[path = "🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧪️tests/🔬️oracle/🦀️.rs"]
mod schema_oracle;
#[cfg(test)]
#[path = "🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs"]
mod sqlite_snapshot_tests;
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🪢️Mounts
