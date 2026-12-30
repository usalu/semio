//! 💡️ Din4108 inference schema — outline + compliance evaluate.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

use semio_s_artifact_norm_din4108_model::Din4108Snapshot;
use framework_schema::ArtifactSchema;

//#region 🔖️Inference
/// 💡️ Everything inferable from a din4108 snapshot.
#[derive(Clone, Debug, Default, PartialEq, ArtifactSchema, value_derive::ToValue, value_derive::FromValue)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
#[artifact_schema(id = "s.norm-energy.din4108.inference")]
pub struct Din4108Inference {
    #[derived]
    pub outline: Din4108Outline,
}

impl protocol::Inference<Din4108Snapshot> for Din4108Inference {
    fn infer(snapshot: &Din4108Snapshot) -> Result<Self, semio_framework_value::ValueError> {
        Ok({
        Self { outline: Din4108Outline::compute(snapshot) }
    
        })
    }
}

impl protocol::InferenceSpec<Din4108Snapshot> for Din4108Inference {
    fn inference_schema_id() -> &'static str {
        "s.norm-energy.din4108.inference"
    }
    fn schema_version() -> u32 {
        1
    }
    fn fields() -> &'static [protocol::InferenceFieldSpec] {
        &[protocol::InferenceFieldSpec {
            id: "s.norm-energy.din4108.inference.outline",
            reads: &[
                "climateZone",
                "usage",
                "tIntC",
                "rhInt",
                "hasMechanicalVentilation",
                "airtightnessN50",
                "bb2DetailsConform",
                "zones",
                "elements",
                "thermalBridges",
            ],
        }]
    }
}
//#endregion 🔖️Inference

//#region 🔖️Descriptor
/// 💡️ Registers `s.norm-energy.din4108.inference` facet leaves.
pub fn din4108_artifact_inference_descriptor() -> semio_framework_schema_registry::ArtifactInferenceDescriptor {
    semio_framework_schema_registry::ArtifactInferenceDescriptor {
        id: "s.norm-energy.din4108.inference",
        inference: semio_framework_schema_registry::FacetLeaves {
            rust: include_str!("🦀️.rs"),
            typescript: include_str!("🟦️.ts"),
            graphql: include_str!("🔗️.graphql"),
            json_schema: include_str!("🔣️.json"),
            proto: include_str!("🛰️.proto"),
        },
    }
}
//#endregion 🔖️Descriptor

#[cfg(test)]
//#region 🧪️Tests
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

//#region 🔖️ComplianceReport
use semio_s_plugin_norm_compliance::incremental_evaluation::Scope;
use semio_s_plugin_norm_compliance::CheckReport;
use semio_s_artifact_norm_din4108_checks::{bb_2, part_2, part_3, part_4, part_6, part_7, part_10};

fn loc(en: impl Into<String>, de: impl Into<String>) -> semio_s_plugin_norm_compliance::LocalizedCopy {
    semio_s_plugin_norm_compliance::LocalizedCopy::new(en, de)
}

/// 🆔️ Fails every id that several rows of one list share; `list` names the list, and what it belongs to, as the editor does.
fn push_duplicate_ids(report: &mut CheckReport, table: &str, list: (&str, &str), ids: &[String], path_for: &dyn Fn(&str) -> String) {
    let mut counts = std::collections::BTreeMap::<String, usize>::new();
    for id in ids {
        *counts.entry(id.clone()).or_insert(0) += 1;
    }
    for (id, count) in counts {
        if count < 2 {
            continue;
        }
        let path = path_for(&id);
        let subject = semio_s_plugin_norm_compliance::SubjectRef::new(id.clone(), &path, loc(format!("Duplicate id: {}", list.0), format!("Doppelte Id: {}", list.1)));
        let options: Vec<String> = ids.iter().filter(|x| x.as_str() != id).cloned().collect();
        let mut builder = semio_s_plugin_norm_compliance::CheckResult::assess(
            format!("din4108.integrity.duplicate.{table}.{id}"),
            "DIN 4108 integrity",
            semio_s_plugin_norm_compliance::ClauseId::new("DIN 4108", "", ""),
            subject.clone(),
            loc(format!("Unique ids: {}", list.0), format!("Eindeutige Ids: {}", list.1)),
        )
        .annex(semio_s_plugin_norm_compliance::AnnexChoice::De)
        .explanation(loc(
            format!("{}: the id '{id}' appears {count} times. Each entry needs an id of its own.", list.0),
            format!("{}: Die Id '{id}' kommt {count}-mal vor. Jeder Eintrag braucht eine eigene Id.", list.1),
        ))
        .status(semio_s_plugin_norm_compliance::CheckStatus::Fail);
        builder = builder.remedy(semio_s_plugin_norm_compliance::Remedy::one_of(
            subject,
            if options.is_empty() { vec![format!("{id}-unique")] } else { options },
            loc(
                format!("Rename the duplicated '{id}' entry to a free id."),
                format!("Den doppelten '{id}'-Eintrag auf eine freie Id umbenennen."),
            ),
        ));
        report.push(builder.build());
    }
}

/// 🔗️ Fails a field whose stored value `current` is no entry of its list; `label` names the field and its owner, `missing` ends the sentence that says so.
fn push_dangling_ref(report: &mut CheckReport, check_id: String, path: String, subject_id: &str, label: (String, String), current: &str, missing: (&str, &str), options: Vec<String>) {
    let (label_en, label_de) = label;
    let subject = semio_s_plugin_norm_compliance::SubjectRef::new(subject_id, &path, loc(label_en.clone(), label_de.clone()));
    let opts = if options.is_empty() { vec![format!("{current}-fix")] } else { options };
    report.push(
        semio_s_plugin_norm_compliance::CheckResult::assess(
            check_id,
            "DIN 4108 integrity",
            semio_s_plugin_norm_compliance::ClauseId::new("DIN 4108", "", ""),
            subject.clone(),
            loc(format!("Broken link: {label_en}"), format!("Verweis ins Leere: {label_de}")),
        )
        .annex(semio_s_plugin_norm_compliance::AnnexChoice::De)
        .explanation(loc(
            format!("{label_en}: '{current}' {}", missing.0),
            format!("{label_de}: '{current}' {}", missing.1),
        ))
        .status(semio_s_plugin_norm_compliance::CheckStatus::Fail)
        .remedy(semio_s_plugin_norm_compliance::Remedy::one_of(
            subject,
            opts,
            loc(
                format!("{label_en}: choose one of the existing entries."),
                format!("{label_de}: einen der vorhandenen Einträge wählen."),
            ),
        ))
        .build(),
    );
}

/// 🔗 Referential integrity + unique entity ids before clause checks (CORRECTION 14:42).
fn push_referential_integrity(report: &mut CheckReport, document: &Din4108Snapshot) {
    let zone_ids: Vec<String> = document.zones.iter().map(|z| z.id.clone()).collect();
    let zone_set: std::collections::BTreeSet<&str> = zone_ids.iter().map(String::as_str).collect();
    let catalogue = part_4::design_lambda_material_ids();
    let catalogue_set: std::collections::BTreeSet<&str> = catalogue.iter().map(String::as_str).collect();

    push_duplicate_ids(report, "zones", ("Thermal zones", "Thermische Zonen"), &zone_ids, &|id| format!("zones[id={id}].id"));
    push_duplicate_ids(report, "elements", ("Envelope elements", "Hüllflächen"), &document.elements.iter().map(|e| e.id.clone()).collect::<Vec<_>>(), &|id| format!("elements[id={id}].id"));
    push_duplicate_ids(report, "thermalBridges", ("Thermal bridges", "Wärmebrücken"), &document.thermal_bridges.iter().map(|b| b.id.clone()).collect::<Vec<_>>(), &|id| format!("thermalBridges[id={id}].id"));
    push_duplicate_ids(report, "cases", ("Design cases", "Nachweisfälle"), &document.cases.iter().map(|case| case.id.clone()).collect::<Vec<_>>(), &|id| format!("cases[id={id}].id"));

    for zone in &document.zones {
        push_duplicate_ids(
            report,
            "windows",
            (&format!("Windows of zone '{}'", zone.id), &format!("Fenster der Zone '{}'", zone.id)),
            &zone.windows.iter().map(|w| w.id.clone()).collect::<Vec<_>>(),
            &|id| format!("zones[id={}].windows[id={id}].id", zone.id),
        );
    }
    for element in &document.elements {
        push_duplicate_ids(
            report,
            "layers",
            (&format!("Layers of element '{}'", element.id), &format!("Schichten des Bauteils '{}'", element.id)),
            &element.layers.iter().map(|l| l.id.clone()).collect::<Vec<_>>(),
            &|id| format!("elements[id={}].layers[id={id}].id", element.id),
        );
        for layer in &element.layers {
            push_duplicate_ids(
                report,
                "segments",
                (&format!("Inhomogeneous segments of layer '{}'", layer.id), &format!("Inhomogene Abschnitte der Schicht '{}'", layer.id)),
                &layer.segments.iter().map(|s| s.id.clone()).collect::<Vec<_>>(),
                &|id| format!("elements[id={}].layers[id={}].segments[id={id}].id", element.id, layer.id),
            );
        }
    }

    for element in &document.elements {
        if !zone_set.contains(element.zone_id.as_str()) {
            push_dangling_ref(
                report,
                format!("din4108.integrity.elements.{}.zoneId", element.id),
                format!("elements[id={}].zoneId", element.id),
                &element.id,
                (format!("Zone id of element '{}'", element.id), format!("Zonen-Id des Bauteils '{}'", element.id)),
                &element.zone_id,
                ("is none of the recorded thermal zones.", "ist keine der erfassten thermischen Zonen."),
                zone_ids.clone(),
            );
        }
        for layer in &element.layers {
            if !layer.material_id.is_empty() && !catalogue_set.contains(layer.material_id.as_str()) {
                push_dangling_ref(
                    report,
                    format!("din4108.integrity.layers.{}.{}.materialId", element.id, layer.id),
                    format!("elements[id={}].layers[id={}].materialId", element.id, layer.id),
                    &layer.id,
                    (format!("Material of layer '{}'", layer.id), format!("Baustoff der Schicht '{}'", layer.id)),
                    &layer.material_id,
                    ("is not in the list of materials.", "steht nicht in der Liste der Baustoffe."),
                    catalogue.clone(),
                );
            }
            for seg in &layer.segments {
                if !seg.material_id.is_empty() && !catalogue_set.contains(seg.material_id.as_str()) {
                    push_dangling_ref(
                        report,
                        format!("din4108.integrity.segments.{}.{}.{}.materialId", element.id, layer.id, seg.id),
                        format!("elements[id={}].layers[id={}].segments[id={}].materialId", element.id, layer.id, seg.id),
                        &seg.id,
                        (format!("Material of segment '{}'", seg.id), format!("Baustoff des Abschnitts '{}'", seg.id)),
                        &seg.material_id,
                        ("is not in the list of materials.", "steht nicht in der Liste der Baustoffe."),
                        catalogue.clone(),
                    );
                }
            }
        }
    }
}

/// 🏠️ The empty-zone verdict shared by scoped and unit evaluation.
fn evaluate_zones_none(document: &Din4108Snapshot) -> Option<semio_s_plugin_norm_compliance::CheckResult> {
    if !document.zones.is_empty() {
        return None;
    }
    Some(
        semio_s_plugin_norm_compliance::CheckResult::assess(
            "din4108-2.summer.none",
            "DIN 4108-2",
            semio_s_plugin_norm_compliance::ClauseId::new("DIN 4108-2", "§8", "8.3"),
            semio_s_plugin_norm_compliance::SubjectRef::whole(semio_s_plugin_norm_compliance::LocalizedCopy::new("Building", "Gebäude")),
            semio_s_plugin_norm_compliance::LocalizedCopy::new("Summer heat protection S_vorh", "Sommerlicher Wärmeschutz S_vorh"),
        )
        .status(semio_s_plugin_norm_compliance::CheckStatus::Fail)
        .explanation(semio_s_plugin_norm_compliance::LocalizedCopy::new(
            "No thermal zones defined — summer heat protection cannot be demonstrated.",
            "Keine thermischen Zonen definiert — sommerlicher Wärmeschutz ist nicht nachweisbar.",
        ))
        .remedy({
            let mut remedy = semio_s_plugin_norm_compliance::Remedy::at_least(
                semio_s_plugin_norm_compliance::SubjectRef::new(
                    "",
                    "zones",
                    semio_s_plugin_norm_compliance::LocalizedCopy::new("Thermal zones", "Thermische Zonen"),
                ),
                semio_s_plugin_norm_compliance::Quantity::new(semio_s_plugin_norm_compliance::QuantityKind::Dimensionless, 0.0),
                semio_s_plugin_norm_compliance::Quantity::new(semio_s_plugin_norm_compliance::QuantityKind::Dimensionless, 1.0),
                semio_s_plugin_norm_compliance::LocalizedCopy::new(
                    "Insert at least one thermal zone.",
                    "Mindestens eine thermische Zone einfügen.",
                ),
            );
            remedy.applicable = false;
            remedy
        })
        .annex(semio_s_plugin_norm_compliance::AnnexChoice::De)
        .build()
    )
}

/// 📋️ Evaluate the complete DIN 4108 envelope subject: the ordered concatenation of every scope of [`evaluate_scoped`].
pub fn evaluate(document: &Din4108Snapshot) -> CheckReport {
    evaluate_scoped(document, Scope::All)
}

/// 🎯️ The evaluation restricted to `scope`: the part `integrity`, one zone, element, bridge or pressure-test row, or one of the verdict parts `zones-none`, `elements-none`, `airtightness`, `equivalence`.
pub fn evaluate_scoped(document: &Din4108Snapshot, scope: Scope<'_>) -> CheckReport {
    let mut report = CheckReport::default();
    if scope.part("integrity") {
        push_referential_integrity(&mut report, document);
    }

    for (_, zone) in document.zones.iter().enumerate().filter(|(i, _)| scope.admits("zones", *i)) {
        report.push(part_2::check_summer_heat(zone, document.climate_zone, &document.elements, &document.usage));
        report.push(part_2::check_zone_transmission_loss(zone, &document.elements, &document.usage, document.t_int_c));
    }
    if scope.part("zones-none") {
        if let Some(check) = evaluate_zones_none(document) {
            report.push(check);
        }
    }

    for (_, element) in document.elements.iter().enumerate().filter(|(i, _)| scope.admits("elements", *i)) {
        report.push(part_2::check_minimum_r(element, &document.usage, document.t_int_c));
        report.push(part_2::check_surface_mass(element));
        report.push(part_2::check_f_rsi(element, document.t_int_c, document.rh_int));
        let basis = part_3::catalogue::period_basis(document.cases.iter().map(semio_s_plugin_norm_compliance::design_case::DesignCase::from), &element.id);
        for check in part_3::check_period_balance(element, &document.usage, basis) {
            report.push(check);
        }
        report.push(part_6::check_u_value(element, &document.usage, document.t_int_c));
        report.push(part_6::check_u_prime(element, &document.thermal_bridges, &document.elements, &document.usage, document.t_int_c));
        for li in 0..element.layers.len() {
            report.push(part_4::check_design_lambda(element, li));
            report.push(part_10::check_application(element, li));
            for si in 0..element.layers[li].segments.len() {
                report.push(part_4::check_segment_design_lambda(element, li, si));
            }
        }
    }
    if document.elements.is_empty() && scope.part("elements-none") {
        report.push(
            semio_s_plugin_norm_compliance::CheckResult::assess(
                "din4108-2.table3.none",
                "DIN 4108-2",
                semio_s_plugin_norm_compliance::ClauseId::new("DIN 4108-2", "Table 3", "R_min"),
                semio_s_plugin_norm_compliance::SubjectRef::whole(semio_s_plugin_norm_compliance::LocalizedCopy::new("Building", "Gebäude")),
                semio_s_plugin_norm_compliance::LocalizedCopy::new("Minimum thermal resistance (Table 3)", "Mindestwärmedurchlasswiderstand (Tabelle 3)"),
            )
            .status(semio_s_plugin_norm_compliance::CheckStatus::Fail)
            .explanation(semio_s_plugin_norm_compliance::LocalizedCopy::new(
                "No envelope elements defined — Table 3 minimum R cannot be demonstrated.",
                "Keine Hüllflächenbauteile definiert — Mindest-R nach Tabelle 3 ist nicht nachweisbar.",
            ))
            .remedy({
                let mut remedy = semio_s_plugin_norm_compliance::Remedy::at_least(
                    semio_s_plugin_norm_compliance::SubjectRef::new(
                        "",
                        "elements",
                        semio_s_plugin_norm_compliance::LocalizedCopy::new("Envelope elements", "Hüllflächen"),
                    ),
                    semio_s_plugin_norm_compliance::Quantity::new(semio_s_plugin_norm_compliance::QuantityKind::Dimensionless, 0.0),
                    semio_s_plugin_norm_compliance::Quantity::new(semio_s_plugin_norm_compliance::QuantityKind::Dimensionless, 1.0),
                    semio_s_plugin_norm_compliance::LocalizedCopy::new(
                        "Insert at least one opaque envelope element.",
                        "Mindestens ein opakes Hüllflächenbauteil einfügen.",
                    ),
                );
                remedy.applicable = false;
                remedy
            })
            .annex(semio_s_plugin_norm_compliance::AnnexChoice::De)
            .build(),
        );
    }

    if scope.part("airtightness") {
        report.push(part_7::check_airtightness(document.airtightness_n50, document.has_mechanical_ventilation, part_7::pressure_test::judged_by_envelope_area(&document.cases)));
    }
    for (_, bridge) in document.thermal_bridges.iter().enumerate().filter(|(i, _)| scope.admits("thermalBridges", *i)) {
        report.push(bb_2::check_bridge_category(bridge));
    }
    for (_, row) in document.cases.iter().enumerate().filter(|(index, _)| scope.admits("cases", *index)) {
        use semio_s_plugin_norm_compliance::design_case::{DesignCase, evaluate_case};
        use semio_s_artifact_norm_din4108_checks::design_cases::Din4108Cases;
        let mut case = DesignCase::from(row);
        if case.entry_id == part_3::catalogue::DRYING_RESERVE_ENTRY {
            let linked = case.values.texts.get("reserve_element").is_some_and(|id| document.elements.iter().filter(|element| &element.id == id).count() == 1);
            if !linked {
                case.values.texts.remove("reserve_basis");
            }
        }
        for check in evaluate_case::<Din4108Cases>(&case, semio_s_plugin_norm_compliance::AnnexChoice::De) {
            report.push(check);
        }
    }

    if scope.part("equivalence") {
        report.push(bb_2::check_equivalence(&document.thermal_bridges, &document.elements, document.bb2_details_conform));
    }
    report
}
//#endregion 🔖️ComplianceReport

//#region 🧪️ComplianceReportTests
#[cfg(test)]
#[path = "🧪️tests/🔬️compliance-report/🦀️.rs"]
mod compliance_report_tests;
#[cfg(test)]
#[path = "🧪️tests/🚫️input-gaps/🦀️.rs"]
mod input_gap_tests;
#[cfg(test)]
#[path = "🧪️tests/🌉️bridge-remedies/🦀️.rs"]
mod bridge_remedy_tests;
#[cfg(test)]
#[path = "🧪️tests/🔗️linked-cases/🦀️.rs"]
mod linked_case_tests;
#[cfg(test)]
#[path = "🧪️tests/🔪️layer-sections/🦀️.rs"]
mod layer_section_tests;
//#endregion 🧪️ComplianceReportTests

//#region 🔁️Re-exports
pub use crate::outline::Din4108Outline;
//#endregion 🔁️Re-exports

//#region 🪢️Mounts
#[path = "🧾outline/🦀️.rs"]
pub mod outline;
#[path = "🧮️units/🦀️.rs"]
pub mod units;
pub use units::Din4108Units;
//#endregion 🪢️Mounts

//#region 🛰️LiveEvaluation
semio_s_plugin_norm_compliance::live_report!(pub mod live(Din4108Snapshot) = crate::units::Din4108Units);
//#endregion 🛰️LiveEvaluation
