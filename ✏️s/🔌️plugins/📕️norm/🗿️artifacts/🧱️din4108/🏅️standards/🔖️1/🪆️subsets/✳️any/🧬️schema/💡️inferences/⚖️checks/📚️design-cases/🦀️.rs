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
use semio_s_plugin_norm_compliance::design_case::{CaseCatalogue, CaseEntry, DesignCase, InputSpec, declared};
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckResult, CheckStatus, LocalizedCopy, record_ndp_reads};
use std::sync::OnceLock;

/// 📋️ Design cases for the DIN 4108 document editor. Every decided check cites the registry rows that its comparison read: all rows of a case with one check, else the rows whose id starts with the id of the check.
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
        let (checks, read) = record_ndp_reads(|| Self::compared(entry, annex, case));
        let known = Self::rests_on_a_known_limit(entry.id);
        let alone = checks.len() == 1;
        checks.into_iter().map(|check| {
            if matches!(check.status, CheckStatus::Warning | CheckStatus::UnverifiedBasis) {
                return check;
            }
            let group = format!("ndp.{}.", check.id.strip_suffix(&format!(".{}", case.id)).unwrap_or(&check.id));
            let own: Vec<&str> = read.iter().copied().filter(|id| alone || id.starts_with(&group)).collect();
            if !own.is_empty() {
                check.citing(&own)
            } else if check.status == CheckStatus::Pass && !known {
                crate::limit_not_read(check, (format!("the limit of {}, {}", entry.part, entry.clause).as_str(), format!("der Grenzwert aus {}, {}", entry.part, entry.clause).as_str()))
            } else {
                check
            }
        }).collect()
    }
}

impl Din4108Cases {
    /// 📖️ Entries whose pass needs no number from an unread standard: the airflow limits of GModG §26, a limit entered for the product, or a documented finding.
    /// See https://www.gesetze-im-internet.de/geg/__26.html
    pub fn rests_on_a_known_limit(entry_id: &str) -> bool {
        matches!(entry_id, "DINA-25" | "DINL-04" | "DINL-05" | "DINL-06" | "DINL-07" | "DINT-02" | "DINT-03" | "DINT-04") || Din4108PressureCases::entries().iter().any(|entry| entry.id == entry_id)
    }

    /// ⚖️ The bare comparison of a case with the limits in the program, before [`CaseCatalogue::evaluate`] judges whether those limits are known; an open row names the inputs that are not entered.
    pub fn compared(entry: &CaseEntry, annex: AnnexChoice, case: &DesignCase) -> Vec<CheckResult> {
        let absent: Vec<&InputSpec> = declared::<Self>(entry).into_iter().filter(|input| {
            let number = case.values.numbers.get(input.key).is_some_and(|value| value.is_finite());
            !number && case.values.texts.get(input.key).is_none_or(|text| text.trim().is_empty())
        }).collect();
        let mut checks = Self::assessed(entry, annex, case);
        if !absent.is_empty() {
            let names = |label: fn(&InputSpec) -> &'static str| absent.iter().map(|input| label(input)).collect::<Vec<_>>().join("; ");
            let (en, de) = (names(|input| input.en), names(|input| input.de));
            for check in checks.iter_mut().filter(|check| check.status == CheckStatus::UnverifiedBasis) {
                check.explanation = LocalizedCopy::new(format!("{} Not entered: {en}.", check.explanation.en), format!("{} Nicht eingegeben: {de}.", check.explanation.de));
            }
        }
        checks
    }

    fn assessed(entry: &CaseEntry, annex: AnnexChoice, case: &DesignCase) -> Vec<CheckResult> {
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
