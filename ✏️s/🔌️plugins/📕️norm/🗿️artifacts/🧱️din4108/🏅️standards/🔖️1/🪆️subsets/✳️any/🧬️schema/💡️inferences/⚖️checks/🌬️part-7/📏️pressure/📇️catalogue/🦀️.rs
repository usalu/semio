//! 📇️ DIN 4108 worked pressure tests under [GModG §26](https://www.gesetze-im-internet.de/geg/__26.html).

use super::{AirflowBasis, PressureTest, PressureTestGap, TestScope, VOLUME_METHOD_MAX_M3, evaluate_pressure_test};
use semio_s_plugin_norm_compliance::design_case::{CaseCatalogue, CaseEntry, DesignCase, InputSpec};
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckResult, CheckStatus, ClauseId, LocalizedCopy, Quantity, QuantityKind, Remedy, SubjectRef};

#[path = "📚️inputs/🦀️.rs"]
mod inputs;

const STANDARD: &str = "GModG";
const ENTRIES: &[CaseEntry] = &[
    CaseEntry { id: "G26-01", part: STANDARD, clause: "§26(1)–(2)", en: "Airtightness by conditioned volume", de: "Luftdichtheit mit Bezug auf das Luftvolumen", inputs: &["test_protocol", "test_ventilation", "test_volume", "test_pressurisation", "test_depressurisation"], geometry: None },
    CaseEntry { id: "G26-02", part: STANDARD, clause: "§26(1), (3)", en: "Airtightness by envelope area", de: "Luftdichtheit mit Bezug auf die Hüllfläche", inputs: &["test_protocol", "test_ventilation", "test_volume", "test_area", "test_pressurisation", "test_depressurisation"], geometry: None },
    CaseEntry { id: "G26-03", part: STANDARD, clause: "§26(1)–(4)", en: "Separate non-residential zone test", de: "Getrennter Nachweis einer Nichtwohngebäudezone", inputs: &["test_protocol", "test_zone_basis", "test_ventilation", "test_volume", "test_area", "test_pressurisation", "test_depressurisation"], geometry: None },
    CaseEntry { id: "G26-04", part: STANDARD, clause: "§26(1)–(3), (5)", en: "Documented sample of identical units", de: "Dokumentierte Stichprobe gleichartiger Nutzeinheiten", inputs: &["test_protocol", "test_sample_basis", "test_ventilation", "test_volume", "test_area", "test_pressurisation", "test_depressurisation"], geometry: None },
];

/// 🗂️ Worked airflow tests available in the DIN 4108 catalogue.
pub struct Din4108PressureCases;

impl CaseCatalogue for Din4108PressureCases {
    fn entries() -> Vec<CaseEntry> {
        ENTRIES.to_vec()
    }

    fn new_document_case(entry: &CaseEntry, id: &str) -> DesignCase {
        let mut values = semio_s_plugin_norm_compliance::design_case::CaseValues::default();
        values.texts.insert("test_protocol".into(), "unconfirmed".into());
        DesignCase { id: id.into(), label_en: entry.en.into(), label_de: entry.de.into(), entry_id: entry.id.into(), values }
    }

    fn vocabulary() -> &'static [InputSpec] {
        inputs::VOCABULARY
    }

    fn evaluate(entry: &CaseEntry, _annex: AnnexChoice, case: &DesignCase) -> Vec<CheckResult> {
        let subject = SubjectRef::new(&case.id, format!("cases[id={}]", case.id), LocalizedCopy::new(entry.en, entry.de));
        let check = |key: &str, title: LocalizedCopy| {
            CheckResult::assess(format!("gmodg.26.{}.{key}.{}", entry.id.to_ascii_lowercase(), case.id), STANDARD, ClauseId::new(STANDARD, "§26", entry.clause), subject.clone(), title).annex(AnnexChoice::De)
        };
        let evaluated = pressure_input(entry.id, case).and_then(|test| evaluate_pressure_test(test).map(|result| (test, result)));
        let (test, result) = match evaluated {
            Ok(value) => value,
            Err(gap) => return vec![check("input", LocalizedCopy::new(entry.en, entry.de))
                .status(CheckStatus::UnverifiedBasis).explanation(missing_basis(gap)).build()],
        };
        let paragraph = if matches!(test.basis, AirflowBasis::Volume) { "§26(2)" } else { "§26(3)" };
        [
            ("pressurisation", "test_pressurisation", LocalizedCopy::new("Airflow at +50 Pa", "Volumenstrom bei +50 Pa"), test.pressurisation_m3_h, result.pressurisation_passes),
            ("depressurisation", "test_depressurisation", LocalizedCopy::new("Airflow at −50 Pa", "Volumenstrom bei −50 Pa"), test.depressurisation_m3_h, result.depressurisation_passes),
        ].into_iter().map(|(key, input, title, measured, passes)| {
            let current = normalized_flow(test, measured);
            let maximum = normalized_flow(test, result.limit_m3_h);
            let assessment = check(key, title.clone())
                .utilization(current, maximum)
                .status(if passes { CheckStatus::Pass } else { CheckStatus::Fail })
                .explanation(LocalizedCopy::new(
                    &format!("Measured {measured:.2} m³/h against the {paragraph} maximum of {:.2} m³/h. Both pressure directions must meet the limit.", result.limit_m3_h),
                    &format!("Gemessen {} m³/h gegenüber dem Höchstwert nach {paragraph} von {} m³/h. Beide Druckrichtungen müssen den Grenzwert einhalten.", semio_s_plugin_norm_compliance::german_number(format_args!("{measured:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", result.limit_m3_h))),
                ));
            if passes {
                return assessment.build();
            }
            let mut remedy = Remedy::at_most(
                SubjectRef::new(&case.id, semio_s_plugin_norm_compliance::design_case::input_path(&case.id, input, true), title),
                current,
                maximum,
                LocalizedCopy::new(
                    "Seal the leakage paths and repeat the pressure test. Record the new measured airflow.",
                    "Leckagen abdichten und die Differenzdruckmessung wiederholen. Den neu gemessenen Volumenstrom erfassen.",
                ),
            );
            remedy.applicable = false;
            assessment.remedy(remedy).build()
        }).collect()
    }
}

fn normalized_flow(test: PressureTest, cubic_metres_per_hour: f64) -> Quantity {
    match test.basis {
        AirflowBasis::Volume => Quantity::new(QuantityKind::VentilationRate, cubic_metres_per_hour / test.conditioned_volume_m3),
        AirflowBasis::EnvelopeArea { envelope_area_m2 } => Quantity::new(QuantityKind::AirPermeability, cubic_metres_per_hour / envelope_area_m2),
    }
}

fn pressure_input(entry_id: &str, case: &DesignCase) -> Result<PressureTest, PressureTestGap> {
    let text = |key: &str| case.values.texts.get(key).map(String::as_str).unwrap_or_default();
    let number = |key: &str| case.values.numbers.get(key).copied().unwrap_or(f64::NAN);
    let confirmed = text("test_protocol") == "confirmed";
    let mechanical_ventilation = match text("test_ventilation") {
        "mechanical" => true,
        "natural" => false,
        _ => return Err(PressureTestGap::VentilationDeclaration),
    };
    let volume = number("test_volume");
    let basis = match entry_id {
        "G26-01" => AirflowBasis::Volume,
        "G26-02" => AirflowBasis::EnvelopeArea { envelope_area_m2: number("test_area") },
        "G26-03" | "G26-04" if volume > VOLUME_METHOD_MAX_M3 => AirflowBasis::EnvelopeArea { envelope_area_m2: number("test_area") },
        "G26-03" | "G26-04" => AirflowBasis::Volume,
        _ => return Err(PressureTestGap::UnknownCase),
    };
    let scope = match entry_id {
        "G26-03" => TestScope::NonResidentialZone {
            non_residential: true,
            only_selected_zones: text("test_zone_basis") == "selected",
            different_requirements: text("test_zone_basis") == "different",
        },
        "G26-04" => {
            let sample = text("test_sample_basis") == "confirmed";
            TestScope::ExteriorUnitSample { identical_units: sample, exterior_access_only: sample, annex_nb_confirmed: sample }
        }
        _ => TestScope::WholeBuilding,
    };
    Ok(PressureTest {
        before_completion: confirmed,
        annex_na_confirmed: confirmed,
        conditioned_volume_m3: volume,
        mechanical_ventilation,
        pressurisation_m3_h: number("test_pressurisation"),
        depressurisation_m3_h: number("test_depressurisation"),
        scope,
        basis,
    })
}

fn missing_basis(gap: PressureTestGap) -> LocalizedCopy {
    let (en, de) = match gap {
        PressureTestGap::MeasurementBasis => ("Confirm a pre-completion pressure test according to DIN EN ISO 9972:2018-12 Annex NA.", "Eine Prüfung vor Fertigstellung nach DIN EN ISO 9972:2018-12 Anhang NA bestätigen."),
        PressureTestGap::InvalidTestScope => ("Confirm eligibility for separate zone testing or sampling identical units.", "Zulässigkeit einer Zonenprüfung oder Stichprobe gleichartiger Nutzeinheiten bestätigen."),
        PressureTestGap::ConditionedVolume => ("Enter the heated or cooled air volume.", "Das beheizte oder gekühlte Luftvolumen eingeben."),
        PressureTestGap::MeasuredAirflow => ("Enter the measured airflows at +50 Pa and −50 Pa.", "Die gemessenen Volumenströme bei +50 Pa und −50 Pa eingeben."),
        PressureTestGap::IneligibleAreaMethod => ("Use the conditioned-volume case G26-01 for a building with up to 1,500 m³.", "Für ein Gebäude mit bis zu 1.500 m³ den Luftvolumen-Fall G26-01 verwenden."),
        PressureTestGap::RequiredAreaMethod => ("For more than 1,500 m³, use the envelope-area case G26-02 and enter the measured envelope area.", "Über 1.500 m³ den Hüllflächen-Fall G26-02 verwenden und die ermittelte Hüllfläche eingeben."),
        PressureTestGap::EnvelopeArea => ("Enter the envelope area for the tested subject.", "Die Hüllfläche des geprüften Bereichs eingeben."),
        PressureTestGap::VentilationDeclaration => ("Specify whether the tested subject has mechanical ventilation.", "Angeben, ob der geprüfte Bereich eine raumlufttechnische Anlage hat."),
        PressureTestGap::UnknownCase => ("Select a recognised §26 test case.", "Einen vorgesehenen Prüffall nach §26 wählen."),
    };
    LocalizedCopy::new(en, de)
}

