//! 🧬️ Din4108 snapshot schema — complete building-envelope subject.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

use semio_s_plugin_norm_compliance::ClimateZoneDe;
pub use semio_s_plugin_norm_compliance::design_case::{CaseNumber, CaseRow, CaseText};

use framework_schema::ArtifactSchema;

//#region 🔖️Snapshot

#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, ArtifactSchema, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
#[dsl(id = "norm.din4108", layout = "lines")]
#[artifact_schema(id = "s.norm-energy.din4108")]
pub struct Din4108Snapshot {
    #[state(artifact)]
    pub climate_zone: ClimateZoneDe,
    #[state(artifact)]
    pub usage: String,
    #[state(artifact)]
    pub t_int_c: f64,
    #[state(artifact)]
    pub rh_int: f64,
    #[state(artifact)]
    pub has_mechanical_ventilation: bool,
    #[state(artifact)]
    pub airtightness_n50: f64,
    #[state(artifact)]
    pub bb2_details_conform: bool,
    #[dsl(table)]
    #[state(artifact)]
    pub zones: Vec<ThermalZone>,
    #[dsl(table)]
    #[state(artifact)]
    pub elements: Vec<EnvelopeElement>,
    #[dsl(table)]
    #[state(artifact)]
    pub thermal_bridges: Vec<ThermalBridge>,
    #[dsl(table)]
    #[state(artifact)]
    pub cases: Vec<CaseRow>,
}

impl Default for Din4108Snapshot {
    fn default() -> Self {
        Self::compliant_etics_dwelling()
    }
}

impl Din4108Snapshot {
    /// 🏠 Realistic compliant ETICS dwelling (zone 2, residential) — default subject.
    pub fn compliant_etics_dwelling() -> Self {
        Self {
            climate_zone: ClimateZoneDe::Zone2,
            usage: "residential".into(),
            t_int_c: 20.0,
            rh_int: 0.50,
            has_mechanical_ventilation: true,
            airtightness_n50: 1.5,
            bb2_details_conform: true,
            cases: vec![CaseRow {
                id: "pressure-building".into(),
                label_en: "Whole building pressure test".into(),
                label_de: "Dichtheitsprüfung des Gesamtgebäudes".into(),
                entry_id: "G26-01".into(),
                numbers: vec![CaseNumber { id: "test_volume".into(), value: 300.0 }, CaseNumber { id: "test_pressurisation".into(), value: 430.0 }, CaseNumber { id: "test_depressurisation".into(), value: 440.0 }],
                texts: vec![CaseText { id: "test_protocol".into(), value: "confirmed".into() }, CaseText { id: "test_ventilation".into(), value: "mechanical".into() }],
            }],
            zones: vec![
                ThermalZone {
                    id: "zone-living".into(),
                    floor_area_m2: 80.0,
                    heaviness: "heavy".into(),
                    night_ventilation: "moderate".into(),
                    windows: vec![
                        ZoneWindow { id: "win-south".into(), orientation: "S".into(), inclination_deg: 90.0, area_m2: 8.0, g_value: 0.50, shading_fc: 0.50 },
                        ZoneWindow { id: "win-east".into(), orientation: "E".into(), inclination_deg: 90.0, area_m2: 4.0, g_value: 0.50, shading_fc: 0.70 },
                    ],
                },
                ThermalZone {
                    id: "zone-utility".into(),
                    floor_area_m2: 12.0,
                    heaviness: "heavy".into(),
                    night_ventilation: "none".into(),
                    windows: vec![
                        ZoneWindow { id: "win-utility".into(), orientation: "N".into(), inclination_deg: 90.0, area_m2: 1.0, g_value: 0.50, shading_fc: 0.70 },
                    ],
                },
            ],
            elements: vec![
                EnvelopeElement {
                    id: "wall-north".into(),
                    kind: "wall".into(),
                    zone_id: "zone-living".into(),
                    orientation_deg: 0.0,
                    inclination_deg: 90.0,
                    adjacent: "exterior".into(),
                    area_m2: 40.0,
                    delta_u_g: 0.0,
                    delta_u_f: 0.0,
                    delta_u_r: 0.0,
                    layers: vec![
                        LayerDocument { id: "plaster-int".into(), material_id: "gypsum_plaster".into(), thickness_m: 0.015, lambda: 0.70, mu: 10.0, density: 1400.0, application_type: String::new(), compressive_class: String::new(), water_class: String::new(), tensile_class: String::new(), acoustic_class: String::new(), segments: vec![] },
                        LayerDocument { id: "masonry".into(), material_id: "brick".into(), thickness_m: 0.24, lambda: 0.81, mu: 10.0, density: 1800.0, application_type: String::new(), compressive_class: String::new(), water_class: String::new(), tensile_class: String::new(), acoustic_class: String::new(), segments: vec![] },
                        LayerDocument { id: "eps".into(), material_id: "eps".into(), thickness_m: 0.14, lambda: 0.035, mu: 40.0, density: 20.0, application_type: "WAP".into(), compressive_class: "dm".into(), water_class: "wf".into(), tensile_class: "tf".into(), acoustic_class: "sm".into(), segments: vec![] },
                        LayerDocument { id: "render".into(), material_id: "mineral_render".into(), thickness_m: 0.008, lambda: 0.70, mu: 20.0, density: 1600.0, application_type: String::new(), compressive_class: String::new(), water_class: String::new(), tensile_class: String::new(), acoustic_class: String::new(), segments: vec![] },
                    ],
                },
                EnvelopeElement {
                    id: "roof".into(),
                    kind: "roof".into(),
                    zone_id: "zone-living".into(),
                    orientation_deg: 180.0,
                    inclination_deg: 0.0,
                    adjacent: "exterior".into(),
                    area_m2: 80.0,
                    delta_u_g: 0.0,
                    delta_u_f: 0.0,
                    delta_u_r: 0.0,
                    layers: vec![
                        LayerDocument { id: "gypsum".into(), material_id: "gypsum_plaster".into(), thickness_m: 0.0125, lambda: 0.25, mu: 8.0, density: 900.0, application_type: String::new(), compressive_class: String::new(), water_class: String::new(), tensile_class: String::new(), acoustic_class: String::new(), segments: vec![] },
                        LayerDocument { id: "vapour-control".into(), material_id: "pe_foil".into(), thickness_m: 0.0002, lambda: 0.50, mu: 500000.0, density: 950.0, application_type: String::new(), compressive_class: String::new(), water_class: String::new(), tensile_class: String::new(), acoustic_class: String::new(), segments: vec![] },
                        LayerDocument { id: "mineral-wool".into(), material_id: "mineral_wool".into(), thickness_m: 0.20, lambda: 0.035, mu: 1.3, density: 30.0, application_type: "DAD".into(), compressive_class: "dm".into(), water_class: "wk".into(), tensile_class: "tk".into(), acoustic_class: "sh".into(), segments: vec![] },
                        LayerDocument { id: "concrete".into(), material_id: "concrete".into(), thickness_m: 0.16, lambda: 2.1, mu: 80.0, density: 2300.0, application_type: String::new(), compressive_class: String::new(), water_class: String::new(), tensile_class: String::new(), acoustic_class: String::new(), segments: vec![] },
                    ],
                },

                EnvelopeElement {
                    id: "floor-ground".into(),
                    kind: "floor".into(),
                    zone_id: "zone-utility".into(),
                    orientation_deg: 0.0,
                    inclination_deg: 0.0,
                    adjacent: "ground".into(),
                    area_m2: 80.0,
                    delta_u_g: 0.0,
                    delta_u_f: 0.0,
                    delta_u_r: 0.0,
                    layers: vec![
                        LayerDocument { id: "screed".into(), material_id: "screed".into(), thickness_m: 0.05, lambda: 1.4, mu: 50.0, density: 2000.0, application_type: String::new(), compressive_class: String::new(), water_class: String::new(), tensile_class: String::new(), acoustic_class: String::new(), segments: vec![] },
                        LayerDocument { id: "xps".into(), material_id: "xps".into(), thickness_m: 0.10, lambda: 0.035, mu: 100.0, density: 35.0, application_type: "DEO".into(), compressive_class: "dk".into(), water_class: "wd".into(), tensile_class: "tf".into(), acoustic_class: "sm".into(), segments: vec![] },
                        LayerDocument { id: "slab".into(), material_id: "concrete".into(), thickness_m: 0.20, lambda: 2.1, mu: 80.0, density: 2300.0, application_type: String::new(), compressive_class: String::new(), water_class: String::new(), tensile_class: String::new(), acoustic_class: String::new(), segments: vec![] },
                    ],
                },
            ],
            thermal_bridges: vec![
                ThermalBridge { id: "tb-window-reveal".into(), psi: 0.05, length_m: 24.0, bb2_type: "categoryA".into() },
                ThermalBridge { id: "tb-eaves".into(), psi: 0.10, length_m: 20.0, bb2_type: "categoryA".into() },
            ],
        }
    }

    /// ❌️ Non-compliant envelope with multiple DIN 4108 failures.
    pub fn failing_thin_insulation() -> Self {
        let mut snap = Self::compliant_etics_dwelling();
        snap.airtightness_n50 = 4.5;
        snap.has_mechanical_ventilation = false;
        snap.bb2_details_conform = false;
        if let Some(measured) = snap.cases.iter_mut().flat_map(|case| case.numbers.iter_mut()).find(|number| number.id == "test_depressurisation") {
            measured.value = 460.0;
        }
        snap.thermal_bridges = vec![ThermalBridge { id: "tb-bad".into(), psi: 0.40, length_m: 50.0, bb2_type: "detailed".into() }];
        if let Some(zone) = snap.zones.first_mut() {
            zone.heaviness = "light".into();
            zone.night_ventilation = "none".into();
            zone.windows = vec![
                ZoneWindow { id: "win-south".into(), orientation: "S".into(), inclination_deg: 90.0, area_m2: 28.0, g_value: 0.70, shading_fc: 1.0 },
                ZoneWindow { id: "win-west".into(), orientation: "W".into(), inclination_deg: 90.0, area_m2: 12.0, g_value: 0.70, shading_fc: 1.0 },
            ];
        }
        if let Some(wall) = snap.elements.iter_mut().find(|e| e.id == "wall-north") {
            wall.layers = vec![
                LayerDocument { id: "concrete".into(), material_id: "concrete".into(), thickness_m: 0.20, lambda: 2.1, mu: 80.0, density: 2300.0, application_type: String::new(), compressive_class: String::new(), water_class: String::new(), tensile_class: String::new(), acoustic_class: String::new(), segments: vec![] },
                LayerDocument { id: "thin-eps".into(), material_id: "eps".into(), thickness_m: 0.004, lambda: 0.035, mu: 40.0, density: 20.0, application_type: "WI".into(), compressive_class: "dh".into(), water_class: "wk".into(), tensile_class: "tk".into(), acoustic_class: "sh".into(), segments: vec![] },
            ];
        }
        if let Some(roof) = snap.elements.iter_mut().find(|e| e.id == "roof") {
            if let Some(wool) = roof.layers.iter_mut().find(|l| l.id == "mineral-wool") {
                wool.thickness_m = 0.02;
            }
        }
        snap
    }

    /// 🪵 Compliant timber-frame wall subject fragment for ISO 6946 §6.7 assessments.
    pub fn with_timber_frame_wall(mut self) -> Self {
        self.elements.push(EnvelopeElement {
            id: "wall-timber-east".into(),
            kind: "wall".into(),
            zone_id: "zone-living".into(),
            orientation_deg: 90.0,
            inclination_deg: 90.0,
            adjacent: "exterior".into(),
            area_m2: 25.0,
            delta_u_g: 0.0,
            delta_u_f: 0.0,
            delta_u_r: 0.0,
            layers: vec![
                LayerDocument { id: "tf-plaster".into(), material_id: "gypsum_plaster".into(), thickness_m: 0.015, lambda: 0.70, mu: 10.0, density: 1400.0, application_type: String::new(), compressive_class: String::new(), water_class: String::new(), tensile_class: String::new(), acoustic_class: String::new(), segments: vec![] },
                LayerDocument {
                    id: "tf-stud-bay".into(),
                    material_id: "mineral_wool".into(),
                    thickness_m: 0.16,
                    lambda: 0.035,
                    mu: 1.3,
                    density: 100.5,
                    application_type: "WZ".into(), compressive_class: "dm".into(), water_class: "wk".into(), tensile_class: "tk".into(), acoustic_class: "sh".into(), segments: vec![
                        LayerSegment { id: "bay".into(), material_id: "mineral_wool".into(), fraction: 0.85, lambda: 0.035, mu: 1.3, density: 30.0 },
                        LayerSegment { id: "stud".into(), material_id: "softwood".into(), fraction: 0.15, lambda: 0.13, mu: 50.0, density: 500.0 },
                    ],
                },
                LayerDocument { id: "tf-osb".into(), material_id: "osb".into(), thickness_m: 0.015, lambda: 0.13, mu: 50.0, density: 650.0, application_type: String::new(), compressive_class: String::new(), water_class: String::new(), tensile_class: String::new(), acoustic_class: String::new(), segments: vec![] },
                LayerDocument { id: "tf-wool-ext".into(), material_id: "mineral_wool".into(), thickness_m: 0.06, lambda: 0.035, mu: 1.3, density: 30.0, application_type: String::new(), compressive_class: String::new(), water_class: String::new(), tensile_class: String::new(), acoustic_class: String::new(), segments: vec![] },
                LayerDocument { id: "tf-render".into(), material_id: "mineral_render".into(), thickness_m: 0.008, lambda: 0.70, mu: 20.0, density: 1600.0, application_type: String::new(), compressive_class: String::new(), water_class: String::new(), tensile_class: String::new(), acoustic_class: String::new(), segments: vec![] },
            ],
        });
        self
    }
}
//#endregion 🔖️Snapshot

//#region 🍃️FacetLeaves
/// 🍃️ The five handcrafted leaves of the `snapshot` schema facet.
pub const SNAPSHOT_LEAVES: semio_framework_schema_registry::FacetLeaves = semio_framework_schema_registry::FacetLeaves { rust: include_str!("🦀️.rs"), typescript: include_str!("🟦️.ts"), graphql: include_str!("🔗️.graphql"), json_schema: include_str!("🔣️.json"), proto: include_str!("🛰️.proto") };
//#endregion 🍃️FacetLeaves

use semio_s_plugin_norm_app_surface_live_core as app_surface;

/// 🧩 Parallel fraction of an inhomogeneous ISO 6946 §6.7 layer (area share of one material).
#[derive(Clone, Debug, Default, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
#[value(rename_all = "camelCase", default)]
pub struct LayerSegment {
    pub id: String,
    pub material_id: String,
    pub fraction: f64,
    pub lambda: f64,
    pub mu: f64,
    pub density: f64,
}

/// 🧱 One layer in an envelope build-up (interior → exterior), SI base units.
/// Empty `segments` = homogeneous; non-empty = ISO 6946 §6.7 upper/lower-bound method.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct LayerDocument {
    pub id: String,
    pub material_id: String,
    #[dsl(unit = "m")]
    pub thickness_m: f64,
    pub lambda: f64,
    pub mu: f64,
    pub density: f64,
    /// 📱️ DIN 4108-10 Table 1 application-type code (DAD, WAB, …).
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    pub application_type: String,
    /// 🏷️ DIN 4108-10 compressive / mechanical property class (dh/ds/dm/dk/dx).
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    pub compressive_class: String,
    /// 💧️ DIN 4108-10 water-absorption class (wk/wf/wd).
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    pub water_class: String,
    /// 🗂️ DIN 4108-10 tensile class (tk/tf).
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    pub tensile_class: String,
    /// 🔊️ DIN 4108-10 acoustic class (sh/sm/sg).
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    pub acoustic_class: String,
    #[dsl(table)]
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    pub segments: Vec<LayerSegment>,
}

/// 🪟 Transparent opening contribution for DIN 4108-2 §8 summer heat protection.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct ZoneWindow {
    pub id: String,
    pub orientation: String,
    #[dsl(unit = "deg")]
    pub inclination_deg: f64,
    #[dsl(unit = "m2")]
    pub area_m2: f64,
    pub g_value: f64,
    pub shading_fc: f64,
}

/// 🚪 Thermal zone / room used for summer heat protection aggregation.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct ThermalZone {
    pub id: String,
    #[dsl(unit = "m2")]
    pub floor_area_m2: f64,
    pub heaviness: String,
    pub night_ventilation: String,
    #[dsl(table)]
    pub windows: Vec<ZoneWindow>,
}

/// 🏛️ Opaque or transparent envelope element with ISO 6946 layer stack (incl. ΔU_g/ΔU_f/ΔU_r corrections).
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct EnvelopeElement {
    pub id: String,
    pub kind: String,
    pub zone_id: String,
    pub orientation_deg: f64,
    pub inclination_deg: f64,
    pub adjacent: String,
    #[dsl(unit = "m2")]
    pub area_m2: f64,
    pub delta_u_g: f64,
    pub delta_u_f: f64,
    pub delta_u_r: f64,
    #[dsl(table)]
    pub layers: Vec<LayerDocument>,
}

/// 🌉️ Linear thermal bridge (DIN 4108 Beiblatt 2).
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct ThermalBridge {
    pub id: String,
    pub psi: f64,
    #[dsl(unit = "m")]
    pub length_m: f64,
    pub bb2_type: String,
}

/// 📥️ The file formats the din4108 inputs are imported from, each through a leaf of the norm exchange contract.
pub const DIN4108_IMPORT_STDIO_KINDS: &[&str] = &["stdio.csv", "stdio.json", "stdio.tsv", "stdio.xlsx"];

/// 📤️ The file formats the din4108 inputs and verification report are exported to.
pub const DIN4108_EXPORT_STDIO_KINDS: &[&str] = &["stdio.csv", "stdio.docx", "stdio.json", "stdio.pdf", "stdio.tsv", "stdio.xlsx"];

/// 🗿️ The computed-compliance artifact this standard publishes on its app's `report:out` port —
/// lifted out of the pre-migration manifest's inline `.artifact_kind(ArtifactKindSpec { .. })` so the
/// artifact node, not the app, owns its own kind declaration.
pub fn artifact_kind() -> semio_plugin::ArtifactKindSpec {
    semio_plugin::ArtifactKindSpec {
        export_stdio_kinds: DIN4108_EXPORT_STDIO_KINDS.iter().map(|kind| kind.to_string()).collect(),
        import_stdio_kinds: DIN4108_IMPORT_STDIO_KINDS.iter().map(|kind| kind.to_string()).collect(),
        ..app_surface::artifact_kind_spec("din4108", "DIN 4108", DIN4108_DOCUMENT_SCHEMA)
    }
}

/// 🪪️ This subset's canonical `(artifact_kind, standard, subset)` coordinate (ticket
/// 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §1) — lives at the ARTIFACT level, not
/// under the sibling `editor` module, so a viewer file can read it without ever importing through it.
pub const DIN4108_DIALECT: semio_plugin::app::Dialect = semio_plugin::app::Dialect { artifact_kind: "s.norm-energy.din4108", standard: semio_plugin::app::StandardId("1"), subset: semio_plugin::app::SubsetId::ANY };

pub const DIN4108_DOCUMENT_SCHEMA: &str = "semio.norm.din4108/v1";

#[path = "../../🚪️io/🪶️sqlite/🦀️.rs"]
pub mod sqlite;

#[path = "../../🚪️io/🪞️records/🦀️.rs"]
mod records;
