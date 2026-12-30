//! 🧩️ ISO 16757-1 variant article and geometry, accessory composition and product index checks.

use super::*;

pub(super) fn check_variant_article_and_geometry(catalogue: &Catalogue, geometry: &semio_s_artifact_norm_iso16757_model::part_2::GeometryCatalogue, report: &mut CheckReport) {
    let geom_ids: BTreeSet<_> = geometry.objects.keys().cloned().collect();
    for product in &catalogue.products {
        for variant in &product.variants {
            if let Some(article) = &variant.article_number {
                let missing = article.trim().is_empty();
                let indexed = !missing && catalogue.product_indexes.iter().filter(|index| index.variant_id.as_ref() == Some(&variant.id)).any(|index| index.search_tags.iter().any(|tag| tag.trim() == article.trim()));
                report.push(assess(
                    format!("iso16757.1.6.article.{}.{}", product.id, variant.id),
                    "1",
                    "7.1",
                    subject(&variant.id, format!("catalogue.products[id={}].variants[id={}].articleNumber", product.id, variant.id), &variant.id, &variant.id),
                    copy("Variant article number", "Varianten-Artikelnummer"),
                    copy(
                        format!("Variant '{}' has article number '{article}'; {}.", variant.id, if indexed { "a search tag of its product index equals it" } else { "no search tag of its product index equals it" }),
                        format!("Variante '{}' hat die Artikelnummer '{article}'; {}.", variant.id, if indexed { "ein Suchbegriff ihres Produktindex stimmt damit überein" } else { "kein Suchbegriff ihres Produktindex stimmt damit überein" }),
                    ),
                    if missing { CheckStatus::Fail } else { CheckStatus::Pass },
                    q_dim(if indexed { 1.0 } else { 0.0 }),
                    q_dim(1.0),
                    if missing {
                        vec![Remedy {
                            target: subject(&variant.id, format!("catalogue.products[id={}].variants[id={}].articleNumber", product.id, variant.id), &variant.id, &variant.id),
                            current: q_dim(0.0),
                            required: q_dim(1.0),
                            bound: RemedyBound::OneOf,
                            options: Vec::new(),
                            action: copy("Enter an article number for the variant.", "Eine Artikelnummer für die Variante eingeben."),
                            applicable: true,
                        }]
                    } else {
                        Vec::new()
                    },
                ));
            }
            if let Some(gid) = &variant.geometry_id {
                let ok = geom_ids.contains(gid);
                report.push(assess(
                    format!("iso16757.1.6.variantGeom.{}.{}", product.id, variant.id),
                    "1",
                    "7.2",
                    subject(&variant.id, format!("catalogue.products[id={}].variants[id={}].geometryId", product.id, variant.id), &variant.id, &variant.id),
                    copy("Variant geometry reference", "Varianten-Geometriereferenz"),
                    copy(
                        format!("Variant '{}' refers to geometry '{}', which {}.", variant.id, gid, if ok { "exists" } else { "is unknown" }),
                        format!("Variante '{}' verweist auf Geometrie '{}', die {} ist.", variant.id, gid, if ok { "vorhanden" } else { "unbekannt" }),
                    ),
                    if ok { CheckStatus::Pass } else { CheckStatus::Fail },
                    q_dim(reference_slot_score(gid, geom_ids.iter())),
                    q_dim(1.0),
                    if ok {
                        Vec::new()
                    } else {
                        vec![Remedy::one_of(
                            subject(&variant.id, format!("catalogue.products[id={}].variants[id={}].geometryId", product.id, variant.id), &variant.id, &variant.id),
                            geom_ids.iter().cloned().collect(),
                            copy("Choose an existing geometry object.", "Ein vorhandenes Geometrieobjekt wählen."),
                        )]
                    },
                ));
            }
        }
        for (di, domain) in product.parameter_domains.iter().enumerate() {
            report.push(assess(
                format!("iso16757.1.6.paramId.{}.{}", product.id, domain.parameter_id),
                "1",
                "3.3",
                subject(&product.id, format!("catalogue.products[id={}].parameterDomains[{di}].parameterId", product.id), &product.names.preferred.text, &product.names.preferred.text),
                copy("Parameter domain id", "Parameterdomänen-Id"),
                copy(
                    format!("Product '{}' parameter domain id is '{}'.", product.id, domain.parameter_id),
                    format!("Produkt '{}' Parameterdomänen-Id ist '{}'.", product.id, domain.parameter_id),
                ),
                if domain.parameter_id.trim().is_empty() { CheckStatus::Fail } else { CheckStatus::Pass },
                q_dim(if domain.parameter_id.trim().is_empty() { 0.0 } else { 1.0 }),
                q_dim(1.0),
                Vec::new(),
            ));
            if let Some(default) = &domain.default_value {
                let dv = match default {
                    CatalogueValue::Decimal { value } | CatalogueValue::Quantity { value, .. } => *value,
                    CatalogueValue::Integer { value } => *value as f64,
                    _ => 0.0,
                };
                let in_allowed = domain.allowed_values.iter().any(|a| a == default);
                let note = zero_note(value_zero(default));
                let field = subject(&product.id, format!("catalogue.products[id={}].parameterDomains[{di}].defaultValue", product.id), format!("Default of parameter '{}'", domain.parameter_id), format!("Vorgabewert des Parameters '{}'", domain.parameter_id));
                report.push(if in_allowed && value_missing(default) { open(format!("iso16757.1.6.paramDefault.{}.{}", product.id, domain.parameter_id), "1", "3.3", copy("Parameter domain default", "Vorgabewert der Parameterdomäne"), &[field]) } else { assess(
                    format!("iso16757.1.6.paramDefault.{}.{}", product.id, domain.parameter_id),
                    "1",
                    "3.3",
                    subject(&product.id, format!("catalogue.products[id={}].parameterDomains[{di}].defaultValue", product.id), &product.names.preferred.text, &product.names.preferred.text),
                    copy("Parameter domain default", "Vorgabewert der Parameterdomäne"),
                    copy(
                        format!("The default of parameter '{}' is {}{}, which is {} of the allowed values.", domain.parameter_id, entered(default).en, note.en, if in_allowed { "one" } else { "none" }),
                        format!("Der Vorgabewert des Parameters '{}' ist {}{}, das ist {} der zulässigen Werte.", domain.parameter_id, entered(default).de, note.de, if in_allowed { "einer" } else { "keiner" }),
                    ),
                    if in_allowed { CheckStatus::Pass } else { CheckStatus::Fail },
                    q_dim(dv),
                    q_dim(dv),
                    if in_allowed {
                        Vec::new()
                    } else {
                        vec![Remedy {
                            target: subject(&product.id, format!("catalogue.products[id={}].parameterDomains[{di}].defaultValue.value", product.id), &product.names.preferred.text, &product.names.preferred.text),
                            current: q_dim(dv),
                            required: q_dim(dv),
                            bound: RemedyBound::OneOf,
                            options: same_kind_texts(&domain.allowed_values, default),
                            action: copy("Set the default to one of the allowed values.", "Den Vorgabewert auf einen der zulässigen Werte setzen."),
                            applicable: true,
                        }]
                    },
                ) });
            }
            for (ai, allowed) in domain.allowed_values.iter().enumerate() {
                let av = match allowed {
                    CatalogueValue::Decimal { value } | CatalogueValue::Quantity { value, .. } => *value,
                    CatalogueValue::Integer { value } => *value as f64,
                    _ => 0.0,
                };
                let note = zero_note(value_zero(allowed));
                let field = subject(&product.id, format!("catalogue.products[id={}].parameterDomains[{di}].allowedValues[{ai}]", product.id), format!("Allowed value of parameter '{}'", domain.parameter_id), format!("Zulässiger Wert des Parameters '{}'", domain.parameter_id));
                report.push(if value_missing(allowed) { open(format!("iso16757.1.6.paramAllowed.{}.{}.{ai}", product.id, domain.parameter_id), "1", "3.3", copy("Parameter allowed value", "Parameter erlaubter Wert"), &[field]) } else { assess(
                    format!("iso16757.1.6.paramAllowed.{}.{}.{ai}", product.id, domain.parameter_id),
                    "1",
                    "3.3",
                    subject(&product.id, format!("catalogue.products[id={}].parameterDomains[{di}].allowedValues[{ai}]", product.id), &product.names.preferred.text, &product.names.preferred.text),
                    copy("Parameter allowed value", "Parameter erlaubter Wert"),
                    copy(
                        format!("Allowed value {} of parameter '{}' is {}{}.", ai + 1, domain.parameter_id, entered(allowed).en, note.en),
                        format!("Zulässiger Wert {} des Parameters '{}' ist {}{}.", ai + 1, domain.parameter_id, entered(allowed).de, note.de),
                    ),
                    CheckStatus::Pass,
                    q_dim(av),
                    q_dim(av),
                    Vec::new(),
                ) });
            }
        }
    }
}

pub(super) fn check_accessories_compositions(catalogue: &Catalogue, report: &mut CheckReport) {
    let product_ids: BTreeSet<_> = catalogue.products.iter().map(|p| p.id.clone()).collect();
    let mut failed = 0u32;

    for (host, accessories) in catalogue.accessories.iter() {
        if !product_ids.contains(host) {
            failed += 1;
            report.push(fail(
                format!("iso16757.1.7.1.accessoryHost.{host}"),
                "1",
                "6",
                subject(host, format!("catalogue.accessories.{host}"), host, host),
                copy("Accessory host product", "Zubehör-Hauptprodukt"),
                copy(
                    format!("Accessory list keyed by unknown host product '{host}'."),
                    format!("Zubehörliste mit unbekanntem Hauptprodukt '{host}'."),
                ),
                vec![Remedy::advisory(
                    subject(host, format!("catalogue.accessories.{host}"), host, host),
                    copy("List the accessories under an existing product.", "Das Zubehör unter einem vorhandenen Produkt aufführen."),
                )],
            ));
        }
        for (ai, acc) in accessories.iter().enumerate() {
            if !product_ids.contains(&acc.accessory_product_id) {
                failed += 1;
                report.push(fail(
                    format!("iso16757.1.7.1.accessory.{}.{}", host, acc.accessory_product_id),
                    "1",
                    "6",
                    subject(host, format!("catalogue.accessories.{host}"), host, host),
                    copy("Accessory product reference", "Zubehör-Produktreferenz"),
                    copy(
                        format!("Host '{host}' lists unknown accessory '{}'.", acc.accessory_product_id),
                        format!("Hauptprodukt '{host}' listet unbekanntes Zubehör '{}'.", acc.accessory_product_id),
                    ),
                    vec![Remedy::one_of(
                        subject(host, format!("catalogue.accessories.{host}[{ai}].accessoryProductId"), host, host),
                        product_ids.iter().cloned().collect(),
                        copy(
                            format!("Choose an existing product as the accessory, or create '{}'.", acc.accessory_product_id),
                            format!("Ein vorhandenes Produkt als Zubehör wählen oder '{}' anlegen.", acc.accessory_product_id),
                        ),
                    )],
                ));
            }
        }
    }

    for host in catalogue.compositions.keys().filter(|host| !product_ids.contains(*host)) {
        failed += 1;
        let target = subject(host, format!("catalogue.compositions.{host}"), host, host);
        report.push(fail(
            format!("iso16757.1.7.2.host.{host}"),
            "1",
            "6",
            target.clone(),
            copy("Composed product", "Zusammengesetztes Produkt"),
            copy(format!("The parts of '{host}' are listed, but there is no product '{host}'."), format!("Die Teile von '{host}' sind aufgeführt, aber es gibt kein Produkt '{host}'.")),
            vec![Remedy::advisory(target, copy("List the parts under an existing product.", "Die Teile unter einem vorhandenen Produkt aufführen."))],
        ));
    }

    let cyclic = helpers::composition_cycles(catalogue);
    for product in &catalogue.products {
        if cyclic.contains(product.id.as_str()) {
            failed += 1;
            report.push(fail(
                format!("iso16757.1.7.2.cycle.{}", product.id),
                "1",
                "6",
                subject(&product.id, format!("catalogue.compositions.{}", product.id), &product.names.preferred.text, &product.names.preferred.text),
                copy("Composition acyclic", "Zusammensetzung azyklisch"),
                copy(
                    format!("Composition graph has a cycle at product '{}'.", product.id),
                    format!("Zusammensetzungsgraph hat einen Zyklus bei Produkt '{}'.", product.id),
                ),
                {
                    let mut opts: Vec<String> = catalogue
                        .products
                        .iter()
                        .map(|p| p.id.clone())
                        .filter(|id| id != &product.id)
                        .collect();
                    if opts.is_empty() {
                        opts.push(format!("{}-open", product.id));
                    }
                    vec![Remedy::one_of(
                        subject(
                            &product.id,
                            format!("catalogue.compositions.{}[0].componentProductId", product.id),
                            &product.names.preferred.text,
                            &product.names.preferred.text,
                        ),
                        opts,
                        copy(
                            format!("Retarget the composition edge of '{}' to a non-cyclic component product id.", product.id),
                            format!("Zusammensetzungs-Kante von '{}' auf eine nicht-zyklische Komponenten-Produkt-Id umbiegen.", product.id),
                        ),
                    )]
                },
            ));
        }
                if let Some(parts) = catalogue.compositions.get(&product.id) {
            for (qi, part) in parts.iter().enumerate() {
                let qty_path = format!("catalogue.compositions.{}[{qi}].quantity", product.id);
                if part.quantity < 1 {
                    failed += 1;
                    report.push(fail(
                        format!("iso16757.1.7.2.quantity.{}.{}", product.id, part.component_product_id),
                        "1",
                        "6",
                        subject(&product.id, qty_path.clone(), &product.names.preferred.text, &product.names.preferred.text),
                        copy("Composition quantity", "Zusammensetzungsmenge"),
                        copy(
                            format!("Composition of '{}' requires quantity ≥ 1 (got {}).", product.id, part.quantity),
                            format!("Zusammensetzung von '{}' erfordert Menge ≥ 1 (ist {}).", product.id, part.quantity),
                        ),
                        vec![Remedy {
                            target: subject(&product.id, qty_path, &product.names.preferred.text, &product.names.preferred.text),
                            current: q_dim(part.quantity as f64),
                            required: q_dim(1.0),
                            bound: RemedyBound::AtLeast,
                            options: Vec::new(),
                            action: copy("Set composition quantity to at least 1.", "Zusammensetzungsmenge auf mindestens 1 setzen."),
                            applicable: true,
                        }],
                    ));
                } else {
                    report.push(assess(
                        format!("iso16757.1.7.2.quantity.{}.{}", product.id, part.component_product_id),
                        "1",
                        "6",
                        subject(&product.id, qty_path, &product.names.preferred.text, &product.names.preferred.text),
                        copy("Composition quantity", "Zusammensetzungsmenge"),
                        copy(
                            format!("Composition quantity for '{}' → '{}' is {}.", product.id, part.component_product_id, part.quantity),
                            format!("Zusammensetzungsmenge für '{}' → '{}' ist {}.", product.id, part.component_product_id, part.quantity),
                        ),
                        CheckStatus::Pass,
                        q_dim(part.quantity as f64),
                        q_dim(part.quantity as f64),
                        Vec::new(),
                    ));
                }
                if !product_ids.contains(&part.component_product_id) {
                    failed += 1;
                    report.push(fail(
                        format!("iso16757.1.7.2.part.{}.{}", product.id, part.component_product_id),
                        "1",
                        "6",
                        subject(&product.id, format!("catalogue.compositions.{}", product.id), &product.names.preferred.text, &product.names.preferred.text),
                        copy("Composition component reference", "Zusammensetzungs-Komponentenreferenz"),
                        copy(
                            format!("Product '{}' composes unknown component '{}'.", product.id, part.component_product_id),
                            format!("Produkt '{}' setzt unbekannte Komponente '{}' zusammen.", product.id, part.component_product_id),
                        ),
                        vec![Remedy::one_of(
                            subject(&product.id, format!("catalogue.compositions.{}[{qi}].componentProductId", product.id), &product.names.preferred.text, &product.names.preferred.text),
                            product_ids.iter().filter(|id| **id != product.id).cloned().collect(),
                            copy(
                                format!("Choose an existing product as the component or create '{}'.", part.component_product_id),
                                format!("Ein vorhandenes Produkt als Komponente wählen oder '{}' anlegen.", part.component_product_id),
                            ),
                        )],
                    ));
                }
            }
        }
    }
    if failed == 0 {
        let (accessories, compositions) = (catalogue.accessories.iter().count(), catalogue.compositions.iter().count());
        report.push(pass(
            "iso16757.1.7.accessories",
            "1",
            "6",
            catalogue_subject(),
            copy("Accessories and compositions", "Zubehör und Zusammensetzungen"),
            copy(
                format!("The references of {}{} accessory and {}{} composition lists are valid and acyclic.", accessories, zero_note(accessories == 0).en, compositions, zero_note(compositions == 0).en),
                format!("Die Verweise von {}{} Zubehör- und {}{} Zusammensetzungslisten sind gültig und azyklisch.", accessories, zero_note(accessories == 0).de, compositions, zero_note(compositions == 0).de),
            ),
        ));
    }
}

pub(super) fn check_product_indexes(catalogue: &Catalogue, report: &mut CheckReport) {
    let product_ids: BTreeSet<_> = catalogue.products.iter().map(|p| p.id.clone()).collect();
    let variant_ids: BTreeSet<_> = catalogue
        .products
        .iter()
        .flat_map(|p| p.variants.iter().map(|v| v.id.clone()))
        .collect();
    let mut failed = 0u32;
    for index in &catalogue.product_indexes {
        if !product_ids.contains(&index.product_id) {
            failed += 1;
            report.push(fail(
                format!("iso16757.1.6.4.index.{}", index.id),
                "1",
                "4.2",
                subject(&index.id, format!("catalogue.productIndexes[id={}].productId", index.id), &index.id, &index.id),
                copy("Product index reference", "Produktindex-Referenz"),
                copy(
                    format!("Index '{}' references unknown product '{}'.", index.id, index.product_id),
                    format!("Index '{}' referenziert unbekanntes Produkt '{}'.", index.id, index.product_id),
                ),
                vec![Remedy::one_of(
                    subject(&index.id, format!("catalogue.productIndexes[id={}].productId", index.id), &index.id, &index.id),
                    product_ids.iter().cloned().collect(),
                    copy("Choose an existing product for the index.", "Ein vorhandenes Produkt für den Index wählen."),
                )],
            ));
        }
        if let Some(vid) = &index.variant_id {
            if !variant_ids.contains(vid) {
                failed += 1;
                report.push(fail(
                    format!("iso16757.1.6.4.indexVariant.{}", index.id),
                    "1",
                    "4.2",
                    subject(&index.id, format!("catalogue.productIndexes[id={}].variantId", index.id), &index.id, &index.id),
                    copy("Product index variant", "Produktindex-Variante"),
                    copy(
                        format!("Index '{}' references unknown variant '{}'.", index.id, vid),
                        format!("Index '{}' referenziert unbekannte Variante '{}'.", index.id, vid),
                    ),
                    vec![Remedy::one_of(
                        subject(&index.id, format!("catalogue.productIndexes[id={}].variantId", index.id), &index.id, &index.id),
                        variant_ids.iter().cloned().collect(),
                        copy("Choose an existing variant for the index or clear the entry.", "Eine vorhandene Variante für den Index wählen oder den Eintrag leeren."),
                    )],
                ));
            }
        }
        let tag_n = index.search_tags.iter().filter(|t| !t.trim().is_empty()).count();
        let product = catalogue.products.iter().find(|p| p.id == index.product_id);
        let expected_needles: Vec<String> = product
            .map(|p| {
                let mut v = vec![p.id.clone(), p.names.preferred.text.clone()];
                if let Some(s) = &p.names.short_name { v.push(s.clone()); }
                for alt in &p.names.alternatives { v.push(alt.text.clone()); }
                for domain in &p.parameter_domains {
                    for val in &domain.allowed_values {
                        if let CatalogueValue::Decimal { value } = val {
                            v.push(format!("{}{value}", domain.parameter_id));
                            v.push(format!("{value}"));
                        }
                    }
                }
                v
            })
            .unwrap_or_else(|| vec![index.product_id.clone()]);
        let matched = index.search_tags.iter().filter(|tag| expected_needles.iter().any(|needle| names_token(tag, needle))).count();
        let (tags_title, tags_field) = (copy("Product index search tags", "Produktindex-Suchbegriffe"), subject(&index.id, format!("catalogue.productIndexes[id={}].searchTags", index.id), "Search tags", "Suchbegriffe"));
        report.push(if tag_n == 0 {
            open(format!("iso16757.1.6.4.searchTags.{}", index.id), "1", "4.2", tags_title, &[tags_field])
        } else {
            inform(
                format!("iso16757.1.6.4.searchTags.{}", index.id),
                "1",
                "4.2",
                tags_field,
                tags_title,
                copy(
                    format!("{matched} of {tag_n} search tag(s) of index '{}' name the indexed product. The standard is not known to require it.", index.id),
                    format!("{matched} von {tag_n} Suchbegriff(en) von Index '{}' nennen das indexierte Produkt. Eine solche Forderung der Norm ist nicht bekannt.", index.id),
                ),
                q_dim(matched as f64),
            )
        });
        for (ti, tag) in index.search_tags.iter().enumerate() {
            let tag_match = expected_needles.iter().any(|needle| names_token(tag, needle));
            let empty = tag.trim().is_empty();
            let score = {
                let tokens: Vec<&str> = expected_needles.iter().map(|s| s.as_str()).collect();
                let ord = controlled_ordinal(tag, &tokens);
                if empty {
                    0.0
                } else if ord > 0.0 {
                    ord
                } else if tag_match {
                    0.5
                } else {
                    reference_slot_score(tag, &expected_needles)
                }
            };
            let place = place_note(score);
            report.push(assess(
                format!("iso16757.1.6.4.searchTag.{}.{ti}", index.id),
                "1",
                "4.2",
                subject(&index.id, format!("catalogue.productIndexes[id={}].searchTags[{ti}]", index.id), &index.id, &index.id),
                copy("Product index search tag", "Produktindex-Suchbegriff"),
                copy(
                    format!("Search tag '{tag}' of index '{}' {} the indexed product.{}", index.id, if tag_match { "names" } else { "does not name" }, place.en),
                    format!("Suchbegriff '{tag}' des Index '{}' nennt das indexierte Produkt{}.{}", index.id, if tag_match { "" } else { " nicht" }, place.de),
                ),
                if empty { CheckStatus::Fail } else { CheckStatus::Pass },
                q_dim(score),
                q_dim(1.0),
                if empty {
                    vec![Remedy::one_of(
                        subject(&index.id, format!("catalogue.productIndexes[id={}].searchTags[{ti}]", index.id), &index.id, &index.id),
                        expected_needles.clone(),
                        copy("Set a non-empty search tag containing the product id or name.", "Nicht-leeren Suchbegriff mit Produkt-Id oder Name setzen."),
                    )]
                } else {
                    Vec::new()
                },
            ));
        }
    }
    if failed == 0 && !catalogue.product_indexes.is_empty() {
        report.push(pass(
            "iso16757.1.6.4.indexes",
            "1",
            "4.2",
            catalogue_subject(),
            copy("Product indexes", "Produktindizes"),
            copy("Product indexes reference resolvable products/variants with search tags.", "Produktindizes referenzieren auflösbare Produkte/Varianten mit Suchbegriffen."),
        ));
    } else if catalogue.product_indexes.is_empty() {
        report.push(na(
            "iso16757.1.6.4.indexes",
            "1",
            "4.2",
            catalogue_subject(),
            copy("Product indexes", "Produktindizes"),
            copy("No product indexes declared.", "Keine Produktindizes deklariert."),
        ));
    }
}
