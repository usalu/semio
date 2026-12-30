//! 🔄 ISO 16757-5 exchange process, part numbers, IFC/STEP, script limits.

use semio_s_artifact_norm_iso16757_checks_common::{Section, ALL_FACETS, assess, copy, fail, inform, na, q_dim, subject, controlled_ordinal, reference_slot_score};
use semio_s_plugin_norm_compliance::{CheckReport, CheckResult, CheckStatus, ClauseId, LocalizedCopy, Remedy, RemedyBound, SubjectRef};
use semio_s_artifact_norm_iso16757_model::part_5::{ExchangeProcess, PartNumberRule, ScriptLimits};
use semio_s_artifact_norm_iso16757_checks_common::entries::{confirm, open, value_missing, value_zero};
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

/// 🏷️ The English and German label of a wire code.
fn row_words(rows: &[(&'static str, &'static str, &'static str)], code: &'static str) -> (&'static str, &'static str) {
    rows.iter().find(|row| row.0 == code).map_or((code, code), |row| (row.1, row.2))
}

fn check_geometry_occurrences(doc: &Iso16757Snapshot, report: &mut CheckReport) {
    use semio_s_artifact_norm_iso16757_model::part_2::{count_shape_occurrences, OccurrenceCountError, solid::{MAX_CATALOGUE_NODES, MAX_SHAPE_NODES}};
    let mut remaining = MAX_CATALOGUE_NODES;
    for (id, _) in doc.geometry.objects.iter() {
        let result = count_shape_occurrences(&doc.geometry, id, remaining.min(MAX_SHAPE_NODES), |_| { remaining -= 1; true });
        let (status, en, de) = match result {
            Ok(count) => (CheckStatus::Info, format!("Body primitives in the shape, references resolved: {count}. This count does not establish type 5 recognition or compliance."), format!("Grundkörper in der Form, Verweise aufgelöst: {count}. Diese Anzahl belegt weder Typ-5-Erkennbarkeit noch Konformität.")),
            Err(OccurrenceCountError::WorkLimit) => (CheckStatus::UnverifiedBasis, format!("The shape of '{id}' is outside the range of our model: more than {MAX_SHAPE_NODES} nodes with every reference resolved, or {MAX_CATALOGUE_NODES} in the whole catalogue. The occurrences are not counted."), format!("Die Form von '{id}' liegt außerhalb des Bereichs unseres Modells: mehr als {MAX_SHAPE_NODES} Knoten mit allen aufgelösten Verweisen oder {MAX_CATALOGUE_NODES} im ganzen Katalog. Die Vorkommen werden nicht gezählt.")),
            Err(error) => {
                let (en, de) = error.words();
                (CheckStatus::UnverifiedBasis, format!("Shape occurrence count is incomplete: {en}. Type 5 recognition remains unverified."), format!("Die Anzahl der Formvorkommen ist unvollständig: {de}. Die Typ-5-Erkennbarkeit bleibt ungeprüft."))
            }
        };
        report.push(assess(
            format!("iso16757.5.geometry.occurrences.{id}"), "5", "5.4",
            subject(id, format!("geometry.objects.{id}.shape"), id, id),
            copy("Geometry primitive occurrences", "Geometrie-Primitivvorkommen"),
            copy(en, de), status, q_dim(0.0), q_dim(0.0), Vec::new(),
        ));
    }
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
                format!("Document declares the supported edition profile {}.", row_words(helpers::EDITION_PROFILE_ROWS, required).0),
                format!("Dokument deklariert das unterstützte Editionsprofil {}.", row_words(helpers::EDITION_PROFILE_ROWS, required).1),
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
                options: ["FullPublished", "Part1_2015", "Part2_2016", "Part4_2025", "Part5_2025"].map(str::to_owned).to_vec(),
                action: copy(
                    "Choose a supported edition of ISO 16757.",
                    "Eine unterstützte Ausgabe von ISO 16757 wählen.",
                ),
                applicable: true,
            }],
        ));
    }
}

/// 🔄️ The exchange processes as the document writes them.
const EXCHANGE_PROCESSES: [(ExchangeProcess, &str); 5] = [
    (ExchangeProcess::CreateFromDictionary, "CreateFromDictionary"),
    (ExchangeProcess::ProvideCatalogue, "ProvideCatalogue"),
    (ExchangeProcess::DetermineProduct, "DetermineProduct"),
    (ExchangeProcess::IntegrateIntoSystem, "IntegrateIntoSystem"),
    (ExchangeProcess::ExchangeSystemModel, "ExchangeSystemModel"),
];

/// 🕳️ The lists and entries this application needs for `process` and the document does not have.
fn missing_content(doc: &Iso16757Snapshot, process: ExchangeProcess) -> Vec<(&'static str, &'static str)> {
    let mut missing = Vec::new();
    match process {
        ExchangeProcess::CreateFromDictionary => {
            if doc.dictionary.subjects.is_empty() {
                missing.push(("dictionary subjects", "Wörterbuchsubjekte"));
            }
            if doc.dictionary.properties.is_empty() {
                missing.push(("dictionary properties", "Wörterbucheigenschaften"));
            }
        }
        ExchangeProcess::ProvideCatalogue => {
            if doc.catalogue.products.is_empty() {
                missing.push(("products", "Produkte"));
            }
            if doc.catalogue.property_definitions.is_empty() {
                missing.push(("property definitions", "Eigenschaftsdefinitionen"));
            }
            if doc.catalogue.product_classes.is_empty() {
                missing.push(("product classes", "Produktklassen"));
            }
        }
        ExchangeProcess::DetermineProduct => {
            if doc.selection.class_id.trim().is_empty() {
                missing.push(("class of the selection", "Klasse der Auswahl"));
            }
            if doc.catalogue.product_indexes.is_empty() {
                missing.push(("product indexes", "Produktindizes"));
            }
        }
        ExchangeProcess::IntegrateIntoSystem => {
            if doc.geometry.objects.is_empty() {
                missing.push(("geometry objects", "Geometrieobjekte"));
            }
            if doc.catalogue.products.iter().all(|p| p.variants.iter().all(|v| v.geometry_id.is_none()) && doc.catalogue.product_series.iter().find(|s| s.id == p.series_id).and_then(|s| s.geometry_id.as_ref()).is_none()) {
                missing.push(("geometry of a variant or series", "Geometrie einer Variante oder Serie"));
            }
        }
        ExchangeProcess::ExchangeSystemModel => {
            if doc.catalogue.products.is_empty() {
                missing.push(("products", "Produkte"));
            }
            if doc.geometry.objects.is_empty() {
                missing.push(("geometry objects", "Geometrieobjekte"));
            }
        }
    }
    missing
}

fn check_exchange_process(doc: &Iso16757Snapshot, report: &mut CheckReport) {
    let title = copy("Exchange process readiness", "Bereitschaft des Austauschprozesses");
    let path = "exchangeProcess";
    let missing = missing_content(doc, doc.exchange_process);
    const STAGES: [&str; 5] = ["createFromDictionary", "provideCatalogue", "determineProduct", "integrateIntoSystem", "exchangeSystemModel"];
    let stage = match doc.exchange_process {
        ExchangeProcess::CreateFromDictionary => STAGES[0],
        ExchangeProcess::ProvideCatalogue => STAGES[1],
        ExchangeProcess::DetermineProduct => STAGES[2],
        ExchangeProcess::IntegrateIntoSystem => STAGES[3],
        ExchangeProcess::ExchangeSystemModel => STAGES[4],
    };
    let (process_en, process_de) = row_words(helpers::EXCHANGE_PROCESS_ROWS, stage);
    let (missing_en, missing_de): (Vec<_>, Vec<_>) = missing.iter().copied().unzip();
    if missing.is_empty() {
        report.push(assess(
            "iso16757.5.4.1.exchangeProcess",
            "5",
            "4.1",
            subject("exchange", path, "Exchange process", "Austauschprozess"),
            title,
            copy(
                format!("Exchange process '{process_en}' has the content this application needs for it."),
                format!("Austauschprozess '{process_de}' hat die Inhalte, die diese Anwendung dafür benötigt."),
            ),
            CheckStatus::Pass,
            q_dim(controlled_ordinal(stage, &STAGES)),
            q_dim(STAGES.len() as f64),
            Vec::new(),
        ));
    } else {
        report.push(assess(
            "iso16757.5.4.1.exchangeProcess",
            "5",
            "4.1",
            subject("exchange", path, "Exchange process", "Austauschprozess"),
            title,
            copy(
                format!("Exchange process '{process_en}' has no entries in: {}. Which content the clause requires is not confirmed, so the row is neither passed nor failed.", missing_en.join(", ")),
                format!("Austauschprozess '{process_de}' hat keine Einträge in: {}. Welche Inhalte der Abschnitt verlangt, ist nicht bestätigt, die Zeile gilt weder als erfüllt noch als nicht erfüllt.", missing_de.join(", ")),
            ),
            CheckStatus::UnverifiedBasis,
            q_dim(0.0),
            q_dim(0.0),
            vec![Remedy {
                target: subject("exchange", path, "Exchange process", "Austauschprozess"),
                current: q_dim(0.0),
                required: q_dim(1.0),
                bound: RemedyBound::OneOf,
                options: EXCHANGE_PROCESSES.iter().filter(|(process, _)| missing_content(doc, *process).is_empty()).map(|(_, written)| (*written).to_owned()).collect(),
                action: copy(
                    format!("Choose an exchange process whose content is available, or add what is missing: {}.", missing_en.join(", ")),
                    format!("Einen Austauschprozess wählen, dessen Inhalte vorhanden sind, oder das Fehlende ergänzen: {}.", missing_de.join(", ")),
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
        Err(helpers::IfcLibraryError::Document(id)) => subject(id, format!("catalogue.descriptiveObjects[id={id}]"), id, id),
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
            format!("The catalogue project declares its type library and manufacturer. The library contains {count} product types with identifiers, names, class memberships, eligible scalar properties and supplied dictionary GUIDs. Supported catalogue documents carry their identifier, URI and media type; language and checksum are not supported."),
            format!("Das Katalogprojekt deklariert seine Typbibliothek und den Hersteller. Die Bibliothek enthält {count} Produkttypen mit Kennungen, Namen, Klassenzuordnungen, geeigneten skalaren Eigenschaften und angegebenen Wörterbuch-GUIDs. Unterstützte Katalogdokumente übertragen Kennung, URI und Medientyp; Sprache und Prüfsumme werden nicht unterstützt."),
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

/// 🔤️ The names a part-number script reads.
fn script_names(source: &str) -> std::collections::BTreeSet<&str> {
    source.split(|c: char| !c.is_alphanumeric() && c != '_').filter(|name| name.starts_with(|c: char| c.is_alphabetic() || c == '_')).collect()
}

/// 🕳️ The inputs behind a part number that are not entered, and those that are 0 although no parameter domain of a product lists 0.
fn undecided_part_number_inputs(doc: &Iso16757Snapshot, part_number: &str) -> (Vec<SubjectRef>, Vec<SubjectRef>) {
    let names: std::collections::BTreeSet<&str> = match &doc.part_number_rule {
        PartNumberRule::Literal { .. } => Default::default(),
        PartNumberRule::Table { rows, output_column } => rows.iter().flat_map(|row| row.keys()).filter(|name| *name != output_column).map(String::as_str).collect(),
        PartNumberRule::Script { source, .. } => script_names(source),
    };
    let field = |name: &str| subject("partNumber", format!("partNumberInputs.{name}"), format!("Part number input '{name}'"), format!("Teilenummer-Eingabe '{name}'"));
    let lists_zero = |name: &str| doc.catalogue.products.iter().flat_map(|product| &product.parameter_domains).any(|domain| domain.parameter_id == name && domain.allowed_values.iter().any(value_zero));
    let inputs = || names.iter().filter_map(|name| doc.part_number_inputs.get(*name).map(|value| (*name, value)));
    let mut blank: Vec<SubjectRef> = inputs().filter(|(_, value)| value_missing(value)).map(|(name, _)| field(name)).collect();
    if part_number.trim().is_empty() {
        blank.push(subject("partNumber", "partNumberRule", "Part number", "Teilenummer"));
    }
    let scripted = matches!(doc.part_number_rule, PartNumberRule::Script { .. });
    let zeros = inputs().filter(|(name, value)| scripted && value_zero(value) && !lists_zero(name)).map(|(name, _)| field(name)).collect();
    (blank, zeros)
}

/// 🔢️ The part number inputs a script calculates with.
fn script_inputs(doc: &Iso16757Snapshot) -> HashMap<String, f64> {
    doc.part_number_inputs
        .iter()
        .filter_map(|(name, value)| match value {
            CatalogueValue::Decimal { value } => Some((name.clone(), *value)),
            CatalogueValue::Integer { value } => Some((name.clone(), *value as f64)),
            _ => None,
        })
        .collect()
}

/// 🩹️ What helps against `error`: the limit that was reached together with every other limit that is 0, else the rule or the inputs it reads.
fn part_number_remedies(doc: &Iso16757Snapshot, error: &helpers::PartNumberError) -> Vec<Remedy> {
    use helpers::{PartNumberError, SCRIPT_CEILING};
    use semio_s_artifact_norm_iso16757_model::part_5::{ScriptError, ScriptLimits};
    let source = match &doc.part_number_rule {
        PartNumberRule::Script { source, .. } => source.as_str(),
        _ => "",
    };
    let advice = |path: &str, en: String, de: String| Remedy::advisory(subject("partNumber", path, "Part number", "Teilenummer"), copy(en, de));
    let rule = |en: &str, de: &str| advice("partNumberRule.source", en.into(), de.into());
    let limit = |name: &str, current: f64, required: f64| {
        let (en, de, unit) = match name {
            "maxSteps" => ("step limit", "Die Schrittgrenze", ""),
            "maxRecursion" => ("recursion limit", "Die Rekursionsschranke", ""),
            _ => ("timeout", "Das Zeitlimit", " ms"),
        };
        Remedy::at_least(
            subject("scriptLimits", format!("scriptLimits.{name}"), "Script limits", "Skriptgrenzen"),
            q_dim(current),
            q_dim(required),
            copy(format!("Raise the {en} to at least {required}{unit}."), format!("{de} auf mindestens {}{unit} erhöhen.", semio_s_plugin_norm_compliance::german_number(format_args!("{required}")))),
        )
    };
    let missing = |name: &str| {
        vec![
            advice("partNumberInputs", format!("Enter the input '{name}'."), format!("Die Eingabe '{name}' ergänzen.")),
            rule("Or use the name of an entered input in the script.", "Oder im Skript den Namen einer vorhandenen Eingabe verwenden."),
        ]
    };
    let mut remedies = match error {
        PartNumberError::Script(ScriptError::StepLimit(reached)) => vec![limit("maxSteps", f64::from(*reached), helpers::MAX_SCRIPT_BYTES as f64)],
        PartNumberError::Script(ScriptError::RecursionLimit(reached)) => {
            let numbers = script_inputs(doc);
            let too_deep = |levels: u32| matches!(helpers::DefaultScriptRuntime.execute(source, &numbers, ScriptLimits { max_steps: SCRIPT_CEILING.max_steps, max_recursion: levels, timeout_ms: doc.script_limits.timeout_ms }), Err(ScriptError::RecursionLimit(_)));
            let mut levels = ScriptLimits::default().max_recursion;
            while levels < SCRIPT_CEILING.max_recursion && (levels <= *reached || too_deep(levels)) {
                levels = (levels * 2).min(SCRIPT_CEILING.max_recursion);
            }
            if levels > *reached && !too_deep(levels) { vec![limit("maxRecursion", f64::from(*reached), f64::from(levels))] } else { vec![rule("Use fewer parentheses and shorter sums in the script.", "Im Skript weniger Klammern und kürzere Summen verwenden.")] }
        }
        PartNumberError::Script(ScriptError::Timeout(reached)) if *reached < SCRIPT_CEILING.timeout_ms => {
            vec![limit("timeoutMs", *reached as f64, (reached * 2).max(ScriptLimits::default().timeout_ms).min(SCRIPT_CEILING.timeout_ms) as f64)]
        }
        PartNumberError::Script(ScriptError::Timeout(_) | ScriptError::TooLong(_)) => vec![rule("Shorten the script.", "Das Skript kürzen.")],
        PartNumberError::NotWhole(_) => vec![rule("Change the script or its inputs so that the result is a whole number.", "Das Skript oder seine Eingaben so ändern, dass das Ergebnis eine ganze Zahl ist.")],
        PartNumberError::Script(ScriptError::ForbiddenConstruct) => vec![rule("Remove the file, network or import call from the script.", "Den Datei-, Netz- oder Importaufruf aus dem Skript entfernen.")],
        PartNumberError::Script(ScriptError::DivisionByZero) => {
            let numbers = script_inputs(doc);
            let zero = |name: &&str| numbers.get(*name) == Some(&0.0);
            script_names(source).into_iter().filter(zero).map(|name| advice(&format!("partNumberInputs.{name}"), format!("The input '{name}' is 0; enter another value if the script divides by it."), format!("Die Eingabe '{name}' ist 0; einen anderen Wert eingeben, falls das Skript durch sie teilt.")))
                .chain([rule("Change the script so that no divisor becomes 0.", "Das Skript so ändern, dass kein Divisor 0 wird.")]).collect()
        }
        PartNumberError::Script(ScriptError::InvalidExpression(expression)) if script_names(expression).contains(expression.as_str()) => match doc.part_number_inputs.get(expression) {
            Some(_) => vec![advice(&format!("partNumberInputs.{expression}"), format!("Enter a number without a unit for '{expression}'; the script calculates with it."), format!("Für '{expression}' eine Zahl ohne Einheit eingeben; das Skript rechnet damit."))],
            None => missing(expression),
        },
        PartNumberError::Script(ScriptError::InvalidExpression(_)) => vec![rule("Use only numbers, names of the inputs, + - * / and parentheses in the script.", "Im Skript nur Zahlen, Namen der Eingaben, + - * / und Klammern verwenden.")],
        PartNumberError::Script(ScriptError::MissingInput(name)) => missing(name),
        PartNumberError::NoMatchingRow => vec![
            advice("partNumberInputs", "Correct the inputs so that they match a row of the table.".into(), "Die Eingaben so berichtigen, dass sie zu einer Zeile der Tabelle passen.".into()),
            advice("partNumberRule.rows", "Or add a row for these inputs to the table.".into(), "Oder die Tabelle um eine Zeile für diese Eingaben ergänzen.".into()),
        ],
        PartNumberError::Ambiguous(..) => vec![advice("partNumberRule.rows", "Keep one row of the table for these inputs.".into(), "Für diese Eingaben nur eine Zeile der Tabelle behalten.".into())],
        PartNumberError::MissingOutput(column) => vec![
            advice("partNumberRule.outputColumn", "Enter the name of the column that holds the part number.".into(), "Den Namen der Spalte eingeben, die die Teilenummer enthält.".into()),
            advice("partNumberRule.rows", format!("Or enter a value for '{column}' in the matching row."), format!("Oder in der passenden Zeile einen Wert für '{column}' eingeben.")),
        ],
    };
    if matches!(error, PartNumberError::Script(ScriptError::StepLimit(_) | ScriptError::RecursionLimit(_) | ScriptError::Timeout(_))) {
        let (limits, defaults) = (doc.script_limits, ScriptLimits::default());
        let others = [
            ("maxSteps", limits.max_steps == 0, helpers::MAX_SCRIPT_BYTES as f64),
            ("maxRecursion", limits.max_recursion == 0, f64::from(defaults.max_recursion)),
            ("timeoutMs", limits.timeout_ms == 0, defaults.timeout_ms as f64),
        ];
        for (name, _, required) in others.into_iter().filter(|(_, zero, _)| *zero) {
            if remedies.iter().all(|remedy| remedy.target.path != format!("scriptLimits.{name}")) {
                remedies.push(limit(name, 0.0, required));
            }
        }
    }
    remedies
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
                    copy("The part-number script needs the name of its function (Part 5 §6.10).", "Das Teilenummer-Skript braucht den Namen seiner Funktion (Teil 5 §6.10)."),
                    vec![Remedy {
                        target: subject("partNumber", "partNumberRule.functionId", "Part number function", "Teilenummer-Funktion"),
                        current: q_dim(0.0),
                        required: q_dim(1.0),
                        bound: RemedyBound::OneOf,
                        options: vec!["partno".into()],
                        action: copy("Name the function of the part-number script.", "Die Funktion des Teilenummer-Skripts benennen."),
                        applicable: true,
                    }],
                ));
            }
            if source.trim().is_empty() {
                let field = subject("partNumber", "partNumberRule.source", "Source of the part number script", "Quelltext des Teilenummer-Skripts");
                report.push(open("iso16757.5.6.10.partNumber", "5", "6.10", copy("Part number calculation", "Teilenummer-Berechnung"), &[field]));
                return;
            }
            let numeric = script_inputs(doc);
            let ran = runtime.execute(source, &numeric, doc.script_limits);
            if source.len() > helpers::MAX_SCRIPT_BYTES || ran.as_ref().map_or_else(|error| helpers::stopped_by_ceiling(error, doc.script_limits), |ran| !ran.value.is_finite()) {
                report.push(script_outside_model("iso16757.5.6.10.partNumber", "6.10", copy("Part number calculation", "Teilenummer-Berechnung")));
                return;
            }
            ran.map_err(helpers::PartNumberError::Script).and_then(|ran| helpers::whole_part_number(ran.value))
        }
        _ => helpers::calculate_part_number(&doc.part_number_rule, &doc.part_number_inputs, &runtime),
    };

    match result {
        Ok(part_no) => {
            let again = match &doc.part_number_rule {
                PartNumberRule::Script { source, .. } => {
                    let numeric = script_inputs(doc);
                    runtime.execute(source, &numeric, doc.script_limits).ok().and_then(|ran| helpers::whole_part_number(ran.value).ok())
                }
                _ => helpers::calculate_part_number(&doc.part_number_rule, &doc.part_number_inputs, &runtime).ok(),
            };
            if again.as_ref() == Some(&part_no) {
                let numeric = part_no.parse::<f64>().unwrap_or(0.0);
                let (blank, zeros) = undecided_part_number_inputs(doc, &part_no);
                let title = copy("Part number calculation", "Teilenummer-Berechnung");
                report.push(if !blank.is_empty() { open("iso16757.5.6.10.partNumber", "5", "6.10", title, &blank) } else if !zeros.is_empty() { confirm("iso16757.5.6.10.partNumber", "5", "6.10", title, &zeros) } else { assess(
                    "iso16757.5.6.10.partNumber",
                    "5",
                    "6.10",
                    subject("partNumber", "partNumberRule", "Part number rule", "Teilenummer-Regel"),
                    title,
                    copy(
                        format!("Part number rule produced deterministic result '{part_no}'."),
                        format!("Teilenummer-Regel lieferte deterministisches Ergebnis '{part_no}'."),
                    ),
                    CheckStatus::Pass,
                    q_dim(numeric),
                    q_dim(numeric),
                    Vec::new(),
                ) });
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
                        action: copy("Replace the script with a calculation that uses only the part number inputs (e.g. 'dn * 10 + 50').", "Das Skript durch eine Rechnung ersetzen, die nur die Teilenummer-Eingaben verwendet (z. B. 'dn * 10 + 50')."),
                        applicable: true,
                    }],
                ));
            }
        }
        Err(error @ helpers::PartNumberError::NotWhole(_)) => {
            let (en, de) = error.words();
            report.push(assess(
                "iso16757.5.6.10.partNumber",
                "5",
                "6.10",
                subject("partNumber", "partNumberRule.source", "Source of the part number script", "Quelltext des Teilenummer-Skripts"),
                copy("Part number calculation", "Teilenummer-Berechnung"),
                copy(
                    format!("Source of the part number script: {en}. The result is not rounded, so the row is neither passed nor failed."),
                    format!("Quelltext des Teilenummer-Skripts: {de}. Das Ergebnis wird nicht gerundet, die Zeile gilt weder als erfüllt noch als nicht erfüllt."),
                ),
                CheckStatus::UnverifiedBasis,
                q_dim(0.0),
                q_dim(0.0),
                part_number_remedies(doc, &error),
            ));
        }
        Err(error) => {
            let (en, de) = error.words();
            let input_fp: f64 = doc.part_number_inputs.iter().map(|(_k, v)| match v {
                CatalogueValue::Decimal { value } => *value,
                CatalogueValue::Integer { value } => *value as f64,
                CatalogueValue::Quantity { value, .. } => *value,
                _ => 0.0,
            }).sum();
            report.push(assess(
                "iso16757.5.6.10.partNumber",
                "5",
                "6.10",
                subject("partNumber", "partNumberRule", "Part number rule", "Teilenummer-Regel"),
                copy("Part number calculation", "Teilenummer-Berechnung"),
                copy(format!("Part number calculation failed: {en}."), format!("Teilenummer-Berechnung fehlgeschlagen: {de}.")),
                CheckStatus::Fail,
                q_dim(input_fp),
                q_dim(1.0),
                part_number_remedies(doc, &error),
            ));
        }
    }
}

/// 0️⃣ Whether a divisor is written as the number 0, also in parentheses; `0.5` is not 0.
fn divides_by_literal_zero(source: &str) -> bool {
    source.match_indices('/').any(|(at, _)| {
        let divisor = source[at + 1..].trim_start();
        let inner = divisor.trim_start_matches(|c: char| c == '(' || c.is_whitespace());
        let digits = inner.len() - inner.trim_start_matches(|c: char| c.is_ascii_digit() || c == '.').len();
        let closed = divisor.len() == inner.len() || inner[digits..].trim_start().starts_with(')');
        closed && inner[..digits].parse::<f64>().is_ok_and(|divisor| divisor == 0.0)
    })
}

/// 🚧️ An open row for a script this application does not run to its end; ISO 16757-5 is not known to limit scripts.
fn script_outside_model(id: &str, section: &str, title: LocalizedCopy) -> CheckResult {
    let (bytes, ceiling) = (helpers::MAX_SCRIPT_BYTES, helpers::SCRIPT_CEILING);
    let target = subject("partNumber", "partNumberRule.source", "Part-number script", "Teilenummer-Skript");
    assess(
        id,
        "5",
        section,
        target.clone(),
        title,
        copy(
            format!("The part-number script is outside the range of our model: longer than {bytes} bytes, stopped at {} steps, {} levels or {} ms, or with a result too large for a number. These limits belong to this application, so the row is neither passed nor failed.", ceiling.max_steps, ceiling.max_recursion, ceiling.timeout_ms),
            format!("Das Teilenummer-Skript liegt außerhalb des Bereichs unseres Modells: länger als {bytes} Byte bei {} Schritten, {} Ebenen oder {} ms abgebrochen oder mit einem Ergebnis, das für eine Zahl zu groß ist. Diese Grenzen gehören zu dieser Anwendung, die Zeile gilt weder als erfüllt noch als nicht erfüllt.", ceiling.max_steps, ceiling.max_recursion, ceiling.timeout_ms),
        ),
        CheckStatus::UnverifiedBasis,
        q_dim(0.0),
        q_dim(0.0),
        vec![Remedy::advisory(target, copy("Shorten the script.", "Das Skript kürzen."))],
    )
}

/// 🧮️ Sandbox ceilings of the part-number script runtime: steps, recursion depth and wall-clock milliseconds.
pub const SCRIPT_CEILINGS: (f64, f64, f64) = (helpers::SCRIPT_CEILING.max_steps as f64, helpers::SCRIPT_CEILING.max_recursion as f64, helpers::SCRIPT_CEILING.timeout_ms as f64);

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
    let title = copy("Script execution capacity", "Skriptausführungskapazität");
    let beyond = fields.iter().find(|(_, _, _, current, _, ceiling)| current > ceiling).filter(|_| positive);
    report.push(match beyond {
        Some((field, en, de, current, _, ceiling)) => assess(
            "iso16757.5.8.scriptLimits.capacity",
            "5",
            "8",
            subject("scriptLimits", format!("scriptLimits.{field}"), *en, *de),
            title,
            copy(
                format!("{en} is {current} and outside the range of our model, which ends at {ceiling}. The standard gives no such limit, so the row is neither passed nor failed."),
                format!("{de} ist {current} und liegt außerhalb des Bereichs unseres Modells, der bei {ceiling} endet. Die Norm nennt keine solche Grenze, die Zeile gilt weder als erfüllt noch als nicht erfüllt."),
            ),
            CheckStatus::UnverifiedBasis,
            q_dim(0.0),
            q_dim(0.0),
            remedies,
        ),
        None => assess(
            "iso16757.5.8.scriptLimits.capacity",
            "5",
            "8",
            subject("scriptLimits", "scriptLimits.maxSteps", "Script limits", "Skriptgrenzen"),
            title,
            copy(
                format!("The script limits of {} steps, {} levels and {} ms use {:.2} % of the largest ceiling of this application (1e6 steps, 1000 levels, 10 s); all must be positive. The standard gives no such limits.", limits.max_steps, limits.max_recursion, limits.timeout_ms, load * 100.0),
                format!("Die Skriptgrenzen von {} Schritten, {} Ebenen und {} ms nutzen {} % der größten Obergrenze dieser Anwendung (1e6 Schritte, 1000 Ebenen, 10 s); alle müssen positiv sein. Die Norm nennt keine solchen Grenzen.", limits.max_steps, limits.max_recursion, limits.timeout_ms, semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", load * 100.0))),
            ),
            if positive { CheckStatus::Pass } else { CheckStatus::Fail },
            q_dim(load),
            q_dim(1.0),
            remedies,
        ),
    });
    for (field, en, de, current, default, _) in fields {
        let target = subject("scriptLimits", format!("scriptLimits.{field}"), en, de);
        report.push(assess(
            format!("iso16757.5.8.scriptLimits.{}", match field { "maxSteps" => "steps", "maxRecursion" => "recursion", _ => "timeout" }),
            "5",
            "8",
            target.clone(),
            copy(en, de),
            copy(format!("{en}: {current}."), format!("{de}: {current}.")),
            if current > 0.0 { CheckStatus::Pass } else { CheckStatus::Fail },
            q_dim(current),
            q_dim(1.0),
            if current > 0.0 { Vec::new() } else { vec![Remedy::at_least(target, q_dim(current), q_dim(default), copy(format!("Set {en} to at least 1."), format!("{de} auf mindestens 1 setzen.")))] },
        ));
    }
    match &doc.part_number_rule {
        PartNumberRule::Script { source, function_id, .. } => {
            let runtime = helpers::DefaultScriptRuntime;
            if function_id.trim().is_empty() {
                report.push(fail(
                    "iso16757.5.8.functionId",
                    "5",
                    "8",
                    subject("partNumber", "partNumberRule.functionId", "Part number function", "Teilenummer-Funktion"),
                    copy("Part-number function id", "Teilenummer-Funktions-Id"),
                    copy("The part-number script needs the name of its function (Part 5 §8).", "Das Teilenummer-Skript braucht den Namen seiner Funktion (Teil 5 §8)."),
                    vec![Remedy {
                        target: subject("partNumber", "partNumberRule.functionId", "Part number function", "Teilenummer-Funktion"),
                        current: q_dim(0.0),
                        required: q_dim(1.0),
                        bound: RemedyBound::OneOf,
                        options: vec!["partno".into()],
                        action: copy("Enter the name of the function the script starts with.", "Den Namen der Funktion eingeben, mit der das Skript beginnt."),
                        applicable: true,
                    }],
                ));
            } else {
                report.push(assess(
                    "iso16757.5.8.functionId",
                    "5",
                    "8",
                    subject("partNumber", "partNumberRule.functionId", "Part number function", "Teilenummer-Funktion"),
                    copy("Part-number function id", "Teilenummer-Funktions-Id"),
                    copy(
                        format!("The part-number function is '{function_id}'."),
                        format!("Die Teilenummer-Funktion ist '{function_id}'."),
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
            if source.len() > helpers::MAX_SCRIPT_BYTES {
                report.push(script_outside_model("iso16757.5.8.scriptSafety", "8", copy("Script safety", "Skriptsicherheit")));
                return;
            }
            if divides_by_literal_zero(source) {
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
                        action: copy("Change the script so that it does not divide by zero.", "Das Skript so ändern, dass es nicht durch null dividiert."),
                        applicable: true,
                    }],
                ));
                return;
            }
            if source.trim().is_empty() {
                let field = subject("partNumber", "partNumberRule.source", "Source of the part number script", "Quelltext des Teilenummer-Skripts");
                report.push(open("iso16757.5.8.scriptSource", "5", "8", copy("Part-number script source", "Teilenummer-Skriptquelle"), &[field]));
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
                    format!("Operators in the part-number script: {source_ops}, names and numbers: {source_idents}. The value shown counts an operator as 100."),
                    format!("Rechenzeichen im Teilenummer-Skript: {}, Namen und Zahlen: {}. Der gezeigte Wert zählt ein Rechenzeichen als 100.", semio_s_plugin_norm_compliance::german_number(format_args!("{source_ops}")), semio_s_plugin_norm_compliance::german_number(format_args!("{source_idents}"))),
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
                    copy("A script limit is 0, which prevents any script execution.", "Eine Skriptgrenze ist 0, das verhindert jede Skriptausführung."),
                    [
                        ("maxSteps", limits.max_steps == 0, 10_000.0, "Set the step limit to 10000 or more.", "Die Schrittgrenze auf mindestens 10000 setzen."),
                        ("maxRecursion", limits.max_recursion == 0, 64.0, "Set the recursion limit to 64 or more.", "Die Rekursionsschranke auf mindestens 64 setzen."),
                        ("timeoutMs", limits.timeout_ms == 0, 50.0, "Set the timeout to 50 ms or more.", "Das Zeitlimit auf mindestens 50 ms setzen."),
                    ]
                    .into_iter()
                    .filter(|(_, zero, ..)| *zero)
                    .map(|(name, _, required, en, de)| Remedy::at_least(subject("scriptLimits", format!("scriptLimits.{name}"), "Script limits", "Skriptgrenzen"), q_dim(0.0), q_dim(required), copy(en, de)))
                    .collect(),
                ));
            } else {
                let lowered = source.to_lowercase();
                let starts_word = |marker: &&str| lowered.match_indices(*marker).any(|(at, _)| !lowered[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_'));
                let unsafe_markers = ["eval(", "std::", "fs::", "net::", "process.", "include!", "file://", "/etc/", "curl ", "http://", "https://"];
                let looks_unsafe = helpers::names_refused_call(source) || ["import ", "require("].iter().any(starts_word) || unsafe_markers.iter().any(|marker| lowered.contains(marker));
                if looks_unsafe {
                    report.push(fail(
                        "iso16757.5.8.scriptSafety",
                        "5",
                        "8",
                        subject("scriptLimits", "partNumberRule.source", "Part-number script", "Teilenummer-Skript"),
                        copy("Script safety", "Skriptsicherheit"),
                        copy(
                            format!("The part-number script contains constructs this application refuses: '{source}'."),
                            format!("Das Teilenummer-Skript enthält Konstrukte, die diese Anwendung ablehnt: '{source}'."),
                        ),
                        vec![Remedy {
                            target: subject("scriptLimits", "partNumberRule.source", "Part-number script", "Teilenummer-Skript"),
                            current: q_dim(0.0),
                            required: q_dim(1.0),
                            bound: RemedyBound::OneOf,
                            options: vec!["dn * 10 + 50".into()],
                            action: copy(
                                "Replace the script with plain arithmetic on the part number inputs, without file, network or import calls.",
                                "Das Skript durch eine einfache Rechnung mit den Teilenummer-Eingaben ersetzen, ohne Datei-, Netz- oder Importaufrufe.",
                            ),
                            applicable: true,
                        }],
                    ));
                } else {
                    let numeric: HashMap<String, f64> = doc
                        .part_number_inputs
                        .iter()
                        .filter_map(|(k, v)| match v {
                            CatalogueValue::Decimal { value } | CatalogueValue::Quantity { value, .. } => Some((k.clone(), *value)),
                            CatalogueValue::Integer { value } => Some((k.clone(), *value as f64)),
                            _ => None,
                        })
                        .collect();
                    let (en, de) = match runtime.execute(source, &numeric, limits) {
                        Ok(_) => ("ran".to_string(), "lief durch".to_string()),
                        Err(error) => {
                            let (en, de) = error.words();
                            (format!("did not finish ({en})"), format!("lief nicht durch ({de})"))
                        }
                    };
                    report.push(inform(
                        "iso16757.5.8.scriptSafety",
                        "5",
                        "8",
                        subject("scriptLimits", "partNumberRule.source", "Part-number script", "Teilenummer-Skript"),
                        copy("Script safety", "Skriptsicherheit"),
                        copy(
                            format!("The script '{source}' names none of the file, network and import calls this application refuses, and it {en}. The standard gives no such list."),
                            format!("Das Skript '{source}' nennt keinen der Datei-, Netz- und Importaufrufe, die diese Anwendung ablehnt, und {de}. Die Norm nennt keine solche Liste."),
                        ),
                        q_dim(limits.timeout_ms as f64),
                    ));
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

#[cfg(test)]
mod occurrence_report_tests {
    use super::*;

    #[test]
    fn a_divisor_of_half_is_not_zero() {
        for source in ["dn/0", "dn / 0.0", "dn / ( 0 )", "2 * dn /0 + 1"] { assert!(divides_by_literal_zero(source), "{source}"); }
        for source in ["dn / 0.5", "dn/(0 + 5)", "dn / 10", "dn / (dn - 0)", "dn"] { assert!(!divides_by_literal_zero(source), "{source}"); }
    }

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
