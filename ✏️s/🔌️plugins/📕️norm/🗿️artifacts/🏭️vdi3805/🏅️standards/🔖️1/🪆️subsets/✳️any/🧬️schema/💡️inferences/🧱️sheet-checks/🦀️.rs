//! 🧱️ VDI 3805 sheet checks: attribute and record synchronisation, the part 1 structure check and the per-sheet product checks for valves, radiators, pumps and heat generators.

use super::*;
use semio_s_artifact_norm_vdi3805_checks::{PART29_FUNCTIONS, apply_part4_material_description, part27_identity_scope, part29_function_scope, published_record_fields};

#[path = "🌡️air-to-air-heat-pump/🦀️.rs"]
mod air_to_air_heat_pump;

#[path = "📑️correction-disclosures/🦀️.rs"]
mod correction_disclosures;

#[path = "🔩️part18-fitting/🦀️.rs"]
mod part18_fitting;

//#region 🔖️ComplianceReport
fn selects_current_edition(document: &Vdi3805Snapshot, sheet: u16) -> bool {
    document.edition_profile.get(&sheet.to_string()) == Some(&EditionProfileChoice::Current)
}

/// 🗓️ The sheets whose dated corrections apply only to an edition the document selects.
const EDITION_BOUND_SHEETS: &[u16] = &[4, 5, 18, 22, 24, 27, 29];

/// 🗓️ Reports a product whose dated corrections stay unjudged because the document selects no edition for its sheet.
fn check_edition_choice(document: &Vdi3805Snapshot, product: &CatalogueProduct) -> Option<CheckResult> {
    let sheet = product.sheet.0;
    (EDITION_BOUND_SHEETS.contains(&sheet) && document.edition_profile.get(&sheet.to_string()).is_none()).then(|| {
        CheckResult::assess(format!("vdi3805.{sheet}.editionBasis.{}", product.id), part_label(sheet), clause(&sheet.to_string(), "edition"), subject_product(product), copy("Edition of the sheet", "Ausgabe des Blatts"))
            .annex(ANNEX)
            .status(CheckStatus::UnverifiedBasis)
            .explanation(copy(
                format!("The document selects no edition for sheet {sheet}. Corrections that apply only to the current edition are not assessed; select the edition of the sheet."),
                format!("Das Dokument wählt für Blatt {sheet} keine Ausgabe. Berichtigungen, die nur für die aktuelle Ausgabe gelten, werden nicht bewertet; die Ausgabe des Blatts ist zu wählen."),
            ))
            .build()
    })
}

fn current_correction(document: &Vdi3805Snapshot, sheet: u16, from: u32) -> bool {
    (1..=12).contains(&document.correction_as_of.month) && document.correction_as_of.key() >= from && selects_current_edition(document, sheet)
}

fn published_record_field_remedy(product: &CatalogueProduct, index: usize) -> Remedy {
    Remedy::advisory(
        SubjectRef::new(&product.id, product_path(&product.id, &format!("records[{index}]")), copy("Product record", "Produktdatensatz")),
        copy("Review the indicated positions against the applicable correction and re-import the supplier record.", "Die angegebenen Felder anhand der gültigen Berichtigung prüfen und den Herstellerdatensatz erneut importieren."),
    )
}

/// 🕳️ Names the assessed fields without a value: a blank field is admitted, but shows no value.
fn blank_fields(fields: &[String], positions: &[usize]) -> LocalizedCopy {
    let blank: Vec<usize> = positions.iter().copied().filter(|position| fields.get(position - 1).is_none_or(|value| value.trim().is_empty())).collect();
    if blank.is_empty() { copy("", "") } else { copy(format!(" Blank among them: {}.", places(&blank)), format!(" Davon leer: {}.", places(&blank))) }
}

fn check_published_fields(
    document: &Vdi3805Snapshot,
    product: &CatalogueProduct,
    section: &str,
) -> Vec<CheckResult> {
    let date = document.correction_as_of.key();
    let sheet = product.sheet.0;
    product.records.iter().enumerate().filter_map(|(index, record)| {
        let family = record.family.0.as_str();
        let mut fields = published_record_fields(sheet, family, &record.fields, date)?;
        apply_part4_material_description(&mut fields, sheet, family, &record.fields, date, selects_current_edition(document, sheet));
        let label = match (sheet, family) {
            (18, "710.21") => copy("Performance-data insulation and covering references (fields 22 and 23)", "Dämmungs- und Überdeckungsverweise der Leistungsdaten (Felder 22 und 23)"),
            (18, "400") => copy("Operating mode: hydraulic or electric", "Betriebsart: hydraulisch oder elektrisch"),
            (18, "710.07") => copy("Register-element corrected fields 14–18", "Berichtigte Registerelement-Felder 14–18"),
            (18, "700") => copy("Calculation, cooling and system-extension flags (fields 16–19)", "Berechnungs-, Kühl- und Systemerweiterungskennzeichen (Felder 16–19)"),
            (18, "710.09") => copy("Wall-mat index and corrected capabilities", "Wandmattenindex und berichtigte Eigenschaften"),
            (20, "300") => copy("Storage installation position", "Aufstellung des Speichers"),
            (20, "400") => copy("Storage construction type", "Bauart des Speichers"),
            _ => copy(format!("Published correction fields in record {family}"), format!("Veröffentlichte Berichtigungsfelder in Datensatz {family}")),
        };
        let check = CheckResult::assess(
            format!("{}.{}.{index}", fields.check_id, product.id),
            part_label(sheet),
            clause(&sheet.to_string(), match (sheet, family) {
                (23, "110") => "5.2.1",
                (24, "710.12") => "p. 18",
                (24, "710.02") => "p. 20",
                (24, "710.03") => "p. 23",
                (24, "710.04") => "p. 30",
                (32, "710.04" | "710.05" | "710.41" | "710.51" | "710.52") => "5.2.3",
                (32, "710.08") => "p. 29",
                (32, "710.23") => "p. 19",
                _ => section,
            }),
            subject_product(product),
            label,
        ).annex(ANNEX);
        Some(if fields.invalid.is_empty() {
            let blank = blank_fields(&record.fields, &fields.positions);
            check.status(CheckStatus::Pass).explanation(copy(
                format!("Fields {} satisfy the checked requirements in {}.{} Other fields, blank ones included, are not judged.", places(&fields.positions), fields.correction, blank.en),
                format!("Die Felder {} erfüllen die geprüften Anforderungen in {}.{} Andere Felder, auch leere, sind nicht beurteilt.", places(&fields.positions), fields.correction, blank.de),
            )).build()
        } else {
            check.status(CheckStatus::Fail).explanation(copy(
                format!("Fields {} are missing or invalid for {}.", places(&fields.invalid), fields.correction),
                format!("Die Felder {} fehlen oder sind für {} ungültig.", places(&fields.invalid), fields.correction),
            )).remedy(published_record_field_remedy(product, index)).build()
        })
    }).collect()
}

fn check_retired_pipe_records(document: &Vdi3805Snapshot, product: &CatalogueProduct) -> Vec<CheckResult> {
    if document.correction_as_of.key() < 202604 {
        return Vec::new();
    }
    product.records.iter().enumerate()
        .filter(|(_, record)| record.family.0 == "710.22")
        .map(|(index, _)| CheckResult::assess(
            format!("vdi3805.29.retired.71022.{}.{index}", product.id),
            part_label(29),
            clause("29", "5.2.3"),
            subject_product(product),
            copy("Retired fitting-layer record", "Aufgegebener Datensatz für Formstückschichten"),
        ).annex(ANNEX).status(CheckStatus::Fail).explanation(copy(
            "Correction 29-0007 withdraws record 710.22 from April 2026.",
            "Berichtigung 29-0007 zieht Satzart 710.22 ab April 2026 zurück.",
        )).remedy(published_record_field_remedy(product, index)).build())
        .collect()
}

fn disclose_part29_functions(document: &Vdi3805Snapshot, product: &CatalogueProduct) -> Vec<CheckResult> {
    if !part29_function_scope(product.sheet.0, document.correction_as_of.key(), selects_current_edition(document, 29)) {
        return Vec::new();
    }
    PART29_FUNCTIONS.iter().map(|function| {
        let signature = function.signature();
        CheckResult::assess(
            format!("vdi3805.29.functionInterface.{}.{}", function.correction, product.id),
            part_label(29),
            clause("29", "5.2.2"),
            subject_product(product),
            copy(function.titles[0], function.titles[1]),
        ).annex(ANNEX).status(CheckStatus::Info).explanation(copy(
            format!("{} · {signature}. REAL parameters: {}. Consult the manufacturer for product data and evaluation.", function.correction, function.parameter_list("input", "output")),
            format!("{} · {signature}. REAL-Parameter: {}. Produktdaten und Auswertung beim Hersteller beziehen.", function.correction, function.parameter_list("Eingabe", "Ausgabe")),
        )).build()
    }).collect()
}

fn check_attributes_records_sync(product: &CatalogueProduct) -> Vec<CheckResult> {
    let article = product.id.as_str();
    let sheet = product.sheet.0;
    let derived = attributes_from_records(product.sheet, &product.records);
    let differences = attribute_differences(&product.configuration.attributes, &derived);
    let check = CheckResult::assess(
        format!("vdi3805.{sheet}.sync.{article}"),
        part_label(sheet),
        clause(&sheet.to_string(), "4.1"),
        subject_product(product),
        copy("Attributes match the records", "Attribute entsprechen den Datensätzen"),
    )
    .annex(ANNEX);
    let contradicting = contradicting_keys(product);
    let bare = matches!(product.configuration.attributes, SheetAttributes::Generic(_)) && !product.records.iter().any(|record| record.family.0 == RecordFamilyId::R210);
    let check = match differences {
        Some(differences) if differences.is_empty() && contradicting.is_empty() && bare => check.not_applicable(copy("The product has no record 210, so no attributes are compared.", "Das Produkt hat keinen Satz 210, daher werden keine Attribute verglichen.")),
        Some(differences) if differences.is_empty() && contradicting.is_empty() => {
            let check = check.status(CheckStatus::Pass).explanation(copy("The attributes match the native records 210.", "Die Attribute stimmen mit den nativen Sätzen 210 überein."));
            left_open(check, uncompared_attributes(product))
        }
        Some(differences) => {
            let names = |pick: fn(&LocalizedCopy) -> &String| differences.iter().map(|difference| pick(&difference.name).clone()).collect::<Vec<_>>().join(", ");
            let mut findings = Vec::new();
            if !differences.is_empty() {
                findings.push(copy(format!("The attributes depart from the native records: {}.", names(|name| &name.en)), format!("Die Attribute weichen von den nativen Sätzen ab: {}.", names(|name| &name.de))));
            }
            if !contradicting.is_empty() {
                let keys = listed_attributes(&contradicting.iter().map(String::as_str).collect::<Vec<_>>());
                findings.push(copy(format!("Record 210 gives two different values for: {}.", keys.en), format!("Satz 210 nennt zwei verschiedene Werte für: {}.", keys.de)));
            }
            let joined = |pick: fn(&LocalizedCopy) -> &String| findings.iter().map(|finding| pick(finding).as_str()).collect::<Vec<_>>().join(" ");
            let explanation = copy(joined(|finding| &finding.en), joined(|finding| &finding.de));
            let check = check.utilization(Quantity::new(QuantityKind::Dimensionless, (differences.len() + contradicting.len()) as f64), Quantity::new(QuantityKind::Dimensionless, 1.0)).status(CheckStatus::Fail).explanation(explanation);
            let repeated = (!contradicting.is_empty()).then(|| Remedy::advisory(SubjectRef::new(article, product_path(article, "records"), copy("Native records", "Native Datensätze")), copy("Keep one value for each attribute in record 210.", "In Satz 210 je Attribut nur einen Wert behalten.")));
            remedied(check, difference_remedies(product, differences).into_iter().chain(repeated))
        }
        None => remedied(
            check.status(CheckStatus::Fail).explanation(copy("The kind of the attributes does not fit the sheet and its native records.", "Die Art der Attribute passt nicht zum Blatt und zu seinen nativen Sätzen.")),
            attribute_kind_remedies(product),
        ),
    };
    vec![check.build()]
}

/// 🔗️ The targets the repairs of dangling links offer, read once per document and, for curves, once per product.
struct LinkTargets {
    products: BTreeSet<String>,
    curves: Option<(*const CatalogueProduct, Vec<String>)>,
}

impl LinkTargets {
    fn free_curves(&mut self, document: &Vdi3805Snapshot, product: &CatalogueProduct) -> Vec<String> {
        if !self.curves.as_ref().is_some_and(|(owner, _)| std::ptr::eq(*owner, product)) {
            let held: BTreeSet<&String> = product.configuration.function_refs.iter().collect();
            self.curves = Some((product, document.curves.keys().filter(|curve| !held.contains(curve)).take(MOST_CHOICES + 1).cloned().collect()));
        }
        self.curves.as_ref().map(|(_, free)| free.clone()).unwrap_or_default()
    }
}

/// 🧱️ The repairs of one structural error; `path` is the field [`validate_structure`] reports.
fn structure_remedies(document: &Vdi3805Snapshot, links: &mut LinkTargets, path: &str) -> Vec<Remedy> {
    let name = semio_s_artifact_norm_vdi3805_checks::names::field_name(path);
    let row = path.strip_prefix("catalog.products[").and_then(|rest| rest.split_once("].")).and_then(|(index, leaf)| Some((document.catalog.products.get(index.parse::<usize>().ok()?)?, leaf)));
    let Some((product, leaf)) = row else {
        let target = SubjectRef::new("", path, name);
        return vec![match path {
            "catalog.file.recordCount" => {
                let (current, required) = (document.catalog.file.record_count, document.catalog.products.iter().map(|product| product.records.len()).sum::<usize>());
                Remedy::exactly(
                    target,
                    Quantity::new(QuantityKind::Dimensionless, f64::from(current)),
                    Quantity::new(QuantityKind::Dimensionless, required as f64),
                    copy(format!("Correct the record count from {current} to {required}."), format!("Satzanzahl von {current} auf {required} berichtigen.")),
                )
            }
            "catalog.file.charset" => Remedy::one_of(target, codes(&["UTF-8", "ISO-8859-1", "CP1252"]), copy("Choose the charset of the file.", "Zeichensatz der Datei wählen.")),
            "catalog.file.manufacturer" => choice(target, shared_manufacturer(document), copy("Enter the manufacturer code of the products.", "Herstellercode der Produkte eintragen.")),
            _ => Remedy::advisory(target, copy("Add a product to the catalogue.", "Produkt zum Katalog hinzufügen.")),
        }];
    };
    let row = document.catalog.product_path(product);
    let mut remedies = product_structure_remedies(document, links, product, leaf, &format!("{row}.{leaf}"), name);
    remedies.iter_mut().for_each(|remedy| address_remedy(remedy, &product.id, &row));
    remedies
}

fn product_structure_remedies(document: &Vdi3805Snapshot, links: &mut LinkTargets, product: &CatalogueProduct, leaf: &str, path: &str, name: LocalizedCopy) -> Vec<Remedy> {
    let id = product.id.as_str();
    let target = SubjectRef::new(id, path, name.clone());
    vec![match leaf {
        "identity.articleNumber" => choice(target, (!id.is_empty()).then(|| id.to_owned()).into_iter().collect(), copy("Enter the article number.", "Artikelnummer eintragen.")),
        "identity.manufacturerCode" => choice(target, Some(identity_field(product, 1)).filter(|held| !held.is_empty()).unwrap_or_else(|| shared_manufacturer(document)), copy("Enter the manufacturer code.", "Herstellercode eintragen.")),
        "identity.productGroup" => choice(target, identity_field(product, 2), copy("Enter the product group.", "Produktgruppe eintragen.")),
        "configuration.id" => Remedy::one_of(target, vec![format!("cfg.{id}")], copy("Enter the configuration id.", "Konfigurations-ID eintragen.")),
        "configuration.geometryRef" => choice(target, document.geometry.keys().take(MOST_CHOICES + 1).cloned().collect(), copy("Choose an existing geometry.", "Vorhandene Geometrie wählen.")),
        "records" => {
            let mut remedies = Vec::new();
            if !product.records.iter().any(|record| record.family.0 == RecordFamilyId::R100) {
                remedies.push(identity_record_remedy(product));
            }
            if let Some(geometry) = product.configuration.geometry_ref.as_ref().filter(|_| !product.records.iter().any(|record| record.family.0 == RecordFamilyId::R200)) {
                let action = copy("Add record 200 with the geometry and its size.", "Satz 200 mit der Geometrie und ihren Maßen ergänzen.");
                remedies.push(match document.geometry.get(geometry) {
                    Some(held) => {
                        let bbox = &held.bbox;
                        let size = [bbox.max_x - bbox.min_x, bbox.max_y - bbox.min_y, bbox.max_z - bbox.min_z].map(|side| side.to_string());
                        record_insertion(product, &[vec![RecordFamilyId::R200.to_owned(), geometry.clone()], size.to_vec()].concat(), action)
                    }
                    None => Remedy::advisory(target, action),
                });
            }
            return remedies;
        }
        "title" => {
            return [("de", 2), ("en", 4)]
                .into_iter()
                .filter(|(locale, _)| !product.title.iter().any(|text| text.locale == *locale))
                .enumerate()
                .map(|(missing, (locale, field))| {
                    let language = semio_s_artifact_norm_vdi3805_checks::names::language_name(locale);
                    if let Some((row, _)) = product.title.iter().enumerate().filter(|(_, text)| !matches!(text.locale.as_str(), "de" | "en")).nth(missing) {
                        return Remedy::one_of(SubjectRef::new(id, format!("{path}[{row}].locale"), copy("Language of the title", "Sprache des Titels")), vec![locale.to_owned()], copy(format!("Set the language of this title to {}.", language.en), format!("Sprache dieses Titels auf {} setzen.", language.de)));
                    }
                    let action = copy(format!("Add the title in {}.", language.en), format!("Titel auf {} ergänzen.", language.de));
                    let native = product.records.iter().filter(|record| record.family.0 == RecordFamilyId::R700 && record_700_projects_title(product.sheet)).find_map(|record| record.fields.get(field)).filter(|held| !held.is_empty());
                    match native {
                        Some(text) => Remedy::insert(target.clone(), localized_row(locale, text), Quantity::new(QuantityKind::Dimensionless, 1.0), action),
                        None => Remedy::advisory(target.clone(), action),
                    }
                })
                .collect();
        }
        _ if leaf.starts_with("configuration.functionRefs[") => {
            relink(id, path.to_owned(), "", links.free_curves(document, product), name)
        }
        _ => match leaf.strip_suffix(".accessoryId").map(|row| (row, ".accessoryId")).or_else(|| leaf.strip_suffix(".componentId").map(|row| (row, ".componentId"))) {
            Some((row, field)) => relink(id, path.replace(leaf, row), field, other_products(&links.products, id), name),
            None => Remedy::advisory(target, copy("Import the complete supplier record.", "Vollständigen Herstellersatz importieren.")),
        },
    }]
}

/// 🔗️ Whether a structural error compares two entries of the document: the record count or a reference. Every other one is a rule of this program.
fn names_a_contradiction(path: &str) -> bool {
    [".recordCount", ".geometryRef", ".accessoryId", ".componentId"].iter().any(|leaf| path.ends_with(leaf)) || path.contains(".functionRefs[")
}

pub fn check_part1(document: &Vdi3805Snapshot) -> Vec<CheckResult> {
    let mut errors: Vec<(String, Vec<LocalizedCopy>)> = Vec::new();
    let mut places = BTreeMap::new();
    for issue in validate_structure(document).into_iter().filter(|issue| issue.severity == Severity::Error) {
        let place = *places.entry(issue.field.clone()).or_insert(errors.len());
        if place == errors.len() {
            errors.push((issue.field, Vec::new()));
        }
        errors[place].1.push(issue.message);
    }
    if errors.is_empty() {
        let check = CheckResult::assess("vdi3805.1.structure", part_label(1), clause("1", "4.1"), subject_dataset(), copy("Part 1 record structure", "Teil 1 Datensatzstruktur"))
            .status(CheckStatus::Pass)
            .annex(ANNEX)
            .explanation(copy("The record count and every reference agree, and the records and fields this program needs are present.", "Die Satzanzahl und alle Verweise stimmen, und die Sätze und Felder, die dieses Programm braucht, sind vorhanden."))
            .build();
        return vec![unsourced(check, "the mandatory records and their field counts", "die Pflichtsätze und ihre Feldanzahlen")];
    }
    let mut links = LinkTargets { products: document.catalog.products.iter().map(|product| product.id.clone()).collect(), curves: None };
    errors
        .into_iter()
        .map(|(path, messages)| {
            let slug = path.replace(['.', '/', '['], "-").replace(']', "");
            let text = |pick: fn(&LocalizedCopy) -> &String| messages.iter().map(|message| pick(message).as_str()).collect::<Vec<_>>().join(" ");
            let check = CheckResult::assess(format!("vdi3805.1.structure.{slug}"), part_label(1), clause("1", "4.1"), subject_dataset(), copy("Part 1 structural rule", "Teil-1-Strukturregel"))
                .utilization(Quantity::new(QuantityKind::Dimensionless, messages.len() as f64), Quantity::new(QuantityKind::Dimensionless, 1.0))
                .status(CheckStatus::Fail)
                .annex(ANNEX)
                .explanation(copy(text(|message| &message.en), text(|message| &message.de)));
            unsourced_unless(names_a_contradiction(&path), remedied(check, structure_remedies(document, &mut links, &path)).build(), "this rule for records and fields", "diese Regel für Sätze und Felder")
        })
        .collect()
}

#[path = "🚰️valve-radiator-and-pump-checks/🦀️.rs"]
mod valve_radiator_and_pump_checks;
use valve_radiator_and_pump_checks::*;

#[path = "🔥️heat-generator-and-operative-sheet-checks/🦀️.rs"]
mod heat_generator_and_operative_sheet_checks;
use heat_generator_and_operative_sheet_checks::*;

/// 🧩 Checks the component links of a system package.
/// See [VDI 3805 Blatt 100:2018-06, §1](https://www.vdi.de/fileadmin/pages/vdi_de/redakteure/richtlinien/inhaltsverzeichnisse/2810323.pdf).
fn check_system_component_references(product: &CatalogueProduct) -> CheckResult {
    let article = &product.id;
    let valid = !product.components.is_empty()
        && product.components.iter().all(|link| {
            let id = link.component_id.trim();
            !id.is_empty() && id != article.as_str()
        });
    let check = CheckResult::assess(
        format!("vdi3805.100.componentReferences.{article}"),
        part_label(100),
        clause("100", "1"),
        subject_product(product),
        copy("System component references", "Systemkomponentenreferenzen"),
    )
    .annex(ANNEX);
    if valid {
        return check.status(CheckStatus::Pass).explanation(copy(
            "The system declares references to its component products.",
            "Das System deklariert Referenzen auf seine Einzelprodukte.",
        )).build();
    }
    check.status(CheckStatus::Fail).explanation(copy(
        "The system needs component product references. Empty references and links to the system itself do not identify components.",
        "Das System benötigt Referenzen auf Einzelprodukte. Leere Referenzen und Selbstverweise identifizieren keine Komponenten.",
    )).remedy(Remedy::advisory(
        SubjectRef::new(article, product_path(article, "components"), copy("Component references", "Komponentenreferenzen")),
        copy("Add references to the separate component products.", "Referenzen auf die einzelnen Komponentenprodukte hinzufügen."),
    )).build()
}

fn unverified_sheet_records(product: &CatalogueProduct, section: &str) -> CheckResult {
    let sheet = product.sheet.0;
    CheckResult::assess(
        format!("vdi3805.{sheet}.recordSchema.{}", product.id),
        part_label(sheet),
        clause(&sheet.to_string(), section),
        subject_product(product),
        copy("Product-sheet record requirements", "Datensatzanforderungen des Produktblatts"),
    )
    .annex(ANNEX)
    .status(CheckStatus::UnverifiedBasis)
    .explanation(copy(
        "The product-sheet record definitions still need conformance verification.",
        "Die Datensatzdefinitionen des Produktblatts müssen noch auf Konformität geprüft werden.",
    ))
    .build()
}

pub fn check_sheet_product(document: &Vdi3805Snapshot, product: &CatalogueProduct) -> Vec<CheckResult> {
    let mut out = check_attributes_records_sync(product);
    match product.sheet.0 {
        2 => {
            let attrs = valve_attrs_from_product(product);
            out.extend(check_valve(document, product, &attrs));
            out.extend(check_published_fields(document, product, "p. 22"));
            if document.correction_as_of.key() >= 202210 && product.records.iter().any(|record| record.family.0 == "700") {
                out.push(CheckResult::assess(
                    format!("vdi3805.2.correctionBasis.{}", product.id), part_label(2), clause("2", "p. 22"), subject_product(product),
                    copy("Correction 02-0001 effective date", "Gültigkeitsdatum der Berichtigung 02-0001"),
                ).annex(ANNEX).status(CheckStatus::UnverifiedBasis).explanation(copy(
                    "The correction history states 1 November 2022; its individual header states 24 October 2022. Month-level assessment applies it from November; its October applicability needs confirmation.",
                    "Der Berichtigungsverlauf nennt den 1. November 2022, die Einzelüberschrift den 24. Oktober 2022. Die monatsgenaue Prüfung wendet sie ab November an; die Gültigkeit im Oktober ist zu klären.",
                )).build());
            }
            out.push(unverified_sheet_records(product, "5"));
        }
        6 => {
            let attrs = radiator_attrs_from_product(product);
            out.extend(check_radiator(product, &attrs));
            out.push(unverified_sheet_records(product, "5"));
        }
        4 => {
            let attrs = pump_attrs_from_product(product);
            out.extend(check_pump(document, product, &attrs));
            out.extend(check_published_fields(document, product, "p. 23"));
            if document.correction_as_of.key() >= 202108 && product.records.iter().any(|record| matches!(record.family.0.as_str(), "710.01" | "710.04" | "710.11" | "710.41")) {
                out.push(CheckResult::assess(
                    format!("vdi3805.4.correctionBasis.{}", product.id), part_label(4), clause("4", "5.2.3"), subject_product(product),
                    copy("Pump correction edition and dates", "Ausgabe und Daten der Pumpenberichtigungen"),
                ).annex(ANNEX).status(CheckStatus::UnverifiedBasis).explanation(copy(
                    "The correction bundle names Part 4:2021-04, while VDI identifies the final edition as 2021-02. Its 2022 correction headers and revision history also disagree on their start dates; checks use the history dates.",
                    "Das Berichtigungsdokument nennt Blatt 4:2021-04, während der VDI die endgültige Ausgabe mit 2021-02 angibt. Auch die Einzelüberschriften und der Änderungsverlauf nennen unterschiedliche Beginntermine für die Berichtigungen von 2022; die Prüfungen verwenden den Änderungsverlauf.",
                )).build());
            }
            out.push(unverified_sheet_records(product, "5"));
        }
        3 => {
            let attrs = heat_attrs_from_product(product);
            out.extend(check_heat_generator(product, &attrs));
            out.push(unverified_sheet_records(product, "5"));
        }
        18 | 20 | 21 => {
            out.extend(check_published_fields(document, product, "5"));
            if product.sheet.0 == 20 && product.records.iter().any(|record| record.family.0 == "100") {
                out.push(CheckResult::assess(format!("vdi3805.20.identityEncodingBasis.{}", product.id), part_label(20), clause("20", "4.2.1"), subject_product(product), copy("Storage identity interchange encoding", "Austauschkodierung der Speicheridentität"))
                    .annex(ANNEX).status(CheckStatus::UnverifiedBasis).explanation(copy("The current record 100 projection uses field 2 for manufacturer identity, while the published Part 20 correction describes that field as storage type. Manufacturer and article identity encoding has not been verified.", "Die aktuelle Satzart-100-Abbildung nutzt Feld 2 für die Herstelleridentität; die veröffentlichte Berichtigung zu Blatt 20 bezeichnet es als Speicherart. Die Kodierung der Hersteller- und Artikelidentität wurde nicht geprüft.")).build());
            }
            if product.sheet.0 == 18 && document.correction_as_of.key() >= 201309 {
                for (index, record) in product.records.iter().enumerate().filter(|(_, record)| record.family.0 == "710.02") {
                    if record.fields.get(5).is_some_and(|value| !value.trim().is_empty()) {
                        out.push(CheckResult::assess(format!("vdi3805.18.retainedFactor.{}.{index}", product.id), part_label(18), clause("18", "5.2.3"), subject_product(product), copy("Retained pipe-spacing factor", "Beibehaltener Verlegeabstandsfaktor"))
                            .annex(ANNEX).status(CheckStatus::Info).explanation(copy("Correction 18-0001 retains field 6 in the record layout but says not to use this correction factor.", "Berichtigung 18-0001 behält Feld 6 im Satzaufbau bei, gibt aber an, diesen Korrekturfaktor nicht mehr zu verwenden.")).build());
                    }
                }
                for (index, record) in product.records.iter().enumerate().filter(|(_, record)| record.family.0 == "710.07") {
                    if record.fields.get(13).is_some_and(|value| !value.trim().is_empty()) {
                        out.push(CheckResult::assess(format!("vdi3805.18.retainedRegisterFactor.{}.{index}", product.id), part_label(18), clause("18", "5.2.3"), subject_product(product), copy("Retained register correction factor", "Beibehaltener Registerkorrekturfaktor"))
                            .annex(ANNEX).status(CheckStatus::Info).explanation(copy("Correction 18-0004 retains field 14 in the record layout but says not to use this correction factor.", "Berichtigung 18-0004 behält Feld 14 im Satzaufbau bei, gibt aber an, diesen Korrekturfaktor nicht mehr zu verwenden.")).build());
                    }
                    if [16, 17].iter().any(|position| record.fields.get(*position).is_some_and(|value| !value.trim().is_empty())) {
                        out.push(CheckResult::assess(format!("vdi3805.18.registerReferenceBasis.{}.{index}", product.id), part_label(18), clause("18", "5.2.3"), subject_product(product), copy("Register reference basis", "Grundlage der Registerverweise"))
                            .annex(ANNEX).status(CheckStatus::UnverifiedBasis).explanation(copy("The pipe and image reference applicability and targets have not been verified.", "Anwendbarkeit und Ziele der Rohr- und Bildverweise wurden nicht geprüft.")).build());
                    }
                }
                for (index, _) in product.records.iter().enumerate().filter(|(_, record)| record.family.0 == "710.51") {
                    out.push(CheckResult::assess(format!("vdi3805.18.insulationReferenceBasis.{}.{index}", product.id), part_label(18), clause("18", "5.2.3"), subject_product(product), copy("Insulation reference applicability", "Anwendbarkeit der Dämmstoffverweise"))
                        .annex(ANNEX).status(CheckStatus::UnverifiedBasis).explanation(copy("The project-dependent applicability and targets of record 710.51 references have not been verified.", "Die projektabhängige Anwendbarkeit und die Ziele der Verweise in Satz 710.51 wurden nicht geprüft.")).build());
                }
                if document.correction_as_of.key() >= 201602 {
                    for (index, _) in product.records.iter().enumerate().filter(|(_, record)| record.family.0 == "710.21") {
                        let before_fix = document.correction_as_of.key() < 201610;
                        let message = if before_fix {
                            copy("Correction 18-0010 used field numbers later identified as incorrect; reference positions for this period are unverified.", "Berichtigung 18-0010 verwendete später als falsch bezeichnete Feldnummern; die Verweispositionen für diesen Zeitraum sind ungeprüft.")
                        } else {
                            copy("The referenced insulation and covering records and their applicability have not been verified.", "Die referenzierten Dämmungs- und Überdeckungsdatensätze und ihre Anwendbarkeit wurden nicht geprüft.")
                        };
                        out.push(CheckResult::assess(format!("vdi3805.18.performanceReferenceBasis.{}.{index}", product.id), part_label(18), clause("18", "5.2.3"), subject_product(product), copy("Performance reference basis", "Grundlage der Leistungsdatenverweise"))
                            .annex(ANNEX).status(CheckStatus::UnverifiedBasis).explanation(message).build());
                    }
                }
                if document.correction_as_of.key() >= 201904 {
                    for (index, _) in product.records.iter().enumerate().filter(|(_, record)| record.family.0 == "400" && record.fields.get(1).and_then(|value| value.trim().parse::<u8>().ok()) == Some(2)) {
                        out.push(CheckResult::assess(format!("vdi3805.18.electricPerformanceBasis.{}.{index}", product.id), part_label(18), clause("18", "5.2.1"), subject_product(product), copy("Electric floor-heating performance data", "Leistungsdaten elektrischer Fußbodenheizungen"))
                            .annex(ANNEX).status(CheckStatus::UnverifiedBasis).explanation(copy("Where required for calculation, performance data for freely laid electric floor heating have not been verified.", "Soweit für die Berechnung erforderlich, wurden Leistungsdaten frei verlegter elektrischer Fußbodenheizungen nicht geprüft.")).build());
                    }
                }
                for (index, _) in product.records.iter().enumerate().filter(|(_, record)| semio_s_artifact_norm_vdi3805_checks::part18_tga_scope(product.sheet.0, &record.family.0, document.correction_as_of.key())) {
                    out.push(CheckResult::assess(format!("vdi3805.18.tgaExtensionBasis.{}.{index}", product.id), part_label(18), clause("18", "5.2.4"), subject_product(product), copy("TGA number extension", "Erweiterung der TGA-Nummer"))
                        .annex(ANNEX).status(CheckStatus::UnverifiedBasis).explanation(copy("Correction 18-0009 does not require a TGA number. When one is used, it calls for extensions after position 53 for records 710.01, 710.07 and 710.09; their encoding and values have not been verified.", "Berichtigung 18-0009 verlangt keine TGA-Nummer. Wird eine verwendet, sind nach Stelle 53 Erweiterungen für die Satzarten 710.01, 710.07 und 710.09 vorgesehen; deren Kodierung und Werte wurden nicht geprüft.")).build());
                }
            }
            if product.sheet.0 == 20 && document.correction_as_of.key() >= 201901 {
                for (index, _) in product.records.iter().enumerate().filter(|(_, record)| semio_s_artifact_norm_vdi3805_checks::part20_connection_scope(product.sheet.0, &record.family.0, document.correction_as_of.key())) {
                    out.push(CheckResult::assess(format!("vdi3805.20.connectionDesignationBasis.{}.{index}", product.id), part_label(20), clause("20", "4.2.5"), subject_product(product), copy("Storage connection designations", "Anschlussbezeichnungen des Speichers"))
                        .annex(ANNEX).status(CheckStatus::UnverifiedBasis).explanation(copy("Correction 20-0013 adds ATWW (hot-water outlet), AFWS (freshwater station), ALS (charging system), and EHST (electric heater). The connection-field encoding and complete permitted designation set have not been verified.", "Berichtigung 20-0013 ergänzt ATWW (Warmwasseraustritt), AFWS (Frischwasserstation), ALS (Ladesystem) und EHST (Elektroheizstab). Feldkodierung und vollständige zulässige Kennungsliste wurden nicht geprüft.")).build());
                }
                for (index, record) in product.records.iter().enumerate().filter(|(_, record)| record.family.0 == "710.04") {
                    let present = |position: usize| record.fields.get(position - 1).is_some_and(|value| !value.trim().is_empty());
                    if present(5) && !present(4) {
                        out.push(CheckResult::assess(format!("vdi3805.20.orientationBasis.{}.{index}", product.id), part_label(20), clause("20", "5.2.3"), subject_product(product), copy("Supplementary heater length applicability", "Anwendbarkeit der Zusatzheizungslänge"))
                            .annex(ANNEX).status(CheckStatus::UnverifiedBasis).explanation(copy("Record 710.04 field 5 applies only for vertical orientation; field 4 is missing.", "Feld 5 des Satzes 710.04 gilt nur bei senkrechter Ausrichtung; Feld 4 fehlt.")).build());
                    }
                }
            }
            out.push(unverified_sheet_records(product, "5"));
        }
        22 => {
            out.extend(air_to_air_heat_pump::check_records(document, product));
            out.push(unverified_sheet_records(product, "5"));
        }
        23 => {
            out.extend(check_published_fields(document, product, "5.3.3"));
            out.push(unverified_sheet_records(product, "5"));
        }
        26 | 27 => {
            out.extend(check_published_fields(document, product, "5.2.3"));
            if product.sheet.0 == 27 && current_correction(document, 27, 202507) {
                out.push(CheckResult::assess(
                    format!("vdi3805.27.functionDeclarationBasis.{}", product.id), part_label(27), clause("27", "5.2.2"), subject_product(product),
                    copy("Corrected function declaration", "Berichtigte Funktionsdeklaration"),
                ).annex(ANNEX).status(CheckStatus::UnverifiedBasis).explanation(copy(
                    "For Part 27:2025-07, correction 27-0003 names function 1 PART27_Schraeganordnung with ordered parameters Winkel, Betriebsart, Korrektur and return CHARACTER(256). Parameter domains, calculation and results are not evaluated.",
                    "Für Blatt 27:2025-07 bezeichnet Berichtigung 27-0003 Funktion 1 als PART27_Schraeganordnung mit den geordneten Parametern Winkel, Betriebsart, Korrektur und Rückgabe CHARACTER(256). Parameterbereiche, Berechnung und Ergebnisse werden nicht geprüft.",
                )).build());
            }
            if product.records.iter().any(|record| part27_identity_scope(product.sheet.0, &record.family.0, document.correction_as_of.key())) {
                out.push(CheckResult::assess(
                    format!("vdi3805.27.identityEncodingBasis.{}", product.id), part_label(27), clause("27", "p. 6"), subject_product(product),
                    copy("Ceiling system identity interchange encoding", "Austauschkodierung der Deckenstrahlungsidentität"),
                ).annex(ANNEX).status(CheckStatus::UnverifiedBasis).explanation(copy(
                    "Correction 27-0001 describes record 100 field 2 as an equipment-type index; the native importer currently projects that field as manufacturer identity. The complete manufacturer and article hierarchy remains unverified.",
                    "Berichtigung 27-0001 bezeichnet Feld 2 der Satzart 100 als Geräteartindex; der native Import bildet es derzeit als Herstelleridentität ab. Die vollständige Hersteller- und Artikelhierarchie bleibt ungeprüft.",
                )).build());
            }
            if product.sheet.0 == 27 && document.correction_as_of.key() >= 202507 && product.records.iter().any(|record| record.family.0 == "710.31" && record.fields.get(8).is_some_and(|value| !value.trim().is_empty())) {
                out.push(CheckResult::assess(
                    format!("vdi3805.27.retiredWidthBasis.{}", product.id), part_label(27), clause("27", "5.2.3"), subject_product(product),
                    copy("Retired collector width", "Entfallene Sammlerbreite"),
                ).annex(ANNEX).status(CheckStatus::UnverifiedBasis).explanation(copy(
                    "Correction 27-0006 marks the renumbered width field 9 as not for use. A populated value is preserved; whether downstream software uses it has not been assessed.",
                    "Berichtigung 27-0006 kennzeichnet das umnummerierte Breitenfeld 9 als nicht zu verwenden. Ein vorhandener Wert bleibt erhalten; seine Verwendung durch andere Software wurde nicht geprüft.",
                )).build());
            }
            if product.sheet.0 == 27 && document.correction_as_of.key() >= 202507 && product.records.iter().any(|record| record.family.0 == "710.03") {
                out.push(CheckResult::assess(
                    format!("vdi3805.27.connectionBasis.{}", product.id), part_label(27), clause("27", "5.2.3"), subject_product(product),
                    copy("Connection variant code and pipe-count relationship", "Anschlussvariantenkennzahl und Rohrzahlbeziehung"),
                ).annex(ANNEX).status(CheckStatus::UnverifiedBasis).explanation(copy(
                    "Correction 27-0005 mentions code 5 in its comment but lists code 99 in its replacement table. Code 5 is not assessed; confirm its meaning with the supplier. The recommended relationship to the pipe count in record 700 is not assessed.",
                    "Berichtigung 27-0005 nennt Kennzahl 5 im Kommentar, aber Kennzahl 99 in der Ersatztabelle. Kennzahl 5 wird nicht bewertet; ihre Bedeutung ist mit dem Hersteller zu klären. Die empfohlene Beziehung zur Rohrzahl in Satzart 700 wird nicht geprüft.",
                )).build());
            }
            out.push(unverified_sheet_records(product, "5"));
        }
        29 => {
            out.extend(check_retired_pipe_records(document, product));
            out.extend(disclose_part29_functions(document, product));
            out.extend(check_published_fields(document, product, "5.2.3"));
            out.push(unverified_sheet_records(product, "5"));
        }
        32 => {
            out.extend(check_published_fields(document, product, "p. 21"));
            out.push(unverified_sheet_records(product, "5"));
        }
        5 => {
            out.extend(check_published_fields(document, product, "5.2.3"));
            out.push(unverified_sheet_records(product, "5"));
        }
        24 => {
            out.extend(check_published_fields(document, product, "5"));
            out.push(unverified_sheet_records(product, "5"));
        }
        7 | 9 | 10 | 16 | 19 | 28 | 33..=38 | 40..=43 => out.push(unverified_sheet_records(product, "5")),
        17 => out.push(unverified_sheet_records(product, "4.2")),
        8 | 60 | 65 | 66 => out.push(unverified_sheet_records(product, "4")),
        53 | 61..=64 => out.push(unverified_sheet_records(product, "1")),
        100 => {
            out.push(check_system_component_references(product));
            out.push(unverified_sheet_records(product, "5"));
        }
        sheet => {
            out.extend(check_operative_sheet(document, product));
            let status = SHEET_ENTRIES.iter().find(|entry| entry.id.0 == sheet).map_or(SchemaStatus::Reserved, |entry| entry.status);
            if !matches!(status, SchemaStatus::Reserved | SchemaStatus::HistoricalProposal) {
                out.push(unverified_sheet_records(product, "4"));
            }
        }
    }
    out.extend(correction_disclosures::check_records(document, product));
    out.extend(check_edition_choice(document, product));
    if !attribute_kind_fits(product) {
        let attributes = product_path(&product.id, "configuration.attributes.");
        for check in out.iter_mut().filter(|check| check.remedies.iter().any(|remedy| remedy.target.path.starts_with(&attributes))) {
            check.remedies = attribute_kind_remedies(product);
        }
    }
    out
}
//#endregion 🔖️ComplianceReport
