//! 🪪️ ISO 16757-1 header, dictionary alignment, unique id and referential integrity checks.

use super::*;

pub(super) fn check_header(catalogue: &Catalogue, required: &[String], report: &mut CheckReport) {
    let title = copy("Catalogue identification", "Katalogidentifikation");
    let missing_name = catalogue.metadata.names.preferred.text.trim().is_empty();
    let missing_mfg = catalogue.manufacturer.names.preferred.text.trim().is_empty() || catalogue.manufacturer.id.trim().is_empty();
    let missing_id = catalogue.id.0.trim().is_empty();
    if missing_id || missing_name || missing_mfg || required.is_empty() {
        let mut remedies = Vec::new();
        if missing_id {
            remedies.push(Remedy {
                target: subject("catalogue", "catalogue.id", "Catalogue id", "Katalog-Id"),
                current: q_dim(0.0),
                required: q_dim(1.0),
                bound: RemedyBound::OneOf,
                options: vec!["cat.manufacturer.series".into()],
                action: copy(
                    "Enter a stable identifier of the catalogue (e.g. 'cat.manufacturer.series').",
                    "Eine stabile Kennung des Katalogs eingeben (z. B. 'cat.manufacturer.series').",
                ),
                applicable: true,
            });
        }
        if missing_name {
            remedies.push(Remedy {
                target: subject("catalogue", "catalogue.metadata.names.preferred.text", "Catalogue name", "Katalogname"),
                current: q_dim(0.0),
                required: q_dim(1.0),
                bound: RemedyBound::OneOf,
                options: Vec::new(),
                action: copy("Enter the published title of the catalogue.", "Den veröffentlichten Titel des Katalogs eingeben."),
                applicable: true,
            });
        }
        if missing_mfg {
            remedies.push(Remedy {
                target: subject(&catalogue.manufacturer.id, "catalogue.manufacturer.names.preferred.text", "Manufacturer", "Hersteller"),
                current: q_dim(0.0),
                required: q_dim(1.0),
                bound: RemedyBound::OneOf,
                options: Vec::new(),
                action: copy("Identify the manufacturer with a non-empty id and preferred name.", "Hersteller mit nicht-leerer Id und bevorzugtem Namen angeben."),
                applicable: true,
            });
        }
        if required.is_empty() {
            remedies.push(Remedy::advisory(
                subject("catalogue", "catalogue.metadata.names.preferred.locale", "Language of the catalogue name", "Sprache des Katalognamens"),
                copy("Enter the language of the catalogue name.", "Die Sprache des Katalognamens eingeben."),
            ));
        }
        report.push(fail(
            "iso16757.1.3.1.header",
            "1",
            "3.1",
            catalogue_subject(),
            title,
            copy("Catalogue header is incomplete (id, name, language or manufacturer missing).", "Katalogkopf ist unvollständig (Id, Name, Sprache oder Hersteller fehlen)."),
            remedies,
        ));
    } else {
        report.push(pass(
            "iso16757.1.3.1.header",
            "1",
            "3.1",
            catalogue_subject(),
            title,
            copy(
                format!("Catalogue '{}' by '{}' is identified.", catalogue.metadata.names.preferred.text, catalogue.manufacturer.names.preferred.text),
                format!("Katalog '{}' von '{}' ist identifiziert.", catalogue.metadata.names.preferred.text, catalogue.manufacturer.names.preferred.text),
            ),
        ));
    }

    let status = catalogue.metadata.lifecycle.status.trim();
    let revision = catalogue.metadata.lifecycle.revision.trim();
    let known = semio_s_artifact_norm_iso16757_checks_common::part_libraries::part_1::LIFECYCLE_STATUSES;
    let (status_title, status_field) = (copy("Catalogue lifecycle status", "Katalog-Lebenszyklusstatus"), subject("catalogue", "catalogue.metadata.lifecycle.status", "Lifecycle status", "Lebenszyklusstatus"));
    report.push(if status.is_empty() {
        open("iso16757.1.5.1.lifecycle.status", "1", "3.1", status_title, &[status_field])
    } else {
        let listed = if known.contains(&status) { copy("one of", "einer der") } else { copy("not one of", "keiner der") };
        inform(
            "iso16757.1.5.1.lifecycle.status",
            "1",
            "3.1",
            status_field,
            status_title,
            copy(
                format!("Lifecycle status '{status}' is {} the statuses this application offers ({}). A list in the standard is not confirmed.", listed.en, quoted(known)),
                format!("Lebenszyklusstatus '{status}' ist {} Status, die diese Anwendung anbietet ({}). Eine Liste in der Norm ist nicht bestätigt.", listed.de, quoted(known)),
            ),
            q_dim(reference_slot_score(status, known)),
        )
    });
    let (revision_title, revision_field) = (copy("Catalogue revision", "Katalog-Revision"), subject("catalogue", "catalogue.metadata.lifecycle.revision", "Revision", "Revision"));
    report.push(if revision.is_empty() {
        open("iso16757.1.5.1.lifecycle.revision", "1", "3.1", revision_title, &[revision_field])
    } else {
        inform(
            "iso16757.1.5.1.lifecycle.revision",
            "1",
            "3.1",
            revision_field,
            revision_title,
            copy(format!("The catalogue has the revision '{revision}'."), format!("Der Katalog hat die Revision '{revision}'.")),
            q_dim(revision.parse().ok().filter(|number: &f64| number.is_finite()).unwrap_or(0.0)),
        )
    });
    if catalogue.dictionary.id.trim().is_empty() || catalogue.dictionary.version.trim().is_empty() {
        report.push(fail(
            "iso16757.1.5.1.dictionaryRef",
            "1",
            "3.7",
            subject("catalogue", "catalogue.dictionary.id", "Dictionary reference", "Wörterbuch-Referenz"),
            copy("Catalogue dictionary reference", "Katalog-Wörterbuch-Referenz"),
            copy("The dictionary reference of the catalogue needs an id and a version for the exchange of Part 1.", "Die Wörterbuch-Referenz des Katalogs braucht für den Austausch nach Teil 1 eine Id und eine Version."),
            vec![Remedy {
                target: subject("catalogue", "catalogue.dictionary.id", "Dictionary reference", "Wörterbuch-Referenz"),
                current: q_dim(0.0),
                required: q_dim(1.0),
                bound: RemedyBound::OneOf,
                options: vec![],
                action: copy("Enter the id and the version of the dictionary the catalogue refers to.", "Id und Version des Wörterbuchs eingeben, auf das sich der Katalog bezieht."),
                applicable: true,
            }],
        ));
    } else {
        report.push(assess(
            "iso16757.1.5.1.dictionaryRef",
            "1",
            "3.7",
            subject("catalogue", "catalogue.dictionary.version", "Dictionary reference", "Wörterbuch-Referenz"),
            copy("Catalogue dictionary reference", "Katalog-Wörterbuch-Referenz"),
            copy(
                format!("Dictionary reference {}@{} is present.", catalogue.dictionary.id, catalogue.dictionary.version),
                format!("Wörterbuch-Referenz {}@{} ist vorhanden.", catalogue.dictionary.id, catalogue.dictionary.version),
            ),
            CheckStatus::Pass,
            q_dim(1.0),
            q_dim(1.0),
            Vec::new(),
        ));
    }

    let (cat_id, mfg_id) = (catalogue.id.0.trim(), catalogue.manufacturer.id.trim());
    if !mfg_id.is_empty() && !cat_id.is_empty() {
        let named = if cat_id.contains(mfg_id) { copy("contains", "enthält") } else { copy("does not contain", "enthält nicht") };
        report.push(inform(
            "iso16757.1.3.1.catalogueManufacturerScope",
            "1",
            "3.1",
            subject("catalogue", "catalogue.id", "Catalogue id scope", "Katalog-Id-Bereich"),
            copy("Catalogue id and manufacturer", "Katalog-Id und Hersteller"),
            copy(
                format!("Catalogue id '{cat_id}' {} the manufacturer id '{mfg_id}'. The standard is not known to require it.", named.en),
                format!("Katalog-Id '{cat_id}' {} die Hersteller-Id '{mfg_id}'. Eine solche Forderung der Norm ist nicht bekannt.", named.de),
            ),
            q_dim(reference_slot_score(cat_id, [format!("cat.{mfg_id}")])),
        ));
    }
}

pub(super) fn check_dictionary_catalogue_alignment(doc: &Iso16757Snapshot, report: &mut CheckReport) {
    let cat = &doc.catalogue.dictionary;
    let dict = &doc.dictionary.reference;
    let id_ok = cat.id == dict.id && !cat.id.is_empty();
    let ver_ok = cat.version == dict.version && !cat.version.is_empty();
    if !id_ok || !ver_ok {
        report.push(fail(
            "iso16757.1.5.1.dictionaryAlign",
            "1",
            "3.7",
            subject("catalogue", "catalogue.dictionary.id", "Dictionary alignment", "Wörterbuch-Ausrichtung"),
            copy("Catalogue↔dictionary reference alignment", "Katalog↔Wörterbuch-Referenz-Ausrichtung"),
            copy(
                format!("The catalogue refers to the dictionary '{}', version '{}', but the dictionary itself is '{}', version '{}'. Both must be the same (Part 1 §3.7 / Part 4 §4.2).", cat.id, cat.version, dict.id, dict.version),
                format!("Der Katalog verweist auf das Wörterbuch '{}', Version '{}', das Wörterbuch selbst ist aber '{}', Version '{}'. Beide müssen gleich sein (Teil 1 §3.7 / Teil 4 §4.2).", cat.id, cat.version, dict.id, dict.version),
            ),
            [
                (id_ok, "id", &dict.id, copy("Dictionary id", "Wörterbuch-Id")),
                (ver_ok, "version", &dict.version, copy("Dictionary version", "Wörterbuch-Version")),
            ]
            .into_iter()
            .filter(|(aligned, ..)| !aligned)
            .map(|(_, field, value, label)| {
                let action = copy(format!("Set the {} of the catalogue to '{value}', as the dictionary states it.", label.en.to_lowercase()), format!("Die {} des Katalogs auf '{value}' setzen, wie im Wörterbuch angegeben.", label.de));
                Remedy::one_of(SubjectRef::new("catalogue", format!("catalogue.dictionary.{field}"), label), vec![value.clone()], action)
            })
            .collect(),
        ));
    } else {
        report.push(assess(
            "iso16757.1.5.1.dictionaryAlign",
            "1",
            "3.7",
            subject("catalogue", "catalogue.dictionary.id", "Dictionary alignment", "Wörterbuch-Ausrichtung"),
            copy("Catalogue↔dictionary reference alignment", "Katalog↔Wörterbuch-Referenz-Ausrichtung"),
            copy(
                format!("Catalogue and dictionary both reference {}@{}.", cat.id, cat.version),
                format!("Katalog und Wörterbuch referenzieren beide {}@{}.", cat.id, cat.version),
            ),
            CheckStatus::Pass,
            q_dim(1.0),
            q_dim(1.0),
            Vec::new(),
        ));
    }
}

/// 🪪️ The identifiers of the catalogue that are not entered.
fn blank_ids(catalogue: &Catalogue) -> Vec<SubjectRef> {
    let mut ids = vec![("catalogue.id".to_owned(), catalogue.id.0.as_str(), ("the catalogue", "des Katalogs")), ("catalogue.manufacturer.id".to_owned(), catalogue.manufacturer.id.as_str(), ("the manufacturer", "des Herstellers"))];
    ids.extend(catalogue.product_groups.iter().enumerate().map(|(index, group)| (format!("catalogue.productGroups[{index}].id"), group.id.as_str(), ("a product group", "einer Produktgruppe"))));
    ids.extend(catalogue.product_classes.iter().enumerate().map(|(index, class)| (format!("catalogue.productClasses[{index}].id"), class.id.as_str(), ("a product class", "einer Produktklasse"))));
    ids.extend(catalogue.product_series.iter().enumerate().map(|(index, series)| (format!("catalogue.productSeries[{index}].id"), series.id.as_str(), ("a product series", "einer Produktserie"))));
    for (index, product) in catalogue.products.iter().enumerate() {
        ids.push((format!("catalogue.products[{index}].id"), product.id.as_str(), ("a product", "eines Produkts")));
        ids.extend(product.variants.iter().enumerate().map(|(variant, entry)| (format!("catalogue.products[{index}].variants[{variant}].id"), entry.id.as_str(), ("a variant of a product", "einer Variante eines Produkts"))));
    }
    ids.extend(catalogue.property_definitions.iter().enumerate().map(|(index, definition)| (format!("catalogue.propertyDefinitions[{index}].id"), definition.id.as_str(), ("a property definition", "einer Eigenschaftsdefinition"))));
    ids.extend(catalogue.product_indexes.iter().enumerate().map(|(index, entry)| (format!("catalogue.productIndexes[{index}].id"), entry.id.as_str(), ("a product index", "eines Produktindex"))));
    ids.into_iter().filter(|(_, id, _)| id.trim().is_empty()).map(|(path, _, (en, de))| subject("catalogue", path, format!("Identifier of {en}"), format!("Kennung {de}"))).collect()
}

pub(super) fn check_unique_ids(catalogue: &Catalogue, report: &mut CheckReport) {
    let mut seen: BTreeMap<String, Vec<((&str, &str), String)>> = BTreeMap::new();
    let mut push_id = |id: &str, kind: (&'static str, &'static str), path: String| {
        if id.trim().is_empty() {
            return;
        }
        seen.entry(id.to_string()).or_default().push((kind, path));
    };
    push_id(&catalogue.id.0, ("catalogue", "Katalog"), "catalogue.id".into());
    push_id(&catalogue.manufacturer.id, ("manufacturer", "Hersteller"), "catalogue.manufacturer.id".into());
    for g in &catalogue.product_groups {
        push_id(&g.id, ("product group", "Produktgruppe"), format!("catalogue.productGroups[id={}].id", g.id));
    }
    for c in &catalogue.product_classes {
        push_id(&c.id, ("product class", "Produktklasse"), format!("catalogue.productClasses[id={}].id", c.id));
    }
    for s in &catalogue.product_series {
        push_id(&s.id, ("product series", "Produktserie"), format!("catalogue.productSeries[id={}].id", s.id));
    }
    for p in &catalogue.products {
        push_id(&p.id, ("product", "Produkt"), format!("catalogue.products[id={}].id", p.id));
        for v in &p.variants {
            push_id(&v.id, ("variant", "Variante"), format!("catalogue.products[id={}].variants[id={}].id", p.id, v.id));
        }
    }
    for d in &catalogue.property_definitions {
        push_id(&d.id, ("property definition", "Eigenschaftsdefinition"), format!("catalogue.propertyDefinitions[id={}].id", d.id));
    }
    for i in &catalogue.product_indexes {
        push_id(&i.id, ("product index", "Produktindex"), format!("catalogue.productIndexes[id={}].id", i.id));
    }
    let mut duplicates = 0u32;
    for (id, kinds) in &seen {
        if kinds.len() > 1 {
            duplicates += 1;
            let ((kind, art), path) = &kinds[1];
            let rename = format!("{id}-renamed");
            report.push(fail(
                format!("iso16757.1.3.1.uniqueId.{id}"),
                "1",
                "3.1",
                subject(id, path.clone(), format!("Id {id}"), format!("Id {id}")),
                copy("Unique identifiers", "Eindeutige Kennungen"),
                copy(
                    format!("Identifier '{id}' is reused across {}.", kinds.iter().map(|((en, _), _)| *en).collect::<Vec<_>>().join(", ")),
                    format!("Kennung '{id}' wird mehrfach verwendet: {}.", kinds.iter().map(|((_, de), _)| *de).collect::<Vec<_>>().join(", ")),
                ),
                vec![Remedy {
                    target: subject(id, path.clone(), format!("Id {id}"), format!("Id {id}")),
                    current: q_dim(kinds.len() as f64),
                    required: q_dim(1.0),
                    bound: RemedyBound::OneOf,
                    options: vec![rename.clone()],
                    action: copy(
                        format!("Rename the second use of '{id}' ({kind}) to '{rename}'."),
                        format!("Zweite Verwendung von '{id}' ({art}) in '{rename}' umbenennen."),
                    ),
                    applicable: true,
                }],
            ));
        }
    }
    let blank = blank_ids(catalogue);
    if !blank.is_empty() {
        report.push(open("iso16757.1.3.1.uniqueIds", "1", "3.1", copy("Unique identifiers", "Eindeutige Kennungen"), &blank));
    } else if duplicates == 0 {
        report.push(pass(
            "iso16757.1.3.1.uniqueIds",
            "1",
            "3.1",
            catalogue_subject(),
            copy("Unique identifiers", "Eindeutige Kennungen"),
            copy("All catalogue entity identifiers are unique.", "Alle Katalog-Kennungen sind eindeutig."),
        ));
    }
}

pub(super) fn check_referential_integrity(catalogue: &Catalogue, geometry: &semio_s_artifact_norm_iso16757_model::part_2::GeometryCatalogue, report: &mut CheckReport) {
    let group_ids: BTreeSet<_> = catalogue.product_groups.iter().map(|g| g.id.clone()).collect();
    let class_ids: BTreeSet<_> = catalogue.product_classes.iter().map(|c| c.id.clone()).collect();
    let series_ids: BTreeSet<_> = catalogue.product_series.iter().map(|s| s.id.clone()).collect();
    let product_ids: BTreeSet<_> = catalogue.products.iter().map(|p| p.id.clone()).collect();
    let prop_ids: BTreeSet<_> = catalogue.property_definitions.iter().map(|d| d.id.clone()).collect();
    let mut issues = 0u32;

    for class in &catalogue.product_classes {
        if !group_ids.contains(&class.group_id) {
            issues += 1;
            let options: Vec<String> = group_ids.iter().cloned().collect();
            report.push(fail(
                format!("iso16757.1.3.2.classGroup.{}", class.id),
                "1",
                "9",
                subject(&class.id, format!("catalogue.productClasses[id={}].groupId", class.id), &class.names.preferred.text, &class.names.preferred.text),
                copy("Class group reference", "Klassen-Gruppenreferenz"),
                copy(
                    format!("Product class '{}' references unknown group '{}'.", class.id, class.group_id),
                    format!("Produktklasse '{}' verweist auf unbekannte Gruppe '{}'.", class.id, class.group_id),
                ),
                vec![Remedy {
                    target: subject(&class.id, format!("catalogue.productClasses[id={}].groupId", class.id), &class.names.preferred.text, &class.names.preferred.text),
                    current: q_dim(0.0),
                    required: q_dim(1.0),
                    bound: RemedyBound::OneOf,
                    options: options.clone(),
                    action: choose(("the group of the class", "Die Gruppe der Klasse"), ("product group", "Produktgruppe"), &options),
                    applicable: true,
                }],
            ));
        }
        for (ri, req) in class.required_property_ids.iter().enumerate() {
            if !prop_ids.contains(req) {
                issues += 1;
                let options: Vec<String> = prop_ids.iter().cloned().collect();
                report.push(fail(
                    format!("iso16757.1.3.2.classProp.{}.{}", class.id, req),
                    "1",
                    "9",
                    subject(&class.id, format!("catalogue.productClasses[id={}].requiredPropertyIds", class.id), &class.names.preferred.text, &class.names.preferred.text),
                    copy("Required property definition", "Erforderliche Eigenschaftsdefinition"),
                    copy(
                        format!("Class '{}' requires unknown property definition '{}'.", class.id, req),
                        format!("Klasse '{}' fordert unbekannte Eigenschaftsdefinition '{}'.", class.id, req),
                    ),
                    vec![Remedy::one_of(
                        subject(&class.id, format!("catalogue.productClasses[id={}].requiredPropertyIds[{ri}]", class.id), &class.names.preferred.text, &class.names.preferred.text),
                        options,
                        copy(
                            format!("Replace '{req}' with an existing property definition id, or create that definition."),
                            format!("'{req}' durch eine vorhandene Eigenschaftsdefinitions-Id ersetzen oder die Definition anlegen."),
                        ),
                    )],
                ));
            }
        }
    }

    for series in &catalogue.product_series {
        if !class_ids.contains(&series.class_id) {
            issues += 1;
            let options: Vec<String> = class_ids.iter().cloned().collect();
            report.push(fail(
                format!("iso16757.1.3.2.seriesClass.{}", series.id),
                "1",
                "9",
                subject(&series.id, format!("catalogue.productSeries[id={}].classId", series.id), &series.names.preferred.text, &series.names.preferred.text),
                copy("Series class reference", "Serien-Klassenreferenz"),
                copy(
                    format!("Series '{}' references unknown class '{}'.", series.id, series.class_id),
                    format!("Serie '{}' verweist auf unbekannte Klasse '{}'.", series.id, series.class_id),
                ),
                vec![Remedy {
                    target: subject(&series.id, format!("catalogue.productSeries[id={}].classId", series.id), &series.names.preferred.text, &series.names.preferred.text),
                    current: q_dim(0.0),
                    required: q_dim(1.0),
                    bound: RemedyBound::OneOf,
                    options: options.clone(),
                    action: choose(("the class of the series", "Die Klasse der Serie"), ("product class", "Produktklasse"), &options),
                    applicable: true,
                }],
            ));
        }
        if let Some(gid) = &series.geometry_id {
            if !geometry.objects.contains_key(gid) {
                issues += 1;
                let options: Vec<String> = geometry.objects.keys().cloned().collect();
                report.push(fail(
                    format!("iso16757.1.3.2.seriesGeom.{}", series.id),
                    "1",
                    "7.2",
                    subject(&series.id, format!("catalogue.productSeries[id={}].geometryId", series.id), &series.names.preferred.text, &series.names.preferred.text),
                    copy("Series geometry reference", "Serien-Geometriereferenz"),
                    copy(
                        format!("Series '{}' references missing geometry '{}'.", series.id, gid),
                        format!("Serie '{}' verweist auf fehlende Geometrie '{}'.", series.id, gid),
                    ),
                    vec![Remedy {
                        target: subject(&series.id, format!("catalogue.productSeries[id={}].geometryId", series.id), &series.names.preferred.text, &series.names.preferred.text),
                        current: q_dim(0.0),
                        required: q_dim(1.0),
                        bound: RemedyBound::OneOf,
                        options: options.clone(),
                        action: copy(
                            format!("Choose an existing geometry object ({}) or add '{}'.", quoted(&options), gid),
                            format!("Ein vorhandenes Geometrieobjekt wählen ({}) oder '{}' anlegen.", quoted(&options), gid),
                        ),
                        applicable: !options.is_empty(),
                    }],
                ));
            }
        }
    }

    for product in &catalogue.products {
        if !series_ids.contains(&product.series_id) {
            issues += 1;
            let options: Vec<String> = series_ids.iter().cloned().collect();
            report.push(fail(
                format!("iso16757.1.3.2.productSeries.{}", product.id),
                "1",
                "9",
                subject(&product.id, format!("catalogue.products[id={}].seriesId", product.id), &product.names.preferred.text, &product.names.preferred.text),
                copy("Product series reference", "Produkt-Serienreferenz"),
                copy(
                    format!("Product '{}' references unknown series '{}'.", product.id, product.series_id),
                    format!("Produkt '{}' verweist auf unbekannte Serie '{}'.", product.id, product.series_id),
                ),
                vec![Remedy {
                    target: subject(&product.id, format!("catalogue.products[id={}].seriesId", product.id), &product.names.preferred.text, &product.names.preferred.text),
                    current: q_dim(0.0),
                    required: q_dim(1.0),
                    bound: RemedyBound::OneOf,
                    options: options.clone(),
                    action: choose(("the series of the product", "Die Serie des Produkts"), ("product series", "Produktserie"), &options),
                    applicable: true,
                }],
            ));
        }
        for variant in &product.variants {
            if let Some(gid) = &variant.geometry_id {
                if !geometry.objects.contains_key(gid) {
                    issues += 1;
                    let options: Vec<String> = geometry.objects.keys().cloned().collect();
                    report.push(fail(
                        format!("iso16757.1.3.2.variantGeom.{}.{}", product.id, variant.id),
                        "1",
                        "7.2",
                        subject(&variant.id, format!("catalogue.products[id={}].variants[id={}].geometryId", product.id, variant.id), &variant.id, &variant.id),
                        copy("Variant geometry reference", "Varianten-Geometriereferenz"),
                        copy(
                            format!("Variant '{}' references missing geometry '{}'.", variant.id, gid),
                            format!("Variante '{}' verweist auf fehlende Geometrie '{}'.", variant.id, gid),
                        ),
                        vec![Remedy {
                            target: subject(&variant.id, format!("catalogue.products[id={}].variants[id={}].geometryId", product.id, variant.id), &variant.id, &variant.id),
                            current: q_dim(0.0),
                            required: q_dim(1.0),
                            bound: RemedyBound::OneOf,
                            options: options.clone(),
                            action: copy(
                                format!("Choose an existing geometry object ({}) or create '{}'.", quoted(&options), gid),
                                format!("Ein vorhandenes Geometrieobjekt wählen ({}) oder '{}' neu anlegen.", quoted(&options), gid),
                            ),
                            applicable: !options.is_empty(),
                        }],
                    ));
                }
            }
        }
    }

    for index in &catalogue.product_indexes {
        if !product_ids.contains(&index.product_id) {
            issues += 1;
            let options: Vec<String> = product_ids.iter().cloned().collect();
            report.push(fail(
                format!("iso16757.1.3.2.indexProduct.{}", index.id),
                "1",
                "9",
                subject(&index.id, format!("catalogue.productIndexes[id={}].productId", index.id), &index.id, &index.id),
                copy("Index product reference", "Index-Produktreferenz"),
                copy(
                    format!("Product index '{}' references unknown product '{}'.", index.id, index.product_id),
                    format!("Produktindex '{}' verweist auf unbekanntes Produkt '{}'.", index.id, index.product_id),
                ),
                vec![Remedy {
                    target: subject(&index.id, format!("catalogue.productIndexes[id={}].productId", index.id), &index.id, &index.id),
                    current: q_dim(0.0),
                    required: q_dim(1.0),
                    bound: RemedyBound::OneOf,
                    options: options.clone(),
                    action: choose(("the product of the index", "Das Produkt des Index"), ("product", "Produkt"), &options),
                    applicable: true,
                }],
            ));
        } else if let Some(vid) = &index.variant_id {
            let product = catalogue.products.iter().find(|p| p.id == index.product_id).unwrap();
            if product.variants.iter().all(|v| &v.id != vid) {
                issues += 1;
                let options: Vec<String> = product.variants.iter().map(|v| v.id.clone()).collect();
                report.push(fail(
                    format!("iso16757.1.3.2.indexVariant.{}", index.id),
                    "1",
                    "9",
                    subject(&index.id, format!("catalogue.productIndexes[id={}].variantId", index.id), &index.id, &index.id),
                    copy("Index variant reference", "Index-Variantenreferenz"),
                    copy(
                        format!("Product index '{}' references unknown variant '{}'.", index.id, vid),
                        format!("Produktindex '{}' verweist auf unbekannte Variante '{}'.", index.id, vid),
                    ),
                    vec![Remedy {
                        target: subject(&index.id, format!("catalogue.productIndexes[id={}].variantId", index.id), &index.id, &index.id),
                        current: q_dim(0.0),
                        required: q_dim(1.0),
                        bound: RemedyBound::OneOf,
                        options: options.clone(),
                        action: choose(("the variant of the index", "Die Variante des Index"), ("variant of this product", "Variante dieses Produkts"), &options),
                        applicable: !options.is_empty(),
                    }],
                ));
            }
        }
    }

    if issues == 0 {
        report.push(pass(
            "iso16757.1.3.2.refs",
            "1",
            "9",
            catalogue_subject(),
            copy("Catalogue referential integrity", "Katalog-Referenzintegrität"),
            copy("All class/series/product/index/geometry references resolve.", "Alle Klassen-/Serien-/Produkt-/Index-/Geometrie-Referenzen sind auflösbar."),
        ));
    }
}
