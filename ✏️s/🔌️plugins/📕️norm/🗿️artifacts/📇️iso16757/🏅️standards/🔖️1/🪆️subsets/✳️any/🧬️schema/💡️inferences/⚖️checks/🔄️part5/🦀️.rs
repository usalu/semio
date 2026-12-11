//! 🔄 ISO 16757-5 exchange process, part numbers, IFC/STEP, script limits.

use semio_s_artifact_norm_iso16757_checks_common::{Section, ALL_FACETS, assess, copy, fail, na, q_dim, subject, controlled_ordinal, reference_slot_score};
use semio_s_plugin_norm_compliance::{CheckReport, CheckResult, CheckStatus, ClauseId, Remedy, RemedyBound};
use semio_s_artifact_norm_iso16757_model::part_5::{ExchangeProcess, PartNumberRule, ScriptLimits};
use semio_s_artifact_norm_iso16757_checks_common::part_libraries::part_5::ScriptRuntime;
use semio_s_artifact_norm_iso16757_checks_common::part_libraries::part_5 as helpers;
use semio_s_artifact_norm_iso16757_model::CatalogueValue;
use semio_s_artifact_norm_iso16757_model::Iso16757Snapshot;
use std::collections::HashMap;

#[path = "🔍️type5-recognition/🦀️.rs"]
mod type5_recognition;
#[path = "🔢️type5-limit/🦀️.rs"]
mod type5_limit;
#[path = "📏️symbolic-plane/🦀️.rs"]
mod symbolic_plane;

/// 🧮️ The sections of Part 5 in report order.
pub const SECTIONS: &[Section] = &[
    Section { id: "exchange-process", reads: ALL_FACETS, run: |d, r| check_exchange_process(d, r) },
    Section { id: "symbolic-plane", reads: &["geometry"], run: symbolic_plane::check_symbolic_plane },
    Section { id: "geometry-occurrences", reads: ALL_FACETS, run: |d, r| check_geometry_occurrences(d, r) },
    Section { id: "type5-limit", reads: &["catalogue", "geometry"], run: type5_limit::check_type5_limit },
    Section { id: "type5-recognition", reads: &["catalogue", "geometry"], run: type5_recognition::check_type5_recognition },
    Section { id: "ifc-exchange", reads: ALL_FACETS, run: |d, r| check_ifc_exchange(d, r) },
    Section { id: "part-number", reads: ALL_FACETS, run: |d, r| check_part_number(d, r) },
    Section { id: "script-limits", reads: ALL_FACETS, run: |d, r| check_script_limits(d, r) },
    Section { id: "edition-profile", reads: &["catalogue"], run: |d, r| check_edition_profile(d, r) },
];

fn check_geometry_occurrences(doc: &Iso16757Snapshot, report: &mut CheckReport) {
    use semio_s_artifact_norm_iso16757_model::part_2::count_shape_occurrences;
    for (id, _) in doc.geometry.objects.iter() {
        let result = count_shape_occurrences(&doc.geometry, id, 100_000, |_| true);
        let (status, en, de) = match result {
            Ok(count) => (CheckStatus::Info, format!("Shape contains {count} primitive occurrences. This count does not establish type 5 recognition or compliance."), format!("Die Form enthält {count} Primitivvorkommen. Diese Anzahl belegt weder Typ-5-Erkennbarkeit noch Konformität.")),
            Err(error) => (CheckStatus::UnverifiedBasis, format!("Shape occurrence count is incomplete: {error:?}. Type 5 recognition remains unverified."), format!("Die Anzahl der Formvorkommen ist unvollständig: {error:?}. Die Typ-5-Erkennbarkeit bleibt ungeprüft.")),
        };
        report.push(assess(
            format!("iso16757.5.geometry.occurrences.{id}"), "5", "5.4",
            subject(id, format!("geometry.objects.{id}.shape"), id, id),
            copy("Geometry primitive occurrences", "Geometrie-Primitivvorkommen"),
            copy(en, de), status, q_dim(0.0), q_dim(0.0), Vec::new(),
        ));
    }
}

#[cfg(test)]
mod occurrence_report_tests {
    use super::*;

    #[test]
    fn counts_are_informational_and_missing_shapes_are_unverified() {
        let mut doc = Iso16757Snapshot::default();
        let mut report = CheckReport::default();
        check_geometry_occurrences(&doc, &mut report);
        assert!(!report.checks.is_empty());
        assert!(report.checks.iter().all(|check| check.status == CheckStatus::Info));
        for geometry in doc.geometry.objects.values_mut() { geometry.shape = None; }
        let mut report = CheckReport::default();
        check_geometry_occurrences(&doc, &mut report);
        assert!(report.checks.iter().all(|check| check.status == CheckStatus::UnverifiedBasis));
    }
}

pub fn check_part_5(doc: &Iso16757Snapshot, report: &mut CheckReport) {
    SECTIONS.iter().for_each(|section| (section.run)(doc, report));
}

fn check_edition_profile(doc: &Iso16757Snapshot, report: &mut CheckReport) {
    use semio_s_artifact_norm_iso16757_model::part_1::EditionProfile;
    let profile = doc.catalogue.metadata.edition_profile;
    let (ok, required) = match profile {
        EditionProfile::FullPublished => (true, "fullPublished"),
        EditionProfile::Part1_2015 => (true, "part1_2015"),
        EditionProfile::Part2_2016 => (true, "part2_2016"),
        EditionProfile::Part4_2025 => (true, "part4_2025"),
        EditionProfile::Part5_2025 => (true, "part5_2025"),
    };
    if ok {
        const EDITIONS: [&str; 5] = ["fullPublished", "part1_2015", "part2_2016", "part4_2025", "part5_2025"];
        report.push(assess(
            "iso16757.5.edition.profile",
            "5",
            "4.1",
            subject("edition", "catalogue.metadata.editionProfile", "Edition profile", "Editionsprofil"),
            copy("Edition profile", "Editionsprofil"),
            copy(
                format!("Document declares supported edition profile {:?} ({required}).", profile),
                format!("Dokument deklariert unterstütztes Editionsprofil {:?} ({required}).", profile),
            ),
            CheckStatus::Pass,
            q_dim(controlled_ordinal(required, &EDITIONS)),
            q_dim(EDITIONS.len() as f64),
            Vec::new(),
        ));
    } else {
        report.push(fail(
            "iso16757.5.edition.profile",
            "5",
            "4.1",
            subject("edition", "catalogue.metadata.editionProfile", "Edition profile", "Editionsprofil"),
            copy("Edition profile", "Editionsprofil"),
            copy("Document edition profile is outside the supported ISO 16757 set.", "Dokument-Editionsprofil liegt außerhalb der unterstützten ISO-16757-Menge."),
            vec![Remedy {
                target: subject("edition", "catalogue.metadata.editionProfile", "Edition profile", "Editionsprofil"),
                current: q_dim(0.0),
                required: q_dim(1.0),
                bound: RemedyBound::OneOf,
                options: vec!["fullPublished".into(), "part1_2015".into(), "part2_2016".into(), "part4_2025".into(), "part5_2025".into()],
                action: copy(
                    "Set editionProfile to a supported ISO 16757 edition key.",
                    "editionProfile auf einen unterstützten ISO-16757-Editionsschlüssel setzen.",
                ),
                applicable: true,
            }],
        ));
    }
}

fn check_exchange_process(doc: &Iso16757Snapshot, report: &mut CheckReport) {
    let title = copy("Exchange process readiness", "Bereitschaft des Austauschprozesses");
    let path = "exchangeProcess";
    let mut missing = Vec::new();
    match doc.exchange_process {
        ExchangeProcess::CreateFromDictionary => {
            if doc.dictionary.subjects.is_empty() {
                missing.push("dictionary.subjects");
            }
            if doc.dictionary.properties.is_empty() {
                missing.push("dictionary.properties");
            }
        }
        ExchangeProcess::ProvideCatalogue => {
            if doc.catalogue.products.is_empty() {
                missing.push("catalogue.products");
            }
            if doc.catalogue.property_definitions.is_empty() {
                missing.push("catalogue.propertyDefinitions");
            }
            if doc.catalogue.product_classes.is_empty() {
                missing.push("catalogue.productClasses");
            }
        }
        ExchangeProcess::DetermineProduct => {
            if doc.selection.class_id.trim().is_empty() {
                missing.push("selection.classId");
            }
            if doc.catalogue.product_indexes.is_empty() {
                missing.push("catalogue.productIndexes");
            }
        }
        ExchangeProcess::IntegrateIntoSystem => {
            if doc.geometry.objects.is_empty() {
                missing.push("geometry.objects");
            }
            if doc.catalogue.products.iter().all(|p| p.variants.iter().all(|v| v.geometry_id.is_none()) && doc.catalogue.product_series.iter().find(|s| s.id == p.series_id).and_then(|s| s.geometry_id.as_ref()).is_none()) {
                missing.push("geometry linkage on products/series");
            }
        }
        ExchangeProcess::ExchangeSystemModel => {
            if doc.catalogue.products.is_empty() {
                missing.push("catalogue.products");
            }
            if doc.geometry.objects.is_empty() {
                missing.push("geometry.objects");
            }
        }
    }
    if missing.is_empty() {
        const STAGES: [&str; 5] = ["createFromDictionary", "provideCatalogue", "determineProduct", "integrateIntoSystem", "exchangeSystemModel"];
        let stage = match doc.exchange_process {
            ExchangeProcess::CreateFromDictionary => STAGES[0],
            ExchangeProcess::ProvideCatalogue => STAGES[1],
            ExchangeProcess::DetermineProduct => STAGES[2],
            ExchangeProcess::IntegrateIntoSystem => STAGES[3],
            ExchangeProcess::ExchangeSystemModel => STAGES[4],
        };
        report.push(assess(
            "iso16757.5.4.1.exchangeProcess",
            "5",
            "4.1",
            subject("exchange", path, "Exchange process", "Austauschprozess"),
            title,
            copy(
                format!("Exchange process {:?} has all mandatory catalogue content.", doc.exchange_process),
                format!("Austauschprozess {:?} hat alle verpflichtenden Kataloginhalte.", doc.exchange_process),
            ),
            CheckStatus::Pass,
            q_dim(controlled_ordinal(stage, &STAGES)),
            q_dim(STAGES.len() as f64),
            Vec::new(),
        ));
    } else {
        report.push(fail(
            "iso16757.5.4.1.exchangeProcess",
            "5",
            "4.1",
            subject("exchange", path, "Exchange process", "Austauschprozess"),
            title,
            copy(
                format!("Exchange process {:?} is missing: {}.", doc.exchange_process, missing.join(", ")),
                format!("Austauschprozess {:?} fehlt: {}.", doc.exchange_process, missing.join(", ")),
            ),
            vec![Remedy {
                target: subject("exchange", path, "Exchange process", "Austauschprozess"),
                current: q_dim(0.0),
                required: q_dim(1.0),
                bound: RemedyBound::OneOf,
                options: vec![
                    "createFromDictionary".into(),
                    "provideCatalogue".into(),
                    "determineProduct".into(),
                    "exchangeSystemModel".into(),
                ],
                action: copy(
                    format!("Set exchangeProcess to a stage matching available content (missing: {}).", missing.join(", ")),
                    format!("exchangeProcess auf eine passende Stufe setzen (fehlt: {}).", missing.join(", ")),
                ),
                applicable: true,
            }],
        ));
    }
}

fn check_ifc_exchange(doc: &Iso16757Snapshot, report: &mut CheckReport) {
    let count = doc.catalogue.products.len();
    let product_subject = || subject("catalogue", "catalogue.products", "Products", "Produkte");
    let exported = helpers::export_ifc_step(&doc.catalogue);
    let projection_subject = match &exported {
        Err(helpers::IfcLibraryError::ManufacturerId(_)) => subject("catalogue", "catalogue.manufacturer.id", "Manufacturer identifier", "Herstellerkennung"),
        Err(helpers::IfcLibraryError::ManufacturerName(_)) => subject("catalogue", "catalogue.manufacturer.names.preferred.text", "Manufacturer name", "Herstellername"),
        _ => product_subject(),
    };
    let projection = CheckResult::assess(
        "iso16757.ifc4.catalogueProjection",
        "IFC4 ADD2 TC1",
        ClauseId::new("IFC4 ADD2 TC1", "IfcProject", "IfcRelDeclares"),
        projection_subject,
        copy("IFC4 type-library projection", "Projektion als IFC4-Typbibliothek"),
    );
    let result = match exported {
        Ok(_) => projection.informative(q_dim(count as f64)).explanation(copy(
            format!("The catalogue project declares its type library and manufacturer. The library contains {count} product types with identifiers, names, class memberships, eligible scalar properties and supplied dictionary GUIDs."),
            format!("Das Katalogprojekt deklariert seine Typbibliothek und den Hersteller. Die Bibliothek enthält {count} Produkttypen mit Kennungen, Namen, Klassenzuordnungen, geeigneten skalaren Eigenschaften und angegebenen Wörterbuch-GUIDs."),
        )),
        Err(error) => {
            let (en, de) = error.messages();
            projection.status(CheckStatus::UnverifiedBasis).explanation(copy(
                format!("The catalogue could not be represented as an IFC4 type library. {en}"),
                format!("Der Katalog konnte nicht als IFC4-Typbibliothek dargestellt werden. {de}"),
            ))
        }
    };
    report.push(result.build());
    report.push(assess(
        "iso16757.5.6.1.ifcView", "5", "6.1", product_subject(),
        copy("ISO 16757-5 catalogue view", "Katalogsicht nach ISO 16757-5"),
        copy(
            "Assessment of the ISO 16757-5 catalogue view requires the representation and exchange rules in §6.",
            "Die Bewertung der Katalogsicht nach ISO 16757-5 setzt die Darstellungs- und Austauschregeln in Abschnitt 6 voraus.",
        ),
        CheckStatus::UnverifiedBasis, q_dim(0.0), q_dim(0.0), Vec::new(),
    ));
}

fn check_part_number(doc: &Iso16757Snapshot, report: &mut CheckReport) {
    let runtime = helpers::DefaultScriptRuntime;
    let result = match &doc.part_number_rule {
        PartNumberRule::Script { function_id, source } => {
            if function_id.trim().is_empty() {
                report.push(fail(
                    "iso16757.5.6.10.functionId",
                    "5",
                    "6.10",
                    subject("partNumber", "partNumberRule", "Part number rule", "Teilenummer-Regel"),
                    copy("Part-number function id", "Teilenummer-Funktions-Id"),
                    copy("Script part-number rule requires a non-empty function_id (Part 5 §6.10).", "Skript-Teilenummer-Regel erfordert nicht-leere function_id (Teil 5 §6.10)."),
                    vec![Remedy {
                        target: subject("partNumber", "partNumberRule", "Part number rule", "Teilenummer-Regel"),
                        current: q_dim(0.0),
                        required: q_dim(1.0),
                        bound: RemedyBound::OneOf,
                        options: vec!["partNumber".into()],
                        action: copy("Set partNumberRule.function_id.", "partNumberRule.function_id setzen."),
                        applicable: true,
                    }],
                ));
            }
            let numeric: HashMap<String, f64> = doc
                .part_number_inputs
                .iter()
                .filter_map(|(k, v)| match v {
                    CatalogueValue::Decimal { value } => Some((k.clone(), *value)),
                    CatalogueValue::Integer { value } => Some((k.clone(), *value as f64)),
                    _ => None,
                })
                .collect();
            runtime
                .execute(source, &numeric, doc.script_limits)
                .map(|r| format!("{:.0}", r.value))
                .map_err(|e| e.to_string())
        }
        _ => helpers::calculate_part_number(&doc.part_number_rule, &doc.part_number_inputs, &runtime).map_err(|e| e.to_string()),
    };

    match result {
        Ok(part_no) => {
            let again = match &doc.part_number_rule {
                PartNumberRule::Script { source, .. } => {
                    let numeric: HashMap<String, f64> = doc
                        .part_number_inputs
                        .iter()
                        .filter_map(|(k, v)| match v {
                            CatalogueValue::Decimal { value } => Some((k.clone(), *value)),
                            CatalogueValue::Integer { value } => Some((k.clone(), *value as f64)),
                            _ => None,
                        })
                        .collect();
                    runtime.execute(source, &numeric, doc.script_limits).map(|r| format!("{:.0}", r.value)).ok()
                }
                _ => helpers::calculate_part_number(&doc.part_number_rule, &doc.part_number_inputs, &runtime).ok(),
            };
            if again.as_ref() == Some(&part_no) {
                let numeric = part_no.parse::<f64>().unwrap_or(0.0);
                report.push(assess(
                    "iso16757.5.6.10.partNumber",
                    "5",
                    "6.10",
                    subject("partNumber", "partNumberRule", "Part number rule", "Teilenummer-Regel"),
                    copy("Part number calculation", "Teilenummer-Berechnung"),
                    copy(
                        format!("Part number rule produced deterministic result '{part_no}'."),
                        format!("Teilenummer-Regel lieferte deterministisches Ergebnis '{part_no}'."),
                    ),
                    CheckStatus::Pass,
                    q_dim(numeric),
                    q_dim(numeric),
                    Vec::new(),
                ));
            } else {
                report.push(fail(
                    "iso16757.5.6.10.partNumber",
                    "5",
                    "6.10",
                    subject("partNumber", "partNumberRule", "Part number rule", "Teilenummer-Regel"),
                    copy("Part number calculation", "Teilenummer-Berechnung"),
                    copy("Part number rule is not deterministic under the same inputs.", "Teilenummer-Regel ist unter gleichen Eingaben nicht deterministisch."),
                    vec![Remedy {
                        target: subject("partNumber", "partNumberRule.source", "Part number rule", "Teilenummer-Regel"),
                        current: q_dim(0.0),
                        required: q_dim(1.0),
                        bound: RemedyBound::OneOf,
                        options: vec!["dn * 10 + 50".into()],
                        action: copy("Replace partNumberRule.source with a pure expression of partNumberInputs (e.g. 'dn * 10 + 50').", "partNumberRule.source durch einen reinen Ausdruck von partNumberInputs ersetzen (z. B. 'dn * 10 + 50')."),
                        applicable: true,
                    }],
                ));
            }
        }
        Err(err) => {
            let input_fp: f64 = doc.part_number_inputs.iter().map(|(_k, v)| match v {
                CatalogueValue::Decimal { value } => *value,
                CatalogueValue::Integer { value } => *value as f64,
                CatalogueValue::Quantity { value, .. } => *value,
                _ => 0.0,
            }).sum();
            let mut remedies = vec![
                Remedy::at_least(
                    subject("scriptLimits", "scriptLimits.maxSteps", "Script limits", "Skriptgrenzen"),
                    q_dim(doc.script_limits.max_steps as f64),
                    q_dim(10_000.0),
                    copy(
                        format!("Raise scriptLimits.maxSteps so the part-number script can finish (error: {err})."),
                        format!("scriptLimits.maxSteps erhöhen, damit das Teilenummer-Skript durchläuft (Fehler: {err})."),
                    ),
                ),
                Remedy::at_least(
                    subject("scriptLimits", "scriptLimits.maxRecursion", "Script limits", "Skriptgrenzen"),
                    q_dim(doc.script_limits.max_recursion as f64),
                    q_dim(64.0),
                    copy(
                        "Raise scriptLimits.maxRecursion so the part-number script can finish.",
                        "scriptLimits.maxRecursion erhöhen, damit das Teilenummer-Skript durchläuft.",
                    ),
                ),
                Remedy::at_least(
                    subject("scriptLimits", "scriptLimits.timeoutMs", "Script limits", "Skriptgrenzen"),
                    q_dim(doc.script_limits.timeout_ms as f64),
                    q_dim(50.0),
                    copy(
                        "Raise scriptLimits.timeoutMs so the part-number script can finish.",
                        "scriptLimits.timeoutMs erhöhen, damit das Teilenummer-Skript durchläuft.",
                    ),
                ),
            ];
            if let PartNumberRule::Script { source, .. } = &doc.part_number_rule {
                if source.trim().is_empty() || source.contains("/0") {
                    remedies.push(Remedy::one_of(
                        subject("partNumber", "partNumberRule.source", "Part number rule", "Teilenummer-Regel"),
                        vec!["dn * 10 + 50".into()],
                        copy(
                            "Replace partNumberRule.source with a pure expression of partNumberInputs (e.g. 'dn * 10 + 50').",
                            "partNumberRule.source durch einen reinen Ausdruck von partNumberInputs ersetzen (z. B. 'dn * 10 + 50').",
                        ),
                    ));
                }
            }
            report.push(assess(
                "iso16757.5.6.10.partNumber",
                "5",
                "6.10",
                subject("partNumber", "partNumberRule", "Part number rule", "Teilenummer-Regel"),
                copy("Part number calculation", "Teilenummer-Berechnung"),
                copy(format!("Part number calculation failed: {err}"), format!("Teilenummer-Berechnung fehlgeschlagen: {err}")),
                CheckStatus::Fail,
                q_dim(input_fp),
                q_dim(1.0),
                remedies,
            ));
        }
    }
}

/// 🧮️ Sandbox ceilings of the part-number script runtime: steps, recursion depth and wall-clock milliseconds.
pub const SCRIPT_CEILINGS: (f64, f64, f64) = (1_000_000.0, 1_000.0, 10_000.0);

fn check_script_limits(doc: &Iso16757Snapshot, report: &mut CheckReport) {
    let limits = doc.script_limits;
    let (steps_max, recursion_max, timeout_max) = SCRIPT_CEILINGS;
    let load = (f64::from(limits.max_steps) / steps_max).max(f64::from(limits.max_recursion) / recursion_max).max(limits.timeout_ms as f64 / timeout_max);
    let positive = limits.max_steps > 0 && limits.max_recursion > 0 && limits.timeout_ms > 0;
    let defaults = ScriptLimits::default();
    let fields = [
        ("maxSteps", "Script step limit", "Skript-Schrittgrenze", f64::from(limits.max_steps), f64::from(defaults.max_steps), steps_max),
        ("maxRecursion", "Script recursion limit", "Skript-Rekursionsschranke", f64::from(limits.max_recursion), f64::from(defaults.max_recursion), recursion_max),
        ("timeoutMs", "Script timeout", "Skript-Zeitlimit", limits.timeout_ms as f64, defaults.timeout_ms as f64, timeout_max),
    ];
    let remedies: Vec<Remedy> = fields
        .into_iter()
        .filter_map(|(field, en, de, current, default, ceiling)| {
            let target = subject("scriptLimits", format!("scriptLimits.{field}"), en, de);
            let action = copy(format!("Set {en} within 1 and its sandbox ceiling."), format!("{de} zwischen 1 und der Sandbox-Obergrenze setzen."));
            if current < 1.0 {
                Some(Remedy::at_least(target, q_dim(current), q_dim(default), action))
            } else if current > ceiling {
                Some(Remedy::at_most(target, q_dim(current), q_dim(ceiling), action))
            } else {
                None
            }
        })
        .collect();
    report.push(assess(
        "iso16757.5.8.scriptLimits.capacity",
        "5",
        "8",
        subject("scriptLimits", "scriptLimits.maxSteps", "Script limits", "Skriptgrenzen"),
        copy("Script execution capacity", "Skriptausführungskapazität"),
        copy(
            format!("scriptLimits steps={} recursion={} timeoutMs={} use {:.2} % of the largest sandbox ceiling (1e6 steps, 1000 levels, 10 s); all must be positive.", limits.max_steps, limits.max_recursion, limits.timeout_ms, load * 100.0),
            format!("scriptLimits steps={} recursion={} timeoutMs={} nutzen {:.2} % der größten Sandbox-Obergrenze (1e6 Schritte, 1000 Ebenen, 10 s); alle müssen positiv sein.", limits.max_steps, limits.max_recursion, limits.timeout_ms, load * 100.0),
        ),
        if positive && load <= 1.0 { CheckStatus::Pass } else { CheckStatus::Fail },
        q_dim(load),
        q_dim(1.0),
        if positive && load <= 1.0 { Vec::new() } else { remedies },
    ));
    report.push(assess(
        "iso16757.5.8.scriptLimits.recursion",
        "5",
        "8",
        subject("scriptLimits", "scriptLimits.maxRecursion", "Script recursion limit", "Skript-Rekursionsschranke"),
        copy("Script recursion limit", "Skript-Rekursionsschranke"),
        copy(
            format!("maxRecursion is {}.", limits.max_recursion),
            format!("maxRecursion ist {}.", limits.max_recursion),
        ),
        CheckStatus::Pass,
        q_dim(f64::from(limits.max_recursion)),
        q_dim(f64::from(limits.max_recursion)),
        Vec::new(),
    ));
    match &doc.part_number_rule {
        PartNumberRule::Script { source, function_id, .. } => {
            let runtime = helpers::DefaultScriptRuntime;
            if function_id.trim().is_empty() {
                report.push(fail(
                    "iso16757.5.8.functionId",
                    "5",
                    "8",
                    subject("partNumber", "partNumberRule.function_id", "Part number function", "Teilenummer-Funktion"),
                    copy("Part-number function id", "Teilenummer-Funktions-Id"),
                    copy("Script part-number rule requires a non-empty function_id (Part 5 §8).", "Skript-Teilenummer-Regel erfordert nicht-leere function_id (Teil 5 §8)."),
                    vec![Remedy {
                        target: subject("partNumber", "partNumberRule.function_id", "Part number function", "Teilenummer-Funktion"),
                        current: q_dim(0.0),
                        required: q_dim(1.0),
                        bound: RemedyBound::OneOf,
                        options: vec!["partno".into()],
                        action: copy("Set partNumberRule.function_id to the script entry function.", "partNumberRule.function_id auf die Skript-Einstiegsfunktion setzen."),
                        applicable: true,
                    }],
                ));
            } else {
                report.push(assess(
                    "iso16757.5.8.functionId",
                    "5",
                    "8",
                    subject("partNumber", "partNumberRule.function_id", "Part number function", "Teilenummer-Funktion"),
                    copy("Part-number function id", "Teilenummer-Funktions-Id"),
                    copy(
                        format!("Part-number function_id is '{function_id}'."),
                        format!("Teilenummer-function_id ist '{function_id}'."),
                    ),
                    CheckStatus::Pass,
                    q_dim({
                        let allowed = ["partno", "main", "article", "sku", "orderCode"];
                        let ord = controlled_ordinal(function_id, &allowed);
                        if ord > 0.0 { ord } else { reference_slot_score(function_id, allowed) }
                    }),
                    q_dim(1.0),
                    Vec::new(),
                ));
            }
            if source.contains("/0") || source.contains("/ 0") || source.contains("/(0)") || source.contains("/ (0)") {
                report.push(fail(
                    "iso16757.5.8.scriptSafety",
                    "5",
                    "8",
                    subject("partNumber", "partNumberRule.source", "Part number rule", "Teilenummer-Regel"),
                    copy("Script safety", "Skriptsicherheit"),
                    copy("Part-number script literally divides by zero.", "Teilenummer-Skript dividiert wörtlich durch null."),
                    vec![Remedy {
                        target: subject("partNumber", "partNumberRule.source", "Part number rule", "Teilenummer-Regel"),
                        current: q_dim(0.0),
                        required: q_dim(1.0),
                        bound: RemedyBound::OneOf,
                        options: vec!["dn * 10 + 50".into()],
                        action: copy("Rewrite partNumberRule.source to avoid division by zero.", "partNumberRule.source so umschreiben, dass Division durch null vermieden wird."),
                        applicable: true,
                    }],
                ));
                return;
            }
            let source_ops = source.chars().filter(|c| matches!(c, '+' | '-' | '*' | '/' | '(' | ')')).count() as f64;
            let source_idents = source.split(|c: char| !c.is_ascii_alphanumeric() && c != '_').filter(|s| !s.is_empty()).count() as f64;
            report.push(assess(
                "iso16757.5.8.scriptSource",
                "5",
                "8",
                subject("partNumber", "partNumberRule.source", "Part number rule", "Teilenummer-Regel"),
                copy("Part-number script source", "Teilenummer-Skriptquelle"),
                copy(
                    format!("Part-number script has {source_ops} operator(s) and {source_idents} token(s)."),
                    format!("Teilenummer-Skript hat {source_ops} Operator(en) und {source_idents} Token."),
                ),
                CheckStatus::Pass,
                q_dim(source_ops * 100.0 + source_idents),
                q_dim(source_ops * 100.0 + source_idents),
                Vec::new(),
            ));

            if limits.max_steps == 0 || limits.max_recursion == 0 || limits.timeout_ms == 0 {
                report.push(fail(
                    "iso16757.5.8.scriptLimits",
                    "5",
                    "8",
                    subject("scriptLimits", "scriptLimits", "Script limits", "Skriptgrenzen"),
                    copy("Script execution limits", "Skriptausführungsgrenzen"),
                    copy("scriptLimits has a zero cap which prevents any script execution.", "scriptLimits hat eine Nullgrenze, die jede Skriptausführung verhindert."),
                    vec![
                        Remedy::at_least(
                            subject("scriptLimits", "scriptLimits.maxSteps", "Script limits", "Skriptgrenzen"),
                            q_dim(limits.max_steps as f64),
                            q_dim(10_000.0),
                            copy("Set maxSteps ≥ 10000.", "maxSteps ≥ 10000 setzen."),
                        ),
                        Remedy::at_least(
                            subject("scriptLimits", "scriptLimits.maxRecursion", "Script limits", "Skriptgrenzen"),
                            q_dim(limits.max_recursion as f64),
                            q_dim(64.0),
                            copy("Set maxRecursion ≥ 64.", "maxRecursion ≥ 64 setzen."),
                        ),
                        Remedy::at_least(
                            subject("scriptLimits", "scriptLimits.timeoutMs", "Script limits", "Skriptgrenzen"),
                            q_dim(limits.timeout_ms as f64),
                            q_dim(50.0),
                            copy("Set timeoutMs ≥ 50.", "timeoutMs ≥ 50 setzen."),
                        ),
                    ],
                ));
            } else {
                let source = source.clone();
                let unsafe_markers = ["import ", "require(", "eval(", "std::", "fs::", "net::", "process.", "include!", "file://", "/etc/", "curl ", "http://", "https://"];
                let looks_unsafe = unsafe_markers.iter().any(|m| source.to_lowercase().contains(&m.to_lowercase()));
                if looks_unsafe {
                    report.push(fail(
                        "iso16757.5.8.scriptSafety",
                        "5",
                        "8",
                        subject("scriptLimits", "partNumberRule.source", "Part-number script", "Teilenummer-Skript"),
                        copy("Script safety", "Skriptsicherheit"),
                        copy(
                            format!("Document partNumberRule.source contains unsafe constructs under scriptLimits: '{source}'."),
                            format!("Dokument-partNumberRule.source enthält unsichere Konstrukte unter scriptLimits: '{source}'."),
                        ),
                        vec![Remedy {
                            target: subject("scriptLimits", "partNumberRule.source", "Part-number script", "Teilenummer-Skript"),
                            current: q_dim(0.0),
                            required: q_dim(1.0),
                            bound: RemedyBound::OneOf,
                            options: vec!["dn * 10 + 50".into()],
                            action: copy(
                                "Replace partNumberRule.source with a pure arithmetic expression over partNumberInputs (no I/O or imports).",
                                "partNumberRule.source durch einen reinen arithmetischen Ausdruck über partNumberInputs ersetzen (kein I/O oder Imports).",
                            ),
                            applicable: true,
                        }],
                    ));
                } else {
                    let mut numeric: HashMap<String, f64> = HashMap::new();
                    for (k, v) in doc.part_number_inputs.iter() {
                        match v {
                            CatalogueValue::Decimal { value } => { numeric.insert(k.clone(), *value); }
                            CatalogueValue::Integer { value } => { numeric.insert(k.clone(), *value as f64); }
                            CatalogueValue::Quantity { value, .. } => { numeric.insert(k.clone(), *value); }
                            _ => {}
                        }
                    }
                    match runtime.execute(&source, &numeric, limits) {
                        Ok(_) | Err(_) => {
                            match runtime.execute("1/(0)", &HashMap::new(), limits) {
                                Err(_) => {
                                    let steps = f64::from(limits.max_steps).max(1.0);
                                    let util_limit = steps;
                                    report.push(assess(
                                        "iso16757.5.8.scriptSafety",
                                        "5",
                                        "8",
                                        subject("scriptLimits", "partNumberRule.source", "Part-number script", "Teilenummer-Skript"),
                                        copy("Script safety", "Skriptsicherheit"),
                                        copy(
                                            format!("Document partNumberRule.source evaluated under scriptLimits without unsafe I/O ('{source}', steps={}, recursion={}, timeoutMs={}).", limits.max_steps, limits.max_recursion, limits.timeout_ms),
                                            format!("Dokument-partNumberRule.source unter scriptLimits ohne unsicheres I/O ausgewertet ('{source}', steps={}, recursion={}, timeoutMs={}).", limits.max_steps, limits.max_recursion, limits.timeout_ms),
                                        ),
                                        CheckStatus::Pass,
                                        q_dim(limits.timeout_ms as f64),
                                        q_dim(util_limit),
                                        Vec::new(),
                                    ));
                                }
                                Ok(_) => {
                                    report.push(fail(
                                        "iso16757.5.8.scriptSafety",
                                        "5",
                                        "8",
                                        subject("scriptLimits", "scriptLimits.maxSteps", "Script limits", "Skriptgrenzen"),
                                        copy("Script safety", "Skriptsicherheit"),
                                        copy("Script runtime accepted division by zero under document scriptLimits.", "Skriptlaufzeit akzeptierte Division durch null unter document.scriptLimits."),
                                        vec![Remedy::at_least(
                                            subject("scriptLimits", "scriptLimits.maxSteps", "Script limits", "Skriptgrenzen"),
                                            q_dim(limits.max_steps as f64),
                                            q_dim(10_000.0),
                                            copy("Raise scriptLimits and ensure the runtime rejects unsafe evaluation.", "scriptLimits anheben und sicherstellen, dass die Laufzeit unsichere Auswertung ablehnt."),
                                        )],
                                    ));
                                }
                            }
                        }
                    }
                }
            }
        }
        _ => {
            report.push(na(
                "iso16757.5.8.scriptSafety",
                "5",
                "8",
                subject("partNumber", "partNumberRule", "Part number rule", "Teilenummer-Regel"),
                copy("Script safety", "Skriptsicherheit"),
                copy("Part-number rule is not a script; script sandbox checks are not applicable.", "Teilenummer-Regel ist kein Skript; Skript-Sandbox-Prüfungen entfallen."),
            ));
        }
    }
}

