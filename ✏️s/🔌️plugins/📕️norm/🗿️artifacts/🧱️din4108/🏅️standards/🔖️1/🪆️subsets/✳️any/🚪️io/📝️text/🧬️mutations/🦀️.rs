//! ⚡️ DIN 4108 artifact — `OpText`/`OpBinary` for `Din4108Mutation`.

//#region 📖️SemioGrammar
/// 📖️ Normative handcrafted text grammar for this facet (`dialect grammar`).
pub const COMPONENT_GRAMMAR_SEMIO: &str = include_str!("📖️.grammar.semio");
pub const COMPONENT_GRAMMAR_PATH: &str = concat!(module_path!(), "::📖️.grammar.semio");
//#endregion 📖️SemioGrammar

use crate::Din4108Mutation;
use semio_s_artifact_norm_din4108_mut_building::{change_climate_zone, change_usage, change_t_int_c, change_rh_int, change_airtightness_n50, change_has_mechanical_ventilation, change_bb2_details_conform};
use semio_s_artifact_norm_din4108_mut_zones::{insert_zone, remove_zone, change_zone_floor_area, change_zone_heaviness, change_zone_night_ventilation};
use semio_s_artifact_norm_din4108_mut_windows::{insert_zone_window, remove_zone_window, change_zone_window_area, change_zone_window_g_value, change_zone_window_shading_fc, change_zone_window_orientation, change_zone_window_inclination_deg};
use semio_s_artifact_norm_din4108_mut_elements::{insert_element, remove_element, change_element_area, change_element_adjacent, change_element_kind, change_element_orientation_deg, change_element_inclination_deg, change_element_delta_u_g, change_element_delta_u_f, change_element_delta_u_r};
use semio_s_artifact_norm_din4108_mut_layers::{insert_layer, remove_layer, reorder_layers, change_layer_thickness, change_layer_lambda, change_layer_mu, change_layer_material_id, change_layer_application_type, change_layer_compressive_class};
use semio_s_artifact_norm_din4108_mut_thermal_bridge::{insert_thermal_bridge, remove_thermal_bridge, change_thermal_bridge_psi, change_thermal_bridge_length, change_thermal_bridge_bb2_type};
use semio_s_artifact_norm_din4108_mut_building::{insert_case, remove_case, change_case_number, change_case_text, change_case_label_en, change_case_label_de, change_case_entry_id};
use protocol::OpText;

//#region 🔖️OpText
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslEnum)]
pub(crate) enum Din4108MutationDsl {
    ChangeClimateZone {
        new_climate_zone: semio_s_plugin_norm_compliance::ClimateZoneDe,
    },
    ChangeUsage {
        new_usage: String,
    },
    ChangeTIntC {
        new_t_int_c: f64,
    },
    ChangeRhInt {
        new_rh_int: f64,
    },
    ChangeAirtightnessN50 {
        new_airtightness_n50: f64,
    },
    ChangeHasMechanicalVentilation {
        new_has_mechanical_ventilation: bool,
    },
    ChangeBb2DetailsConform {
        new_bb2_details_conform: bool,
    },
    InsertZone {
        index: Option<usize>,
        #[dsl(block)]
        zone: semio_s_artifact_norm_din4108_model::ThermalZone,
    },
    RemoveZone {
        index: usize,
    },
    ChangeZoneFloorArea {
        zone_id: String,
        new_floor_area_m2: f64,
    },
    ChangeZoneHeaviness {
        zone_id: String,
        new_heaviness: String,
    },
    ChangeZoneNightVentilation {
        zone_id: String,
        new_night_ventilation: String,
    },
    InsertZoneWindow {
        zone_id: String,
        index: Option<usize>,
        #[dsl(block)]
        window: semio_s_artifact_norm_din4108_model::ZoneWindow,
    },
    RemoveZoneWindow {
        zone_id: String,
        index: usize,
    },
    ChangeZoneWindowArea {
        zone_id: String,
        window_id: String,
        new_area_m2: f64,
    },
    ChangeZoneWindowGValue {
        zone_id: String,
        window_id: String,
        new_g_value: f64,
    },
    ChangeZoneWindowShadingFc {
        zone_id: String,
        window_id: String,
        new_shading_fc: f64,
    },
    InsertElement {
        index: Option<usize>,
        #[dsl(block)]
        element: semio_s_artifact_norm_din4108_model::EnvelopeElement,
    },
    RemoveElement {
        index: usize,
    },
    ChangeElementArea {
        element_id: String,
        new_area_m2: f64,
    },
    ChangeElementAdjacent {
        element_id: String,
        new_adjacent: String,
    },
    ChangeElementKind {
        element_id: String,
        new_kind: String,
    },
    InsertLayer {
        element_id: String,
        index: Option<usize>,
        #[dsl(block)]
        layer: semio_s_artifact_norm_din4108_model::LayerDocument,
    },
    RemoveLayer {
        element_id: String,
        index: usize,
    },
    ReorderLayers {
        element_id: String,
        from: usize,
        to: usize,
    },
    ChangeLayerThickness {
        element_id: String,
        index: usize,
        new_thickness_m: f64,
    },
    ChangeLayerLambda {
        element_id: String,
        index: usize,
        new_lambda: f64,
    },
    ChangeLayerMu {
        element_id: String,
        index: usize,
        new_mu: f64,
    },
    ChangeLayerMaterialId {
        element_id: String,
        index: usize,
        new_material_id: String,
    },
    InsertThermalBridge {
        index: Option<usize>,
        #[dsl(block)]
        bridge: semio_s_artifact_norm_din4108_model::ThermalBridge,
    },
    RemoveThermalBridge {
        index: usize,
    },
    ChangeThermalBridgePsi {
        bridge_id: String,
        new_psi: f64,
    },
    ChangeThermalBridgeLength {
        bridge_id: String,
        new_length_m: f64,
    },
    ChangeElementOrientationDeg {
        element_id: String,
        new_orientation_deg: f64,
    },
    ChangeElementInclinationDeg {
        element_id: String,
        new_inclination_deg: f64,
    },
    ChangeElementDeltaUg {
        element_id: String,
        new_delta_u_g: f64,
    },
    ChangeElementDeltaUf {
        element_id: String,
        new_delta_u_f: f64,
    },
    ChangeElementDeltaUr {
        element_id: String,
        new_delta_u_r: f64,
    },
    ChangeThermalBridgeBb2Type {
        bridge_id: String,
        new_bb2_type: String,
    },
    ChangeZoneWindowOrientation {
        zone_id: String,
        window_id: String,
        new_orientation: String,
    },
    ChangeZoneWindowInclinationDeg {
        zone_id: String,
        window_id: String,
        new_inclination_deg: f64,
    },
    ChangeLayerApplicationType {
        element_id: String,
        index: usize,
        new_application_type: String,
    },
    InsertCase {
        index: usize,
        #[dsl(block)]
        case: semio_s_artifact_norm_din4108_model::CaseRow,
    },
    RemoveCase {
        id: String,
    },
    ChangeCaseNumber {
        case_id: String,
        key: String,
        value: Option<f64>,
    },
    ChangeCaseText {
        case_id: String,
        key: String,
        value: Option<String>,
    },
    ChangeCaseLabelEn {
        case_id: String,
        new_value: String,
    },
    ChangeCaseLabelDe {
        case_id: String,
        new_value: String,
    },
    ChangeCaseEntryId {
        case_id: String,
        new_value: String,
    },
    ChangeLayerCompressiveClass {
        element_id: String,
        index: usize,
        new_compressive_class: String,
    },
}

//#region 🔖️HandcraftedOpCodecs
impl OpText for Din4108MutationDsl {
    fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        let variants = <Self as semio_framework_dsl_record::DslVariants>::variants();
        for (keyword, spec_fn) in &variants {
            let probe = format!("{} ", keyword);
            if line == keyword.as_str() || line.starts_with(&probe) {
                let record = semio_framework_dsl_record::parse(line, &(spec_fn.ordinary)(), &semio_framework_dsl_record::ParseOptions { limits: semio_framework_diagnostic::Limits::default(), mode: semio_framework_dsl_record::SourceMode::Inline })?;
                return <Self as semio_framework_dsl_record::DslVariants>::from_named_record(keyword, &record);
            }
        }
        Err(semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue,(format!("unknown mutation line '{line}'")).to_string(),semio_framework_diagnostic::TextSpan::at(1,1)))
    }
    fn print_op(&self) -> String {
        let (keyword, record) = <Self as semio_framework_dsl_record::DslVariants>::to_named_record(self);
        let variants = <Self as semio_framework_dsl_record::DslVariants>::variants();
        let spec_fn = variants.iter().find(|(k, _)| k == &keyword).map(|(_, s)| *s).expect("variant spec must exist for its own keyword");
        semio_framework_dsl_record::print(&record, &(spec_fn.ordinary)(), semio_framework_dsl_record::JoinMode::Inline)
    }
}

impl OpText for Din4108Mutation {
    fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        Ok(din4108_mutation_from_dsl(Din4108MutationDsl::parse_op(line)?))
    }
    fn print_op(&self) -> String {
        din4108_mutation_to_dsl(self).print_op()
    }
}

//#endregion 🔖️HandcraftedOpCodecs

pub(crate) fn din4108_mutation_to_dsl(mutation: &Din4108Mutation) -> Din4108MutationDsl {
    match mutation {
        Din4108Mutation::ChangeClimateZone(payload) => Din4108MutationDsl::ChangeClimateZone { new_climate_zone: payload.new_climate_zone },
        Din4108Mutation::ChangeUsage(payload) => Din4108MutationDsl::ChangeUsage { new_usage: payload.new_usage.clone() },
        Din4108Mutation::ChangeTIntC(payload) => Din4108MutationDsl::ChangeTIntC { new_t_int_c: payload.new_t_int_c },
        Din4108Mutation::ChangeRhInt(payload) => Din4108MutationDsl::ChangeRhInt { new_rh_int: payload.new_rh_int },
        Din4108Mutation::ChangeAirtightnessN50(payload) => Din4108MutationDsl::ChangeAirtightnessN50 { new_airtightness_n50: payload.new_airtightness_n50 },
        Din4108Mutation::ChangeHasMechanicalVentilation(payload) => Din4108MutationDsl::ChangeHasMechanicalVentilation { new_has_mechanical_ventilation: payload.new_has_mechanical_ventilation },
        Din4108Mutation::ChangeBb2DetailsConform(payload) => Din4108MutationDsl::ChangeBb2DetailsConform { new_bb2_details_conform: payload.new_bb2_details_conform },
        Din4108Mutation::InsertZone(payload) => Din4108MutationDsl::InsertZone { index: payload.index, zone: payload.zone.clone() },
        Din4108Mutation::RemoveZone(payload) => Din4108MutationDsl::RemoveZone { index: payload.index },
        Din4108Mutation::ChangeZoneFloorArea(payload) => Din4108MutationDsl::ChangeZoneFloorArea { zone_id: payload.zone_id.clone(), new_floor_area_m2: payload.new_floor_area_m2 },
        Din4108Mutation::ChangeZoneHeaviness(payload) => Din4108MutationDsl::ChangeZoneHeaviness { zone_id: payload.zone_id.clone(), new_heaviness: payload.new_heaviness.clone() },
        Din4108Mutation::ChangeZoneNightVentilation(payload) => Din4108MutationDsl::ChangeZoneNightVentilation { zone_id: payload.zone_id.clone(), new_night_ventilation: payload.new_night_ventilation.clone() },
        Din4108Mutation::InsertZoneWindow(payload) => Din4108MutationDsl::InsertZoneWindow { zone_id: payload.zone_id.clone(), index: payload.index, window: payload.window.clone() },
        Din4108Mutation::RemoveZoneWindow(payload) => Din4108MutationDsl::RemoveZoneWindow { zone_id: payload.zone_id.clone(), index: payload.index },
        Din4108Mutation::ChangeZoneWindowArea(payload) => Din4108MutationDsl::ChangeZoneWindowArea { zone_id: payload.zone_id.clone(), window_id: payload.window_id.clone(), new_area_m2: payload.new_area_m2 },
        Din4108Mutation::ChangeZoneWindowGValue(payload) => Din4108MutationDsl::ChangeZoneWindowGValue { zone_id: payload.zone_id.clone(), window_id: payload.window_id.clone(), new_g_value: payload.new_g_value },
        Din4108Mutation::ChangeZoneWindowShadingFc(payload) => Din4108MutationDsl::ChangeZoneWindowShadingFc { zone_id: payload.zone_id.clone(), window_id: payload.window_id.clone(), new_shading_fc: payload.new_shading_fc },
        Din4108Mutation::InsertElement(payload) => Din4108MutationDsl::InsertElement { index: payload.index, element: payload.element.clone() },
        Din4108Mutation::RemoveElement(payload) => Din4108MutationDsl::RemoveElement { index: payload.index },
        Din4108Mutation::ChangeElementArea(payload) => Din4108MutationDsl::ChangeElementArea { element_id: payload.element_id.clone(), new_area_m2: payload.new_area_m2 },
        Din4108Mutation::ChangeElementAdjacent(payload) => Din4108MutationDsl::ChangeElementAdjacent { element_id: payload.element_id.clone(), new_adjacent: payload.new_adjacent.clone() },
        Din4108Mutation::ChangeElementKind(payload) => Din4108MutationDsl::ChangeElementKind { element_id: payload.element_id.clone(), new_kind: payload.new_kind.clone() },
        Din4108Mutation::InsertLayer(payload) => Din4108MutationDsl::InsertLayer { element_id: payload.element_id.clone(), index: payload.index, layer: payload.layer.clone() },
        Din4108Mutation::RemoveLayer(payload) => Din4108MutationDsl::RemoveLayer { element_id: payload.element_id.clone(), index: payload.index },
        Din4108Mutation::ReorderLayers(payload) => Din4108MutationDsl::ReorderLayers { element_id: payload.element_id.clone(), from: payload.from, to: payload.to },
        Din4108Mutation::ChangeLayerThickness(payload) => Din4108MutationDsl::ChangeLayerThickness { element_id: payload.element_id.clone(), index: payload.index, new_thickness_m: payload.new_thickness_m },
        Din4108Mutation::ChangeLayerLambda(payload) => Din4108MutationDsl::ChangeLayerLambda { element_id: payload.element_id.clone(), index: payload.index, new_lambda: payload.new_lambda },
        Din4108Mutation::ChangeLayerMu(payload) => Din4108MutationDsl::ChangeLayerMu { element_id: payload.element_id.clone(), index: payload.index, new_mu: payload.new_mu },
        Din4108Mutation::ChangeLayerMaterialId(payload) => Din4108MutationDsl::ChangeLayerMaterialId { element_id: payload.element_id.clone(), index: payload.index, new_material_id: payload.new_material_id.clone() },
        Din4108Mutation::InsertThermalBridge(payload) => Din4108MutationDsl::InsertThermalBridge { index: payload.index, bridge: payload.bridge.clone() },
        Din4108Mutation::RemoveThermalBridge(payload) => Din4108MutationDsl::RemoveThermalBridge { index: payload.index },
        Din4108Mutation::ChangeThermalBridgePsi(payload) => Din4108MutationDsl::ChangeThermalBridgePsi { bridge_id: payload.bridge_id.clone(), new_psi: payload.new_psi },
        Din4108Mutation::ChangeThermalBridgeLength(payload) => Din4108MutationDsl::ChangeThermalBridgeLength { bridge_id: payload.bridge_id.clone(), new_length_m: payload.new_length_m },

        Din4108Mutation::ChangeElementOrientationDeg(payload) => Din4108MutationDsl::ChangeElementOrientationDeg { element_id: payload.element_id.clone(), new_orientation_deg: payload.new_orientation_deg },
        Din4108Mutation::ChangeElementInclinationDeg(payload) => Din4108MutationDsl::ChangeElementInclinationDeg { element_id: payload.element_id.clone(), new_inclination_deg: payload.new_inclination_deg },
        Din4108Mutation::ChangeElementDeltaUg(payload) => Din4108MutationDsl::ChangeElementDeltaUg { element_id: payload.element_id.clone(), new_delta_u_g: payload.new_delta_u_g },
        Din4108Mutation::ChangeElementDeltaUf(payload) => Din4108MutationDsl::ChangeElementDeltaUf { element_id: payload.element_id.clone(), new_delta_u_f: payload.new_delta_u_f },
        Din4108Mutation::ChangeElementDeltaUr(payload) => Din4108MutationDsl::ChangeElementDeltaUr { element_id: payload.element_id.clone(), new_delta_u_r: payload.new_delta_u_r },
        Din4108Mutation::ChangeThermalBridgeBb2Type(payload) => Din4108MutationDsl::ChangeThermalBridgeBb2Type { bridge_id: payload.bridge_id.clone(), new_bb2_type: payload.new_bb2_type.clone() },
        Din4108Mutation::ChangeZoneWindowOrientation(payload) => Din4108MutationDsl::ChangeZoneWindowOrientation { zone_id: payload.zone_id.clone(), window_id: payload.window_id.clone(), new_orientation: payload.new_orientation.clone() },
        Din4108Mutation::ChangeZoneWindowInclinationDeg(payload) => Din4108MutationDsl::ChangeZoneWindowInclinationDeg { zone_id: payload.zone_id.clone(), window_id: payload.window_id.clone(), new_inclination_deg: payload.new_inclination_deg },
        Din4108Mutation::ChangeLayerApplicationType(payload) => Din4108MutationDsl::ChangeLayerApplicationType { element_id: payload.element_id.clone(), index: payload.index, new_application_type: payload.new_application_type.clone() },
        Din4108Mutation::InsertCase(payload) => Din4108MutationDsl::InsertCase { index: payload.index, case: payload.case.clone() },
        Din4108Mutation::RemoveCase(payload) => Din4108MutationDsl::RemoveCase { id: payload.id.clone() },
        Din4108Mutation::ChangeCaseNumber(payload) => Din4108MutationDsl::ChangeCaseNumber { case_id: payload.case_id.clone(), key: payload.key.clone(), value: payload.value },
        Din4108Mutation::ChangeCaseText(payload) => Din4108MutationDsl::ChangeCaseText { case_id: payload.case_id.clone(), key: payload.key.clone(), value: payload.value.clone() },
        Din4108Mutation::ChangeCaseLabelEn(payload) => Din4108MutationDsl::ChangeCaseLabelEn { case_id: payload.case_id.clone(), new_value: payload.new_value.clone() },
        Din4108Mutation::ChangeCaseLabelDe(payload) => Din4108MutationDsl::ChangeCaseLabelDe { case_id: payload.case_id.clone(), new_value: payload.new_value.clone() },
        Din4108Mutation::ChangeCaseEntryId(payload) => Din4108MutationDsl::ChangeCaseEntryId { case_id: payload.case_id.clone(), new_value: payload.new_value.clone() },
        Din4108Mutation::ChangeLayerCompressiveClass(payload) => Din4108MutationDsl::ChangeLayerCompressiveClass { element_id: payload.element_id.clone(), index: payload.index, new_compressive_class: payload.new_compressive_class.clone() },
    }
}

pub(crate) fn din4108_mutation_from_dsl(dsl: Din4108MutationDsl) -> Din4108Mutation {
    match dsl {
        Din4108MutationDsl::ChangeClimateZone { new_climate_zone } => Din4108Mutation::ChangeClimateZone(change_climate_zone::ChangeClimateZone { new_climate_zone }),
        Din4108MutationDsl::ChangeUsage { new_usage } => Din4108Mutation::ChangeUsage(change_usage::ChangeUsage { new_usage }),
        Din4108MutationDsl::ChangeTIntC { new_t_int_c } => Din4108Mutation::ChangeTIntC(change_t_int_c::ChangeTIntC { new_t_int_c }),
        Din4108MutationDsl::ChangeRhInt { new_rh_int } => Din4108Mutation::ChangeRhInt(change_rh_int::ChangeRhInt { new_rh_int }),
        Din4108MutationDsl::ChangeAirtightnessN50 { new_airtightness_n50 } => Din4108Mutation::ChangeAirtightnessN50(change_airtightness_n50::ChangeAirtightnessN50 { new_airtightness_n50 }),
        Din4108MutationDsl::ChangeHasMechanicalVentilation { new_has_mechanical_ventilation } => Din4108Mutation::ChangeHasMechanicalVentilation(change_has_mechanical_ventilation::ChangeHasMechanicalVentilation { new_has_mechanical_ventilation }),
        Din4108MutationDsl::ChangeBb2DetailsConform { new_bb2_details_conform } => Din4108Mutation::ChangeBb2DetailsConform(change_bb2_details_conform::ChangeBb2DetailsConform { new_bb2_details_conform }),
        Din4108MutationDsl::InsertZone { index, zone } => Din4108Mutation::InsertZone(insert_zone::InsertZone { index, zone }),
        Din4108MutationDsl::RemoveZone { index } => Din4108Mutation::RemoveZone(remove_zone::RemoveZone { index }),
        Din4108MutationDsl::ChangeZoneFloorArea { zone_id, new_floor_area_m2 } => Din4108Mutation::ChangeZoneFloorArea(change_zone_floor_area::ChangeZoneFloorArea { zone_id, new_floor_area_m2 }),
        Din4108MutationDsl::ChangeZoneHeaviness { zone_id, new_heaviness } => Din4108Mutation::ChangeZoneHeaviness(change_zone_heaviness::ChangeZoneHeaviness { zone_id, new_heaviness }),
        Din4108MutationDsl::ChangeZoneNightVentilation { zone_id, new_night_ventilation } => Din4108Mutation::ChangeZoneNightVentilation(change_zone_night_ventilation::ChangeZoneNightVentilation { zone_id, new_night_ventilation }),
        Din4108MutationDsl::InsertZoneWindow { zone_id, index, window } => Din4108Mutation::InsertZoneWindow(insert_zone_window::InsertZoneWindow { zone_id, index, window }),
        Din4108MutationDsl::RemoveZoneWindow { zone_id, index } => Din4108Mutation::RemoveZoneWindow(remove_zone_window::RemoveZoneWindow { zone_id, index }),
        Din4108MutationDsl::ChangeZoneWindowArea { zone_id, window_id, new_area_m2 } => Din4108Mutation::ChangeZoneWindowArea(change_zone_window_area::ChangeZoneWindowArea { zone_id, window_id, new_area_m2 }),
        Din4108MutationDsl::ChangeZoneWindowGValue { zone_id, window_id, new_g_value } => Din4108Mutation::ChangeZoneWindowGValue(change_zone_window_g_value::ChangeZoneWindowGValue { zone_id, window_id, new_g_value }),
        Din4108MutationDsl::ChangeZoneWindowShadingFc { zone_id, window_id, new_shading_fc } => Din4108Mutation::ChangeZoneWindowShadingFc(change_zone_window_shading_fc::ChangeZoneWindowShadingFc { zone_id, window_id, new_shading_fc }),
        Din4108MutationDsl::InsertElement { index, element } => Din4108Mutation::InsertElement(insert_element::InsertElement { index, element }),
        Din4108MutationDsl::RemoveElement { index } => Din4108Mutation::RemoveElement(remove_element::RemoveElement { index }),
        Din4108MutationDsl::ChangeElementArea { element_id, new_area_m2 } => Din4108Mutation::ChangeElementArea(change_element_area::ChangeElementArea { element_id, new_area_m2 }),
        Din4108MutationDsl::ChangeElementAdjacent { element_id, new_adjacent } => Din4108Mutation::ChangeElementAdjacent(change_element_adjacent::ChangeElementAdjacent { element_id, new_adjacent }),
        Din4108MutationDsl::ChangeElementKind { element_id, new_kind } => Din4108Mutation::ChangeElementKind(change_element_kind::ChangeElementKind { element_id, new_kind }),
        Din4108MutationDsl::InsertLayer { element_id, index, layer } => Din4108Mutation::InsertLayer(insert_layer::InsertLayer { element_id, index, layer }),
        Din4108MutationDsl::RemoveLayer { element_id, index } => Din4108Mutation::RemoveLayer(remove_layer::RemoveLayer { element_id, index }),
        Din4108MutationDsl::ReorderLayers { element_id, from, to } => Din4108Mutation::ReorderLayers(reorder_layers::ReorderLayers { element_id, from, to }),
        Din4108MutationDsl::ChangeLayerThickness { element_id, index, new_thickness_m } => Din4108Mutation::ChangeLayerThickness(change_layer_thickness::ChangeLayerThickness { element_id, index, new_thickness_m }),
        Din4108MutationDsl::ChangeLayerLambda { element_id, index, new_lambda } => Din4108Mutation::ChangeLayerLambda(change_layer_lambda::ChangeLayerLambda { element_id, index, new_lambda }),
        Din4108MutationDsl::ChangeLayerMu { element_id, index, new_mu } => Din4108Mutation::ChangeLayerMu(change_layer_mu::ChangeLayerMu { element_id, index, new_mu }),
        Din4108MutationDsl::ChangeLayerMaterialId { element_id, index, new_material_id } => Din4108Mutation::ChangeLayerMaterialId(change_layer_material_id::ChangeLayerMaterialId { element_id, index, new_material_id }),
        Din4108MutationDsl::InsertThermalBridge { index, bridge } => Din4108Mutation::InsertThermalBridge(insert_thermal_bridge::InsertThermalBridge { index, bridge }),
        Din4108MutationDsl::RemoveThermalBridge { index } => Din4108Mutation::RemoveThermalBridge(remove_thermal_bridge::RemoveThermalBridge { index }),
        Din4108MutationDsl::ChangeThermalBridgePsi { bridge_id, new_psi } => Din4108Mutation::ChangeThermalBridgePsi(change_thermal_bridge_psi::ChangeThermalBridgePsi { bridge_id, new_psi }),
        Din4108MutationDsl::ChangeThermalBridgeLength { bridge_id, new_length_m } => Din4108Mutation::ChangeThermalBridgeLength(change_thermal_bridge_length::ChangeThermalBridgeLength { bridge_id, new_length_m }),

        Din4108MutationDsl::ChangeElementOrientationDeg { element_id, new_orientation_deg } => Din4108Mutation::ChangeElementOrientationDeg(change_element_orientation_deg::ChangeElementOrientationDeg { element_id, new_orientation_deg }),
        Din4108MutationDsl::ChangeElementInclinationDeg { element_id, new_inclination_deg } => Din4108Mutation::ChangeElementInclinationDeg(change_element_inclination_deg::ChangeElementInclinationDeg { element_id, new_inclination_deg }),
        Din4108MutationDsl::ChangeElementDeltaUg { element_id, new_delta_u_g } => Din4108Mutation::ChangeElementDeltaUg(change_element_delta_u_g::ChangeElementDeltaUg { element_id, new_delta_u_g }),
        Din4108MutationDsl::ChangeElementDeltaUf { element_id, new_delta_u_f } => Din4108Mutation::ChangeElementDeltaUf(change_element_delta_u_f::ChangeElementDeltaUf { element_id, new_delta_u_f }),
        Din4108MutationDsl::ChangeElementDeltaUr { element_id, new_delta_u_r } => Din4108Mutation::ChangeElementDeltaUr(change_element_delta_u_r::ChangeElementDeltaUr { element_id, new_delta_u_r }),
        Din4108MutationDsl::ChangeThermalBridgeBb2Type { bridge_id, new_bb2_type } => Din4108Mutation::ChangeThermalBridgeBb2Type(change_thermal_bridge_bb2_type::ChangeThermalBridgeBb2Type { bridge_id, new_bb2_type }),
        Din4108MutationDsl::ChangeZoneWindowOrientation { zone_id, window_id, new_orientation } => Din4108Mutation::ChangeZoneWindowOrientation(change_zone_window_orientation::ChangeZoneWindowOrientation { zone_id, window_id, new_orientation }),
        Din4108MutationDsl::ChangeZoneWindowInclinationDeg { zone_id, window_id, new_inclination_deg } => Din4108Mutation::ChangeZoneWindowInclinationDeg(change_zone_window_inclination_deg::ChangeZoneWindowInclinationDeg { zone_id, window_id, new_inclination_deg }),
        Din4108MutationDsl::ChangeLayerApplicationType { element_id, index, new_application_type } => Din4108Mutation::ChangeLayerApplicationType(change_layer_application_type::ChangeLayerApplicationType { element_id, index, new_application_type }),
        Din4108MutationDsl::InsertCase { index, case } => Din4108Mutation::InsertCase(insert_case::InsertCase { index, case }),
        Din4108MutationDsl::RemoveCase { id } => Din4108Mutation::RemoveCase(remove_case::RemoveCase { id }),
        Din4108MutationDsl::ChangeCaseNumber { case_id, key, value } => Din4108Mutation::ChangeCaseNumber(change_case_number::ChangeCaseNumber { case_id, key, value }),
        Din4108MutationDsl::ChangeCaseText { case_id, key, value } => Din4108Mutation::ChangeCaseText(change_case_text::ChangeCaseText { case_id, key, value }),
        Din4108MutationDsl::ChangeCaseLabelEn { case_id, new_value } => Din4108Mutation::ChangeCaseLabelEn(change_case_label_en::ChangeCaseLabelEn { case_id, new_value }),
        Din4108MutationDsl::ChangeCaseLabelDe { case_id, new_value } => Din4108Mutation::ChangeCaseLabelDe(change_case_label_de::ChangeCaseLabelDe { case_id, new_value }),
        Din4108MutationDsl::ChangeCaseEntryId { case_id, new_value } => Din4108Mutation::ChangeCaseEntryId(change_case_entry_id::ChangeCaseEntryId { case_id, new_value }),
        Din4108MutationDsl::ChangeLayerCompressiveClass { element_id, index, new_compressive_class } => Din4108Mutation::ChangeLayerCompressiveClass(change_layer_compressive_class::ChangeLayerCompressiveClass { element_id, index, new_compressive_class }),
    }
}

/// 🎲️ The one document every demo case applies to: the compliant ETICS dwelling plus one pressure-test case.
#[cfg(test)]
fn demo_mutation_base() -> semio_s_artifact_norm_din4108_model::Din4108Snapshot {
    let mut snapshot = semio_s_artifact_norm_din4108_model::Din4108Snapshot::compliant_etics_dwelling();
    snapshot.cases = vec![semio_s_artifact_norm_din4108_model::CaseRow {
        id: "pressure-test".into(), entry_id: "G26-01".into(),
        label_en: "Pressure test".into(), label_de: "Differenzdruckmessung".into(),
        numbers: vec![semio_s_artifact_norm_din4108_model::CaseNumber { id: "test_volume".into(), value: 250.0 }],
        texts: vec![semio_s_artifact_norm_din4108_model::CaseText { id: "test_ventilation".into(), value: "natural".into() }],
    }];
    snapshot
}

/// 🎲️ One mutation of every variant, in a valid state of [`demo_mutation_base`].
#[cfg(test)]
fn demo_mutation_cases() -> Vec<Din4108Mutation> {
    use semio_s_plugin_norm_compliance::ClimateZoneDe;
    vec![
        Din4108Mutation::InsertCase(insert_case::InsertCase {
            index: 0,
            case: semio_s_artifact_norm_din4108_model::CaseRow {
                id: "pressure-test-2".into(), entry_id: "G26-01".into(),
                label_en: "Pressure test".into(), label_de: "Differenzdruckmessung".into(),
                numbers: vec![], texts: vec![],
            },
        }),
        Din4108Mutation::RemoveCase(remove_case::RemoveCase { id: "pressure-test".into() }),
        Din4108Mutation::ChangeCaseNumber(change_case_number::ChangeCaseNumber { case_id: "pressure-test".into(), key: "test_volume".into(), value: Some(300.0) }),
        Din4108Mutation::ChangeCaseText(change_case_text::ChangeCaseText { case_id: "pressure-test".into(), key: "test_ventilation".into(), value: Some("mechanical".into()) }),
        Din4108Mutation::ChangeCaseLabelEn(change_case_label_en::ChangeCaseLabelEn { case_id: "pressure-test".into(), new_value: "Airtightness pressure test".into() }),
        Din4108Mutation::ChangeCaseLabelDe(change_case_label_de::ChangeCaseLabelDe { case_id: "pressure-test".into(), new_value: "Luftdichtheitsprüfung".into() }),
        Din4108Mutation::ChangeCaseEntryId(change_case_entry_id::ChangeCaseEntryId { case_id: "pressure-test".into(), new_value: "G26-02".into() }),
        Din4108Mutation::ChangeClimateZone(change_climate_zone::ChangeClimateZone { new_climate_zone: ClimateZoneDe::Zone3 }),
        Din4108Mutation::ChangeUsage(change_usage::ChangeUsage { new_usage: "nonresidential".into() }),
        Din4108Mutation::ChangeTIntC(change_t_int_c::ChangeTIntC { new_t_int_c: 21.5 }),
        Din4108Mutation::ChangeRhInt(change_rh_int::ChangeRhInt { new_rh_int: 0.55 }),
        Din4108Mutation::ChangeAirtightnessN50(change_airtightness_n50::ChangeAirtightnessN50 { new_airtightness_n50: 1.2 }),
        Din4108Mutation::ChangeHasMechanicalVentilation(change_has_mechanical_ventilation::ChangeHasMechanicalVentilation { new_has_mechanical_ventilation: false }),
        Din4108Mutation::ChangeBb2DetailsConform(change_bb2_details_conform::ChangeBb2DetailsConform { new_bb2_details_conform: false }),
        Din4108Mutation::RemoveZone(remove_zone::RemoveZone { index: 0 }),
        Din4108Mutation::RemoveElement(remove_element::RemoveElement { index: 0 }),
        Din4108Mutation::RemoveThermalBridge(remove_thermal_bridge::RemoveThermalBridge { index: 0 }),
        Din4108Mutation::ChangeZoneFloorArea(change_zone_floor_area::ChangeZoneFloorArea { zone_id: "zone-living".into(), new_floor_area_m2: 40.0 }),
        Din4108Mutation::ChangeElementArea(change_element_area::ChangeElementArea { element_id: "wall-north".into(), new_area_m2: 12.0 }),
        Din4108Mutation::ChangeLayerThickness(change_layer_thickness::ChangeLayerThickness { element_id: "wall-north".into(), index: 0, new_thickness_m: 0.2 }),
        Din4108Mutation::ChangeLayerLambda(change_layer_lambda::ChangeLayerLambda { element_id: "wall-north".into(), index: 0, new_lambda: 0.035 }),
        Din4108Mutation::ChangeThermalBridgePsi(change_thermal_bridge_psi::ChangeThermalBridgePsi { bridge_id: "tb-window-reveal".into(), new_psi: 0.06 }),
        Din4108Mutation::ChangeThermalBridgeLength(change_thermal_bridge_length::ChangeThermalBridgeLength { bridge_id: "tb-window-reveal".into(), new_length_m: 8.0 }),
        Din4108Mutation::ChangeElementOrientationDeg(change_element_orientation_deg::ChangeElementOrientationDeg { element_id: "wall-north".into(), new_orientation_deg: 180.0 }),
        Din4108Mutation::ChangeThermalBridgeBb2Type(change_thermal_bridge_bb2_type::ChangeThermalBridgeBb2Type { bridge_id: "tb-window-reveal".into(), new_bb2_type: "categoryB".into() }),
        Din4108Mutation::ChangeLayerApplicationType(change_layer_application_type::ChangeLayerApplicationType { element_id: "wall-north".into(), index: 0, new_application_type: "WAP".into() }),
    ]
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

#[allow(unused_imports)]
mod mutations_codec {
use crate::text::*;
use crate::*;
use semio_s_artifact_norm_din4108_diff::Din4108Diff;
use semio_s_artifact_norm_din4108_model::Din4108Snapshot;
use semio_s_artifact_norm_din4108_mut_building::change_climate_zone;
use semio_s_artifact_norm_din4108_mut_building::change_usage;
use semio_s_artifact_norm_din4108_mut_building::change_t_int_c;
use semio_s_artifact_norm_din4108_mut_building::change_rh_int;
use semio_s_artifact_norm_din4108_mut_building::change_airtightness_n50;
use semio_s_artifact_norm_din4108_mut_building::change_has_mechanical_ventilation;
use semio_s_artifact_norm_din4108_mut_building::change_bb2_details_conform;
use semio_s_artifact_norm_din4108_mut_zones::insert_zone;
use semio_s_artifact_norm_din4108_mut_zones::remove_zone;
use semio_s_artifact_norm_din4108_mut_zones::change_zone_floor_area;
use semio_s_artifact_norm_din4108_mut_zones::change_zone_heaviness;
use semio_s_artifact_norm_din4108_mut_zones::change_zone_night_ventilation;
use semio_s_artifact_norm_din4108_mut_windows::insert_zone_window;
use semio_s_artifact_norm_din4108_mut_windows::remove_zone_window;
use semio_s_artifact_norm_din4108_mut_windows::change_zone_window_area;
use semio_s_artifact_norm_din4108_mut_windows::change_zone_window_g_value;
use semio_s_artifact_norm_din4108_mut_windows::change_zone_window_shading_fc;
use semio_s_artifact_norm_din4108_mut_elements::insert_element;
use semio_s_artifact_norm_din4108_mut_elements::remove_element;
use semio_s_artifact_norm_din4108_mut_elements::change_element_area;
use semio_s_artifact_norm_din4108_mut_elements::change_element_adjacent;
use semio_s_artifact_norm_din4108_mut_elements::change_element_kind;
use semio_s_artifact_norm_din4108_mut_layers::insert_layer;
use semio_s_artifact_norm_din4108_mut_layers::remove_layer;
use semio_s_artifact_norm_din4108_mut_layers::reorder_layers;
use semio_s_artifact_norm_din4108_mut_layers::change_layer_thickness;
use semio_s_artifact_norm_din4108_mut_layers::change_layer_lambda;
use semio_s_artifact_norm_din4108_mut_layers::change_layer_mu;
use semio_s_artifact_norm_din4108_mut_layers::change_layer_material_id;
use semio_s_artifact_norm_din4108_mut_thermal_bridge::insert_thermal_bridge;
use semio_s_artifact_norm_din4108_mut_thermal_bridge::remove_thermal_bridge;
use semio_s_artifact_norm_din4108_mut_thermal_bridge::change_thermal_bridge_psi;
use semio_s_artifact_norm_din4108_mut_thermal_bridge::change_thermal_bridge_length;
use semio_s_artifact_norm_din4108_mut_elements::change_element_orientation_deg;
use semio_s_artifact_norm_din4108_mut_elements::change_element_inclination_deg;
use semio_s_artifact_norm_din4108_mut_elements::change_element_delta_u_g;
use semio_s_artifact_norm_din4108_mut_elements::change_element_delta_u_f;
use semio_s_artifact_norm_din4108_mut_elements::change_element_delta_u_r;
use semio_s_artifact_norm_din4108_mut_thermal_bridge::change_thermal_bridge_bb2_type;
use semio_s_artifact_norm_din4108_mut_windows::change_zone_window_orientation;
use semio_s_artifact_norm_din4108_mut_windows::change_zone_window_inclination_deg;
use semio_s_artifact_norm_din4108_mut_layers::change_layer_application_type;
use semio_s_artifact_norm_din4108_mut_layers::change_layer_compressive_class;

pub fn decode_din4108_mutation_json(text: &str) -> Result<Din4108Mutation, String> {
    semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| error.to_string())
}
}
pub use crate::text::mutations_codec::*;

/// 📜️ Describes the artifact mutation dialect.
pub const MUTATION_GRAMMAR_SEMIO: &str = include_str!("📖️mutations.grammar.semio");
/// 🧭️ Identifies the artifact mutation grammar.
pub const MUTATION_GRAMMAR_PATH: &str = concat!(module_path!(), "::📖️mutations.grammar.semio");
