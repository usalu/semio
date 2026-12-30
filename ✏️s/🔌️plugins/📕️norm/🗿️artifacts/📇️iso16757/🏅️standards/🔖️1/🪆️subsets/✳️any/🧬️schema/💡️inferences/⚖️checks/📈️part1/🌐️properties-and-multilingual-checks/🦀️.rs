//! 🌐️ ISO 16757-1 group dictionary subjects, multilingual texts, required properties, property values, units and variant domains.

use super::*;

pub(super) fn check_group_dictionary_subjects(catalogue: &Catalogue, dictionary: &semio_s_artifact_norm_iso16757_model::part_4::Dictionary, report: &mut CheckReport) {
    let subject_ids: BTreeSet<_> = dictionary.subjects.iter().map(|s| s.id.clone()).collect();
    for group in &catalogue.product_groups {
        if let Some(sid) = &group.dictionary_subject_id {
            let path = format!("catalogue.productGroups[id={}].dictionarySubjectId", group.id);
            if subject_ids.contains(sid) {
                report.push(assess(
                    format!("iso16757.1.5.groupSubject.{}", group.id),
                    "1",
                    "3.7",
                    subject(&group.id, path, &group.names.preferred.text, &group.names.preferred.text),
                    copy("Product group dictionary subject", "Produktgruppen-Wörterbuchsubjekt"),
                    copy(
                        format!("Group '{}' refers to dictionary subject '{sid}', which exists.", group.id),
                        format!("Gruppe '{}' verweist auf Wörterbuch-Subjekt '{sid}', das vorhanden ist.", group.id),
                    ),
                    CheckStatus::Pass,
                    q_dim(1.0),
                    q_dim(1.0),
                    Vec::new(),
                ));
            } else {
                report.push(fail(
                    format!("iso16757.1.5.groupSubject.{}", group.id),
                    "1",
                    "3.7",
                    subject(&group.id, path.clone(), &group.names.preferred.text, &group.names.preferred.text),
                    copy("Product group dictionary subject", "Produktgruppen-Wörterbuchsubjekt"),
                    copy(
                        format!("Group '{}' refers to dictionary subject '{sid}', which is unknown.", group.id),
                        format!("Gruppe '{}' verweist auf Wörterbuch-Subjekt '{sid}', das unbekannt ist.", group.id),
                    ),
                    vec![Remedy::one_of(
                        subject(&group.id, path, &group.names.preferred.text, &group.names.preferred.text),
                        subject_ids.iter().cloned().collect(),
                        copy("Choose an existing dictionary subject.", "Ein vorhandenes Wörterbuch-Subjekt wählen."),
                    )],
                ));
            }
        }
    }
}

pub(super) fn check_multilingual(catalogue: &Catalogue, required: &[String], report: &mut CheckReport) {
    let mut named: Vec<(String, String, &semio_s_artifact_norm_iso16757_model::Names)> = Vec::new();
    named.push(("catalogue".into(), "catalogue.metadata.names".into(), &catalogue.metadata.names));
    named.push((catalogue.manufacturer.id.clone(), "catalogue.manufacturer.names".into(), &catalogue.manufacturer.names));
    for (_i, g) in catalogue.product_groups.iter().enumerate() {
        named.push((g.id.clone(), format!("catalogue.productGroups[id={}].names", g.id), &g.names));
    }
    for (_i, c) in catalogue.product_classes.iter().enumerate() {
        named.push((c.id.clone(), format!("catalogue.productClasses[id={}].names", c.id), &c.names));
    }
    for (_i, s) in catalogue.product_series.iter().enumerate() {
        named.push((s.id.clone(), format!("catalogue.productSeries[id={}].names", s.id), &s.names));
    }
    for (_i, p) in catalogue.products.iter().enumerate() {
        named.push((p.id.clone(), format!("catalogue.products[id={}].names", p.id), &p.names));
    }
    for (_i, d) in catalogue.property_definitions.iter().enumerate() {
        named.push((d.id.clone(), format!("catalogue.propertyDefinitions[id={}].names", d.id), &d.names));
    }

    let mut missing_count = 0u32;
    let mut without_language = Vec::new();
    for (id, path, names) in named {
        let entries = std::iter::once((format!("{path}.preferred"), &names.preferred)).chain(names.alternatives.iter().enumerate().map(|(index, name)| (format!("{path}.alternatives[{index}]"), name)));
        without_language.extend(entries.filter(|(_, name)| name.locale.trim().is_empty()).map(|(path, _)| subject(&id, format!("{path}.locale"), "Language of the name", "Sprache des Namens")));
        let missing = names_cover(names, required);
        if missing.is_empty() {
            continue;
        }
        missing_count += 1;
        for locale in missing {
            report.push(fail(
                format!("iso16757.1.5.1.name.{id}.{locale}"),
                "1",
                "3.1",
                subject(&id, path.clone(), names.preferred.text.clone(), names.preferred.text.clone()),
                copy("Multilingual name coverage", "Mehrsprachige Namensabdeckung"),
                copy(
                    format!("Entity '{id}' lacks a name in required language '{locale}' (catalogue declares: {}).", quoted(required)),
                    format!("Entität '{id}' hat keinen Namen in der geforderten Sprache '{locale}' (Katalog fordert: {}).", quoted(required)),
                ),
                {
                    let label = &names.preferred.text;
                    let spare = |name: &semio_s_plugin_norm_compliance::LocalizedText| !required.contains(&name.locale) && !name.text.trim().is_empty();
                    let written = std::iter::once((format!("{path}.preferred"), &names.preferred)).chain(names.alternatives.iter().enumerate().map(|(index, name)| (format!("{path}.alternatives[{index}]"), name)));
                    let mut remedies: Vec<Remedy> = written.filter(|(_, name)| spare(name)).map(|(place, name)| Remedy::one_of(
                        subject(&id, format!("{place}.locale"), label.clone(), label.clone()),
                        vec![locale.clone()],
                        copy(format!("Set the language of the name '{}' to '{locale}' if it is written in it.", name.text), format!("Die Sprache des Namens '{}' auf '{locale}' setzen, wenn er in ihr geschrieben ist.", name.text)),
                    )).collect();
                    remedies.push(Remedy::advisory(
                        subject(&id, format!("{path}.alternatives"), label.clone(), label.clone()),
                        copy(format!("Enter a name of '{id}' in the language '{locale}'."), format!("Einen Namen von '{id}' in der Sprache '{locale}' eingeben.")),
                    ));
                    remedies
                },
            ));
        }
    }
    if !without_language.is_empty() {
        report.push(open("iso16757.1.5.1.names", "1", "3.1", copy("Multilingual name coverage", "Mehrsprachige Namensabdeckung"), &without_language));
    } else if missing_count == 0 {
        report.push(pass(
            "iso16757.1.5.1.names",
            "1",
            "3.1",
            catalogue_subject(),
            copy("Multilingual name coverage", "Mehrsprachige Namensabdeckung"),
            copy(
                format!("All named catalogue entities cover required languages ({}).", quoted(required)),
                format!("Alle benannten Katalogentitäten decken die geforderten Sprachen ab ({}).", quoted(required)),
            ),
        ));
    }
}

fn product_class<'a>(catalogue: &'a Catalogue, product: &Product) -> Option<&'a semio_s_artifact_norm_iso16757_model::part_1::ProductClass> {
    let series = catalogue.product_series.iter().find(|s| s.id == product.series_id)?;
    catalogue.product_classes.iter().find(|c| c.id == series.class_id)
}

/// 🧾️ The property values of a product and its variants with the path they are edited at.
fn property_values_of(product: &Product) -> impl Iterator<Item = (String, &semio_s_artifact_norm_iso16757_model::part_1::PropertyValue)> {
    let base = format!("catalogue.products[id={}]", product.id);
    let own = base.clone();
    let shared = product.static_properties.iter().enumerate().map(move |(index, property)| (format!("{own}.staticProperties[{index}].value"), property));
    shared.chain(product.variants.iter().flat_map(move |variant| {
        let base = format!("{base}.variants[id={}]", variant.id);
        variant.property_values.iter().enumerate().map(move |(index, property)| (format!("{base}.propertyValues[{index}].value"), property))
    }))
}

pub(super) fn check_required_properties(catalogue: &Catalogue, report: &mut CheckReport) {
    let mut checked = 0u32;
    let mut failed = 0u32;
    let mut undecided = 0u32;
    for (_pi, product) in catalogue.products.iter().enumerate() {
        let Some(class) = product_class(catalogue, product) else {
            continue;
        };
        for req in &class.required_property_ids {
            checked += 1;
            let on_product = product.static_properties.iter().any(|pv| &pv.definition_id == req);
            let missing_variants: Vec<&str> = product
                .variants
                .iter()
                .filter(|v| !on_product && v.property_values.iter().all(|pv| &pv.definition_id != req))
                .map(|v| v.id.as_str())
                .collect();
            if !on_product && (product.variants.is_empty() || !missing_variants.is_empty()) {
                failed += 1;
                let variant_hint = if missing_variants.is_empty() {
                    copy("product.staticProperties", "product.staticProperties")
                } else {
                    copy(format!("the variants {}", quoted(&missing_variants)), format!("den Varianten {}", quoted(&missing_variants)))
                };
                report.push(fail(
                    format!("iso16757.1.5.2.required.{}.{}", product.id, req),
                    "1",
                    "9.1",
                    subject(&product.id, format!("catalogue.products[id={}].staticProperties", product.id), &product.names.preferred.text, &product.names.preferred.text),
                    copy("Required class property", "Erforderliche Klasseneigenschaft"),
                    copy(
                        format!("Product '{}' (class '{}') is missing required property '{}'.", product.id, class.id, req),
                        format!("Produkt '{}' (Klasse '{}') fehlt die erforderliche Eigenschaft '{}'.", product.id, class.id, req),
                    ),
                    vec![Remedy {
                        target: subject(&product.id, format!("catalogue.products[id={}].staticProperties", product.id), &product.names.preferred.text, &product.names.preferred.text),
                        current: q_dim(0.0),
                        required: q_dim(1.0),
                        bound: RemedyBound::OneOf,
                        options: vec![req.clone()],
                        action: copy(
                            format!("Add a value of property '{req}' on {}.", variant_hint.en),
                            format!("Einen Wert der Eigenschaft '{req}' an {} ergänzen.", variant_hint.de),
                        ),
                        applicable: false,
                    }],
                ));
                continue;
            }
            let blank: Vec<SubjectRef> = property_values_of(product)
                .filter(|(_, property)| &property.definition_id == req && value_missing(&property.value))
                .map(|(path, _)| subject(&product.id, path, format!("Value of property '{req}'"), format!("Wert der Eigenschaft '{req}'")))
                .collect();
            if !blank.is_empty() {
                undecided += 1;
                report.push(open(format!("iso16757.1.5.2.required.{}.{}", product.id, req), "1", "9.1", copy("Required class property", "Erforderliche Klasseneigenschaft"), &blank));
            }
        }
    }
    if checked == 0 {
        report.push(na(
            "iso16757.1.5.2.required",
            "1",
            "9.1",
            catalogue_subject(),
            copy("Required class property", "Erforderliche Klasseneigenschaft"),
            copy("No product belongs to a class with required properties: 0 required properties (0 = none).", "Kein Produkt gehört zu einer Klasse mit erforderlichen Eigenschaften: 0 erforderliche Eigenschaften (0 = keine)."),
        ));
    } else if failed == 0 && undecided == 0 {
        report.push(pass(
            "iso16757.1.5.2.required",
            "1",
            "9.1",
            catalogue_subject(),
            copy("Required class property", "Erforderliche Klasseneigenschaft"),
            copy(
                format!("Every property the classes require has a value. Number of values: {checked}."),
                format!("Jede von den Klassen verlangte Eigenschaft hat einen Wert. Anzahl der Werte: {checked}."),
            ),
        ));
    }
}

pub(super) fn check_property_values(catalogue: &Catalogue, dictionary: &semio_s_artifact_norm_iso16757_model::part_4::Dictionary, report: &mut CheckReport) {
    let mut checked = 0u32;
    let mut failed = 0u32;
    let mut undecided = 0u32;
    let mut zeros: Vec<(String, String)> = Vec::new();
    for at in recorded_values(catalogue) {
        let (scope, def_id, value, LocalizedCopy { en: on, de: bei }) = (&at.scope, at.definition_id, at.value, &at.place);
        checked += 1;
        let Some(def) = def_by_id(catalogue, &def_id) else {
            failed += 1;
            report.push(fail(
                format!("iso16757.1.5.3.unknownDef.{}.{}", scope, def_id),
                "1",
                "9.1",
                at.owner.clone(),
                copy("Property definition resolvable", "Eigenschaftsdefinition auflösbar"),
                copy(
                    format!("Property value on {on} references unknown definition '{def_id}'."),
                    format!("Eigenschaftswert bei {bei} verweist auf unbekannte Definition '{def_id}'."),
                ),
                vec![Remedy::one_of(
                    subject(&at.owner.entity_id, at.path.strip_suffix(".value").map_or_else(|| at.path.clone(), |entry| format!("{entry}.definitionId")), "Property definition", "Eigenschaftsdefinition"),
                    if at.path.ends_with(".value") { catalogue.property_definitions.iter().map(|d| d.id.clone()).collect() } else { Vec::new() },
                    copy(
                        format!("Choose an existing property definition or create '{def_id}'."),
                        format!("Eine vorhandene Eigenschaftsdefinition wählen oder '{def_id}' anlegen."),
                    ),
                )],
            ));
            continue;
        };

        if !quantity_dimension_ok(value, def) {
            failed += 1;
            report.push(fail(
                format!("iso16757.1.5.3.unit.{}.{}", scope, def_id),
                "1",
                "9.1",
                at.owner.clone(),
                copy("Property unit / dimension", "Eigenschaftseinheit / Dimension"),
                copy(
                    format!("Value of property '{def_id}' on {on} does not match the definition unit/dimension."),
                    format!("Wert der Eigenschaft '{def_id}' bei {bei} entspricht nicht der Definitions-Einheit/Dimension."),
                ),
                vec![Remedy {
                    target: at.owner.clone(),
                    current: q_dim(0.0),
                    required: q_dim(1.0),
                    bound: RemedyBound::OneOf,
                    options: Vec::new(),
                    action: copy(
                        format!("Provide a quantity in the unit of the property '{def_id}' ({}).", def.unit.as_ref().map_or("no unit entered", |unit| unit.symbol.as_str())),
                        format!("Eine Größe in der Einheit der Eigenschaft '{def_id}' angeben ({}).", def.unit.as_ref().map_or("keine Einheit eingetragen", |unit| unit.symbol.as_str())),
                    ),
                    applicable: true,
                }],
            ));
        }

        if value_missing(value) {
            undecided += 1;
            let field = subject(&at.owner.entity_id, at.path.clone(), format!("Value of property '{def_id}'"), format!("Wert der Eigenschaft '{def_id}'"));
            report.push(open(format!("iso16757.1.5.3.values.{scope}.{def_id}"), "1", "9.1", copy("Property value conformance", "Eigenschaftswert-Konformität"), &[field]));
            continue;
        }
        if value_zero(value) {
            zeros.push((format!("property '{def_id}' ({on})"), format!("Eigenschaft '{def_id}' ({bei})")));
        }

        let property = def.dictionary_property_id.as_ref().and_then(|id| semio_s_artifact_norm_iso16757_checks_common::part_libraries::part_4::resolve_property(dictionary, id));
        match property.map(|property| limit_rows(&at, def, property)) {
            Some(Ok(rows)) => {
                failed += rows.len() as u32;
                rows.into_iter().for_each(|row| report.push(row));
            }
            Some(Err(row)) => {
                undecided += 1;
                report.push(row);
            }
            None => {}
        }
    }

    if checked == 0 {
        report.push(na(
            "iso16757.1.5.3.values",
            "1",
            "9.1",
            catalogue_subject(),
            copy("Property value conformance", "Eigenschaftswert-Konformität"),
            copy("No product property values to validate.", "Keine Produkteigenschaftswerte zu prüfen."),
        ));
    } else if failed == 0 && undecided == 0 {
        let note = if zeros.is_empty() { copy("", "") } else { { let (en, de): (Vec<_>, Vec<_>) = zeros.into_iter().unzip(); copy(format!(" Entered as 0 (0 = none): {}.", en.join(", ")), format!(" Als 0 eingegeben (0 = keine): {}.", de.join(", "))) } };
        report.push(pass(
            "iso16757.1.5.3.values",
            "1",
            "9.1",
            catalogue_subject(),
            copy("Property value conformance", "Eigenschaftswert-Konformität"),
            copy(
                format!("Every property value fits its definition and the dictionary constraints. Number of values: {checked}.{}", note.en),
                format!("Jeder Eigenschaftswert passt zu seiner Definition und den Wörterbuchbeschränkungen. Anzahl der Werte: {checked}.{}", note.de),
            ),
        ));
    }
}

pub(super) fn check_property_definition_units(catalogue: &Catalogue, dictionary: &semio_s_artifact_norm_iso16757_model::part_4::Dictionary, report: &mut CheckReport) {
    for def in &catalogue.property_definitions {
        let path = format!("catalogue.propertyDefinitions[id={}]", def.id);
        if let Some(dict_prop_id) = &def.dictionary_property_id {
            let link_path = format!("{path}.dictionaryPropertyId");
            let resolved_idx = dictionary
                .properties
                .iter()
                .position(|p| p.id == *dict_prop_id)
                .map(|i| (i + 1) as f64);
            let resolved = resolved_idx.is_some();
            if resolved {
                let ordinal = resolved_idx.unwrap_or(1.0);
                report.push(assess(
                    format!("iso16757.1.5.3.dictProp.{}", def.id),
                    "1",
                    "3.7",
                    subject(&def.id, link_path, &def.names.preferred.text, &def.names.preferred.text),
                    copy("Dictionary property link", "Wörterbuch-Eigenschaftsverknüpfung"),
                    copy(
                        format!("Property definition '{}' links to dictionary property '{}', entry {ordinal} of the dictionary.", def.id, dict_prop_id),
                        format!("Eigenschaftsdefinition '{}' ist mit Wörterbucheigenschaft '{}' verknüpft, Eintrag {ordinal} des Wörterbuchs.", def.id, dict_prop_id),
                    ),
                    CheckStatus::Pass,
                    q_dim(ordinal),
                    q_dim(1.0),
                    Vec::new(),
                ));
            } else {
                report.push(assess(
                    format!("iso16757.1.5.3.dictProp.{}", def.id),
                    "1",
                    "3.7",
                    subject(&def.id, link_path.clone(), &def.names.preferred.text, &def.names.preferred.text),
                    copy("Dictionary property link", "Wörterbuch-Eigenschaftsverknüpfung"),
                    copy(
                        format!("Property definition '{}' links to missing dictionary property '{}'.", def.id, dict_prop_id),
                        format!("Eigenschaftsdefinition '{}' verweist auf fehlende Wörterbucheigenschaft '{}'.", def.id, dict_prop_id),
                    ),
                    CheckStatus::Fail,
                    q_dim(0.0),
                    q_dim(1.0),
                    vec![Remedy::one_of(
                        subject(&def.id, link_path, &def.names.preferred.text, &def.names.preferred.text),
                        dictionary.properties.iter().map(|p| p.id.clone()).collect(),
                        copy(
                            format!("Choose an existing dictionary property or create '{}'.", dict_prop_id),
                            format!("Eine vorhandene Wörterbucheigenschaft wählen oder '{}' anlegen.", dict_prop_id),
                        ),
                    )],
                ));
            }
        }
        if def.data_type.trim().is_empty() {
            report.push(fail(
                format!("iso16757.1.6.dataType.{}", def.id),
                "1",
                "9.1",
                subject(&def.id, format!("{path}.dataType"), &def.names.preferred.text, &def.names.preferred.text),
                copy("Property data type", "Eigenschafts-Datentyp"),
                copy(
                    format!("The data type of property '{0}' must not be empty.", def.id),
                    format!("Der Datentyp der Eigenschaft '{0}' darf nicht leer sein.", def.id),
                ),
                vec![Remedy::one_of(
                    subject(&def.id, format!("{path}.dataType"), &def.names.preferred.text, &def.names.preferred.text),
                    vec!["decimal".into(), "quantity".into(), "integer".into(), "text".into()],
                    copy("Choose a data type for the property.", "Einen Datentyp für die Eigenschaft wählen."),
                )],
            ));
        } else {
            let score = controlled_ordinal(&def.data_type, &["decimal", "quantity", "integer", "text", "boolean", "controlled"]);
            let place = place_note(score);
            report.push(assess(
                format!("iso16757.1.6.dataType.{}", def.id),
                "1",
                "9.1",
                subject(&def.id, format!("{path}.dataType"), &def.names.preferred.text, &def.names.preferred.text),
                copy("Property data type", "Eigenschafts-Datentyp"),
                copy(
                    format!("The data type of property '{}' is '{}'.{}", def.id, def.data_type, place.en),
                    format!("Der Datentyp der Eigenschaft '{}' ist '{}'.{}", def.id, def.data_type, place.de),
                ),
                CheckStatus::Pass,
                q_dim(score),
                q_dim(1.0),
                Vec::new(),
            ));
        }
        const KINDS: [&str; 4] = ["static", "dynamic", "selection", "external"];
        let kind = match def.kind {
            semio_s_artifact_norm_iso16757_model::part_1::PropertyKind::Static => KINDS[0],
            semio_s_artifact_norm_iso16757_model::part_1::PropertyKind::Dynamic => KINDS[1],
            semio_s_artifact_norm_iso16757_model::part_1::PropertyKind::Selection => KINDS[2],
            semio_s_artifact_norm_iso16757_model::part_1::PropertyKind::External => KINDS[3],
        };
        let score = controlled_ordinal(kind, &KINDS);
        let (label, place) = (choice(helpers::PROPERTY_KIND_ROWS, kind), place_note(score));
        report.push(assess(
            format!("iso16757.1.6.kind.{}", def.id),
            "1",
            "5",
            subject(&def.id, format!("{path}.kind"), &def.names.preferred.text, &def.names.preferred.text),
            copy("Property kind", "Eigenschaftsart"),
            copy(
                format!("The kind of property '{}' is {}.{}", def.id, label.en, place.en),
                format!("Die Art der Eigenschaft '{}' ist {}.{}", def.id, label.de, place.de),
            ),
            CheckStatus::Pass,
            q_dim(score),
            q_dim(KINDS.len() as f64),
            Vec::new(),
        ));
        let max_v = def.cardinality.max.unwrap_or(u32::MAX) as f64;
        let min_v = def.cardinality.min as f64;
        if min_v > max_v {
            report.push(fail(
                format!("iso16757.1.6.cardinality.{}", def.id),
                "1",
                "9.1",
                subject(&def.id, format!("{path}.cardinality.min"), &def.names.preferred.text, &def.names.preferred.text),
                copy("Property cardinality", "Eigenschafts-Kardinalität"),
                copy(
                    format!("Property '{}' cardinality min ({}) exceeds max.", def.id, def.cardinality.min),
                    format!("Eigenschaft '{}' Kardinalität min ({}) überschreitet max.", def.id, def.cardinality.min),
                ),
                vec![Remedy {
                    target: subject(&def.id, format!("{path}.cardinality.min"), &def.names.preferred.text, &def.names.preferred.text),
                    current: q_dim(min_v),
                    required: q_dim(max_v.min(min_v)),
                    bound: RemedyBound::AtMost,
                    options: Vec::new(),
                    action: copy("Lower the smallest or raise the largest number of values.", "Die kleinste Anzahl der Werte senken oder die größte erhöhen."),
                    applicable: true,
                }],
            ));
        } else if def.cardinality.max == Some(0) {
            let field = subject(&def.id, format!("{path}.cardinality.max"), "Largest number of values", "Größte Anzahl der Werte");
            report.push(confirm(format!("iso16757.1.6.cardinality.{}", def.id), "1", "9.1", copy("Property cardinality", "Eigenschafts-Kardinalität"), &[field]));
        } else {
            let note = zero_note(def.cardinality.min == 0);
            report.push(assess(
                format!("iso16757.1.6.cardinality.{}", def.id),
                "1",
                "9.1",
                subject(&def.id, format!("{path}.cardinality.min"), &def.names.preferred.text, &def.names.preferred.text),
                copy("Property cardinality", "Eigenschafts-Kardinalität"),
                copy(
                    format!("Property '{}' cardinality [{min_v}{}, {max_v}] is ordered; the value shown is the width of the range.", def.id, note.en),
                    format!("Eigenschaft '{}' Kardinalität [{}{}; {}] ist geordnet; der gezeigte Wert ist die Breite des Bereichs.", def.id, semio_s_plugin_norm_compliance::german_number(format_args!("{min_v}")), note.de, semio_s_plugin_norm_compliance::german_number(format_args!("{max_v}"))),
                ),
                CheckStatus::Pass,
                q_dim(range_width(Some(min_v), def.cardinality.max.map(f64::from))),
                q_dim(0.0),
                Vec::new(),
            ));
        }
        if let Some(unit) = &def.unit {
            let dim_score: f64 = [unit.dimension.length, unit.dimension.mass, unit.dimension.time, unit.dimension.temperature].map(|exponent| f64::from(exponent).abs()).iter().sum();
            let symbol_missing = unit.symbol.trim().is_empty();
            if symbol_missing || !(unit.si_factor.is_finite() && unit.si_factor > 0.0) {
                let field = if symbol_missing { "symbol" } else { "siFactor" };
                report.push(fail(
                    format!("iso16757.1.6.unit.{}", def.id),
                    "1",
                    "9.1",
                    subject(&def.id, format!("{path}.unit.{field}"), &def.names.preferred.text, &def.names.preferred.text),
                    copy("Property unit", "Eigenschafts-Einheit"),
                    copy(
                        format!("The unit of property '{}' needs a symbol and a factor to SI greater than 0 (Part 1 §9.1 / Part 4 §4.5).", def.id),
                        format!("Die Einheit der Eigenschaft '{}' braucht ein Einheitenzeichen und einen Umrechnungsfaktor zur SI-Einheit größer als 0 (Teil 1 §9.1 / Teil 4 §4.5).", def.id),
                    ),
                    vec![Remedy {
                        target: subject(&def.id, format!("{path}.unit.{field}"), &def.names.preferred.text, &def.names.preferred.text),
                        current: q_dim(unit.si_factor),
                        required: q_dim(1.0),
                        bound: RemedyBound::OneOf,
                        options: Vec::new(),
                        action: copy("Enter the unit symbol and a factor to SI greater than 0.", "Einheitenzeichen und einen Umrechnungsfaktor zur SI-Einheit größer als 0 eingeben."),
                        applicable: false,
                    }],
                ));
            } else {
                report.push(assess(
                    format!("iso16757.1.6.unit.{}", def.id),
                    "1",
                    "9.1",
                    subject(&def.id, format!("{path}.unit.siFactor"), &def.names.preferred.text, &def.names.preferred.text),
                    copy("Property unit", "Eigenschafts-Einheit"),
                    copy(
                        format!("Unit '{}' of property '{}' has the factor {} to SI, and its dimension exponents add up to {dim_score}; the value shown is the sum of both.", unit.symbol, def.id, unit.si_factor),
                        format!("Einheit '{}' der Eigenschaft '{}' hat den Umrechnungsfaktor {} zur SI-Einheit, ihre Dimensionsexponenten ergeben zusammen {}; der gezeigte Wert ist die Summe von beiden.", unit.symbol, def.id, semio_s_plugin_norm_compliance::german_number(unit.si_factor), semio_s_plugin_norm_compliance::german_number(format_args!("{dim_score}"))),
                    ),
                    CheckStatus::Pass,
                    q_dim(unit.si_factor + dim_score * 1.0),
                    q_dim(unit.si_factor + dim_score * 1.0),
                    Vec::new(),
                ));
                let score = controlled_ordinal(&unit.symbol, &["m", "mm", "cm", "kg", "g", "s", "K", "Pa", "bar", "W", "m3", "l", "-"]);
                let place = place_note(score);
                report.push(assess(
                    format!("iso16757.1.6.unitSymbol.{}", def.id),
                    "1",
                    "9.1",
                    subject(&def.id, format!("{path}.unit.symbol"), &def.names.preferred.text, &def.names.preferred.text),
                    copy("Property unit symbol", "Eigenschafts-Einheitssymbol"),
                    copy(
                        format!("The unit symbol of property '{}' is '{}'.{}", def.id, unit.symbol, place.en),
                        format!("Das Einheitenzeichen der Eigenschaft '{}' ist '{}'.{}", def.id, unit.symbol, place.de),
                    ),
                    CheckStatus::Pass,
                    q_dim(score),
                    q_dim(1.0),
                    Vec::new(),
                ));
                report.push(assess(
                    format!("iso16757.1.6.unitSiFactor.{}", def.id),
                    "1",
                    "9.1",
                    subject(&def.id, format!("{path}.unit.siFactor"), &def.names.preferred.text, &def.names.preferred.text),
                    copy("Property SI factor", "Eigenschafts-SI-Faktor"),
                    copy(
                        format!("The unit of property '{}' has the factor {} to SI.", def.id, unit.si_factor),
                        format!("Die Einheit der Eigenschaft '{}' hat den Umrechnungsfaktor {} zur SI-Einheit.", def.id, semio_s_plugin_norm_compliance::german_number(unit.si_factor)),
                    ),
                    CheckStatus::Pass,
                    q_dim(unit.si_factor),
                    q_dim(unit.si_factor),
                    Vec::new(),
                ));
                if dimension_missing(unit) {
                    let field = subject(&def.id, format!("{path}.unit.dimension"), "Dimension exponents of the unit", "Dimensionsexponenten der Einheit");
                    report.push(open(format!("iso16757.1.6.unitDim.{}", def.id), "1", "9.1", copy("Property unit dimension", "Eigenschafts-Einheitsdimension"), &[field]));
                    continue;
                }
                for (axis, value, path_suffix) in [
                    ("length", unit.dimension.length as f64, "unit.dimension.length"),
                    ("mass", unit.dimension.mass as f64, "unit.dimension.mass"),
                    ("time", unit.dimension.time as f64, "unit.dimension.time"),
                    ("temperature", unit.dimension.temperature as f64, "unit.dimension.temperature"),
                ] {
                    report.push(assess(
                        format!("iso16757.1.6.unitDim.{}.{axis}", def.id),
                        "1",
                        "9.1",
                        subject(&def.id, format!("{path}.{path_suffix}"), &def.names.preferred.text, &def.names.preferred.text),
                        copy("Property unit dimension", "Eigenschafts-Einheitsdimension"),
                        copy(
                            format!("The unit of property '{}' has the {} exponent {value}.", def.id, axis_word(axis).0),
                            format!("Die Einheit der Eigenschaft '{}' hat für die {} den Exponenten {value}.", def.id, axis_word(axis).1),
                        ),
                        CheckStatus::Pass,
                        q_dim(value),
                        q_dim(value),
                        Vec::new(),
                    ));
                }
                report.push(assess(
                    format!("iso16757.1.6.unitDim.{}", def.id),
                    "1",
                    "9.1",
                    subject(&def.id, format!("{path}.unit.dimension.length"), &def.names.preferred.text, &def.names.preferred.text),
                    copy("Property unit dimension", "Eigenschafts-Einheitsdimension"),
                    copy(
                        format!("Dimension of property '{}': length {}, mass {}, time {}, temperature {}; the value shown joins the four exponents to one number.", def.id, unit.dimension.length, unit.dimension.mass, unit.dimension.time, unit.dimension.temperature),
                        format!("Dimension der Eigenschaft '{}': Länge {}, Masse {}, Zeit {}, Temperatur {}; der gezeigte Wert fasst die vier Exponenten zu einer Zahl zusammen.", def.id, unit.dimension.length, unit.dimension.mass, unit.dimension.time, unit.dimension.temperature),
                    ),
                    CheckStatus::Pass,
                    q_dim(
                        unit.dimension.length as f64 * 1000.0
                            + unit.dimension.mass as f64 * 100.0
                            + unit.dimension.time as f64 * 10.0
                            + unit.dimension.temperature as f64,
                    ),
                    q_dim(
                        unit.dimension.length as f64 * 1000.0
                            + unit.dimension.mass as f64 * 100.0
                            + unit.dimension.time as f64 * 10.0
                            + unit.dimension.temperature as f64,
                    ),
                    Vec::new(),
                ));
            }
        }
    }
}

pub(super) fn check_variant_domains(catalogue: &Catalogue, report: &mut CheckReport) {
    let mut checked = 0u32;
    let mut failed = 0u32;
    let mut undecided = 0u32;
    for (_pi, product) in catalogue.products.iter().enumerate() {
        for (_vi, variant) in product.variants.iter().enumerate() {
            for (param_id, value) in variant.parameter_values.iter() {
                checked += 1;
                let domain = product.parameter_domains.iter().position(|domain| &domain.parameter_id == param_id);
                let listed = domain.is_none_or(|index| product.parameter_domains[index].allowed_values.is_empty() || product.parameter_domains[index].allowed_values.contains(value));
                let blank = if value_missing(value) && listed {
                    Some(subject(&variant.id, format!("catalogue.products[id={}].variants[id={}].parameterValues.{param_id}", product.id, variant.id), format!("Value of parameter '{param_id}'"), format!("Wert des Parameters '{param_id}'")))
                } else {
                    match domain {
                        None => Some(subject(&variant.id, format!("catalogue.products[id={}].parameterDomains", product.id), format!("Domain of parameter '{param_id}'"), format!("Bereich des Parameters '{param_id}'"))),
                        Some(index) if product.parameter_domains[index].allowed_values.is_empty() => {
                            Some(subject(&variant.id, format!("catalogue.products[id={}].parameterDomains[{index}].allowedValues", product.id), format!("Allowed values of parameter '{param_id}'"), format!("Zulässige Werte des Parameters '{param_id}'")))
                        }
                        Some(_) => None,
                    }
                };
                if let Some(field) = blank {
                    undecided += 1;
                    report.push(open(format!("iso16757.1.6.1.domain.{}.{}.{}", product.id, variant.id, param_id), "1", "3.3", copy("Variant parameter domain", "Varianten-Parameterbereich"), &[field]));
                    continue;
                }
                if let Some(domain) = domain.map(|index| &product.parameter_domains[index]) {
                    let pv = match value {
                        CatalogueValue::Decimal { value } | CatalogueValue::Quantity { value, .. } => *value,
                        CatalogueValue::Integer { value } => *value as f64,
                        _ => 0.0,
                    };
                    let note = zero_note(value_zero(value));
                    if !domain.allowed_values.contains(value) {
                        failed += 1;
                        let options = same_kind_texts(&domain.allowed_values, value);
                        report.push(assess(
                            format!("iso16757.1.6.1.domain.{}.{}.{}", product.id, variant.id, param_id),
                            "1",
                            "3.3",
                            subject(&variant.id, format!("catalogue.products[id={}].variants[id={}].parameterValues.{param_id}", product.id, variant.id), &variant.id, &variant.id),
                            copy("Variant parameter domain", "Varianten-Parameterbereich"),
                            copy(
                                format!("Variant '{}' parameter '{param_id}' = {pv} is outside the allowed domain.", variant.id),
                                format!("Variante '{}' Parameter '{param_id}' = {} liegt außerhalb des zulässigen Bereichs.", variant.id, semio_s_plugin_norm_compliance::german_number(pv)),
                            ),
                            CheckStatus::Fail,
                            q_dim(pv),
                            q_dim(1.0),
                            vec![Remedy::one_of(
                                subject(&variant.id, format!("catalogue.products[id={}].variants[id={}].parameterValues.{param_id}.value", product.id, variant.id), &variant.id, &variant.id),
                                options,
                                copy(
                                    format!("Set parameter '{param_id}' on variant '{}' to an allowed domain value.", variant.id),
                                    format!("Parameter '{param_id}' der Variante '{}' auf einen zulässigen Bereichswert setzen.", variant.id),
                                ),
                            )],
                        ));
                    } else {
                        report.push(assess(
                            format!("iso16757.1.6.1.domain.{}.{}.{}", product.id, variant.id, param_id),
                            "1",
                            "3.3",
                            subject(&variant.id, format!("catalogue.products[id={}].variants[id={}].parameterValues.{param_id}", product.id, variant.id), &variant.id, &variant.id),
                            copy("Variant parameter domain", "Varianten-Parameterbereich"),
                            copy(
                                format!("Variant '{}' parameter '{param_id}' = {pv}{} is inside the allowed domain.", variant.id, note.en),
                                format!("Variante '{}' Parameter '{param_id}' = {}{} liegt im zulässigen Bereich.", variant.id, semio_s_plugin_norm_compliance::german_number(pv), note.de),
                            ),
                            CheckStatus::Pass,
                            q_dim(pv),
                            q_dim(pv),
                            Vec::new(),
                        ));
                    }
                }
            }
        }
    }
    if checked == 0 {
        report.push(na(
            "iso16757.1.6.1.domain",
            "1",
            "3.3",
            catalogue_subject(),
            copy("Variant parameter domain", "Varianten-Parameterbereich"),
            copy("No variant parameters to validate.", "Keine Variantenparameter zu prüfen."),
        ));
    } else if failed == 0 && undecided == 0 {
        report.push(pass(
            "iso16757.1.6.1.domain",
            "1",
            "3.3",
            catalogue_subject(),
            copy("Variant parameter domain", "Varianten-Parameterbereich"),
            copy(
                format!("Every variant parameter lies inside its domain. Number of parameters: {checked}."),
                format!("Jeder Variantenparameter liegt in seinem Bereich. Anzahl der Parameter: {checked}."),
            ),
        ));
    }
}
