//! 📚️ The DIN 4108 design-case catalogue combining the supported standard procedures.

use crate::part_3::catalogue::Din4108PeriodCases;
use crate::part_2::scope::{Din4108RoomScopeCases, ROOM_ENTRY, JunctionCases, JUNCTION_ENTRY};
use crate::bb_2::detail_corrigendum::Din4108DetailCases;
use semio_s_artifact_norm_din4108_bonding_cases::Din4108BondCases;
use semio_s_artifact_norm_din4108_rain_cases::RainCases;
use semio_s_artifact_norm_din4108_roof_cases::Din4108RoofCases;
use crate::part_7::pressure_test::catalogue::Din4108PressureCases;
use crate::part_7::concept::{Din4108AirtightnessPlans, PLAN_ENTRY, QUALITY_ENTRY};
use crate::part_7::material::{MaterialCases, ENTRY as MATERIAL_ENTRY};
use semio_s_artifact_norm_din4108_connection_cases::ConnectionCases;
use semio_s_artifact_norm_din4108_mould_cases::MouldExposureCases;
use semio_s_plugin_norm_compliance::design_case::{CaseCatalogue, CaseEntry, DesignCase, InputSpec};
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckResult};
use std::sync::OnceLock;

/// 📋️ Design cases for the DIN 4108 document editor.
pub struct Din4108Cases;

impl CaseCatalogue for Din4108Cases {
    fn entries() -> Vec<CaseEntry> {
        let mut entries = Din4108PressureCases::entries();
        entries.extend(Din4108PeriodCases::entries());
        entries.extend(RainCases::entries());
        entries.extend(Din4108RoofCases::entries());
        entries.extend(Din4108AirtightnessPlans::entries());
        entries.extend(ConnectionCases::entries());
        entries.extend(MaterialCases::entries());
        entries.extend(Din4108BondCases::entries());
        entries.extend(Din4108RoomScopeCases::entries());
        entries.extend(JunctionCases::entries());
        entries.extend(Din4108DetailCases::entries());
        entries.extend(MouldExposureCases::entries());
        entries
    }

    fn vocabulary() -> &'static [InputSpec] {
        static VOCABULARY: OnceLock<Vec<InputSpec>> = OnceLock::new();
        VOCABULARY.get_or_init(|| {
            Din4108PressureCases::vocabulary().iter().chain(Din4108PeriodCases::vocabulary()).chain(RainCases::vocabulary()).chain(Din4108RoofCases::vocabulary()).chain(Din4108AirtightnessPlans::vocabulary()).chain(ConnectionCases::vocabulary()).chain(MaterialCases::vocabulary()).chain(Din4108BondCases::vocabulary()).chain(Din4108RoomScopeCases::vocabulary()).chain(JunctionCases::vocabulary()).chain(Din4108DetailCases::vocabulary()).chain(MouldExposureCases::vocabulary()).copied().collect()
        })
    }

    fn new_document_case(entry: &CaseEntry, id: &str) -> DesignCase {
        if Din4108PeriodCases::contains(entry.id) {
            Din4108PeriodCases::new_document_case(entry, id)
        } else if RainCases::contains(entry.id) {
            RainCases::new_document_case(entry, id)
        } else if Din4108RoofCases::contains(entry.id) {
            Din4108RoofCases::new_document_case(entry, id)
        } else if Din4108DetailCases::contains(entry.id) {
            Din4108DetailCases::new_document_case(entry, id)
        } else if ConnectionCases::contains(entry.id) {
            ConnectionCases::new_document_case(entry, id)
        } else if MouldExposureCases::contains(entry.id) {
            MouldExposureCases::new_document_case(entry, id)
        } else if entry.id == MATERIAL_ENTRY {
            MaterialCases::new_document_case(entry, id)
        } else if entry.id == JUNCTION_ENTRY {
            JunctionCases::new_document_case(entry, id)
        } else if entry.id == ROOM_ENTRY {
            Din4108RoomScopeCases::new_document_case(entry, id)
        } else if Din4108BondCases::contains(entry.id) {
            Din4108BondCases::new_document_case(entry, id)
        } else if matches!(entry.id, PLAN_ENTRY | QUALITY_ENTRY) {
            Din4108AirtightnessPlans::new_document_case(entry, id)
        } else {
            Din4108PressureCases::new_document_case(entry, id)
        }
    }

    fn evaluate(entry: &CaseEntry, annex: AnnexChoice, case: &DesignCase) -> Vec<CheckResult> {
        if Din4108PeriodCases::contains(entry.id) {
            Din4108PeriodCases::evaluate(entry, annex, case)
        } else if RainCases::contains(entry.id) {
            RainCases::evaluate(entry, annex, case)
        } else if Din4108RoofCases::contains(entry.id) {
            Din4108RoofCases::evaluate(entry, annex, case)
        } else if Din4108DetailCases::contains(entry.id) {
            Din4108DetailCases::evaluate(entry, annex, case)
        } else if ConnectionCases::contains(entry.id) {
            ConnectionCases::evaluate(entry, annex, case)
        } else if MouldExposureCases::contains(entry.id) {
            MouldExposureCases::evaluate(entry, annex, case)
        } else if entry.id == MATERIAL_ENTRY {
            MaterialCases::evaluate(entry, annex, case)
        } else if entry.id == JUNCTION_ENTRY {
            JunctionCases::evaluate(entry, annex, case)
        } else if entry.id == ROOM_ENTRY {
            Din4108RoomScopeCases::evaluate(entry, annex, case)
        } else if Din4108BondCases::contains(entry.id) {
            Din4108BondCases::evaluate(entry, annex, case)
        } else if matches!(entry.id, PLAN_ENTRY | QUALITY_ENTRY) {
            Din4108AirtightnessPlans::evaluate(entry, annex, case)
        } else {
            Din4108PressureCases::evaluate(entry, annex, case)
        }
    }
}
