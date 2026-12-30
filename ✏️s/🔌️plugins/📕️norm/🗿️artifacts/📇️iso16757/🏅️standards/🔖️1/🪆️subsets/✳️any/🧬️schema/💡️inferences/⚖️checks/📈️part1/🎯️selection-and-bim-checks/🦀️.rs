//! 🎯️ ISO 16757-1 selection and BIM embedding checks.

use super::*;
use semio_s_artifact_norm_iso16757_model::part_1::{ConstraintOperator, SelectionMiss};

pub(super) fn check_selection(catalogue: &Catalogue, selection: &SelectionRequest, report: &mut CheckReport) {
    if selection.class_id.trim().is_empty() {
        report.push(na(
            "iso16757.1.4.2.selection",
            "1",
            "4.2",
            subject("selection", "selection.classId", "Selection", "Auswahl"),
            copy("Product selection", "Produktauswahl"),
            copy("No selection class requested.", "Keine Auswahlklasse angefordert."),
        ));
        return;
    }
    let class_ok = catalogue.product_classes.iter().any(|c| c.id == selection.class_id);
    report.push(assess(
        "iso16757.1.4.2.selection.class",
        "1",
        "4.2",
        subject("selection", "selection.classId", "Selection class", "Auswahlklasse"),
        copy("Selection class reference", "Auswahlklassen-Referenz"),
        copy(
            format!("The selection asks for class '{}', which {}.", selection.class_id, if class_ok { "exists" } else { "is unknown" }),
            format!("Die Auswahl verlangt Klasse '{}', die {} ist.", selection.class_id, if class_ok { "vorhanden" } else { "unbekannt" }),
        ),
        if class_ok { CheckStatus::Pass } else { CheckStatus::Fail },
        q_dim(1.0),
        q_dim(1.0),
        if class_ok {
            Vec::new()
        } else {
            vec![Remedy::one_of(
                subject("selection", "selection.classId", "Selection class", "Auswahlklasse"),
                catalogue.product_classes.iter().map(|c| c.id.clone()).collect(),
                copy("Choose an existing class for the selection.", "Eine vorhandene Klasse für die Auswahl wählen."),
            )]
        },
    ));
    if let Some(series_id) = &selection.series_id {
        let series_ok = catalogue.product_series.iter().any(|s| s.id == *series_id);
        report.push(assess(
            "iso16757.1.4.2.selection.series",
            "1",
            "4.2",
            subject("selection", "selection.seriesId", "Selection series", "Auswahlserie"),
            copy("Selection series reference", "Auswahlserien-Referenz"),
            copy(
                format!("The selection asks for series '{}', which {}.", series_id, if series_ok { "exists" } else { "is unknown" }),
                format!("Die Auswahl verlangt Serie '{}', die {} ist.", series_id, if series_ok { "vorhanden" } else { "unbekannt" }),
            ),
            if series_ok { CheckStatus::Pass } else { CheckStatus::Fail },
            q_dim(1.0),
            q_dim(1.0),
            if series_ok {
                Vec::new()
            } else {
                vec![Remedy::one_of(
                    subject("selection", "selection.seriesId", "Selection series", "Auswahlserie"),
                    catalogue.product_series.iter().map(|s| s.id.clone()).collect(),
                    copy("Choose an existing series for the selection.", "Eine vorhandene Serie für die Auswahl wählen."),
                )]
            },
        ));
    }
    let prop_ids: BTreeSet<_> = catalogue.property_definitions.iter().map(|d| d.id.clone()).collect();
    let (mut blank, mut zeros) = (Vec::new(), Vec::new());
    for (ci, c) in selection.constraints.iter().enumerate() {
        let cid = if c.id.trim().is_empty() { format!("constraint-{ci}") } else { c.id.clone() };
        let unnamed = c.id.trim().is_empty();
        let field = subject("selection", format!("selection.constraints[{ci}].id"), "Identifier of the constraint", "Kennung der Bedingung");
        report.push(if unnamed { open(format!("iso16757.1.4.2.constraintId.{cid}"), "1", "4.2", copy("Selection constraint id", "Kennung der Auswahlbedingung"), &[field]) } else { assess(
            format!("iso16757.1.4.2.constraintId.{cid}"),
            "1",
            "4.2",
            subject("selection", format!("selection.constraints[id={}].id", cid), "Constraint id", "Kennung der Bedingung"),
            copy("Selection constraint id", "Kennung der Auswahlbedingung"),
            copy(
                format!("Selection constraint id is '{cid}'."),
                format!("Die Kennung der Auswahlbedingung ist '{cid}'."),
            ),
            CheckStatus::Pass,
            q_dim(1.0),
            q_dim(1.0),
            Vec::new(),
        ) });
        let pok = prop_ids.contains(&c.property_id);
        report.push(assess(
            format!("iso16757.1.4.2.constraintProp.{cid}"),
            "1",
            "4.2",
            subject("selection", format!("selection.constraints[id={}].propertyId", cid), "Constraint property", "Eigenschaft der Bedingung"),
            copy("Selection constraint property", "Eigenschaft der Auswahlbedingung"),
            copy(
                format!("Condition '{cid}' uses property '{}', which {}.", c.property_id, if pok { "exists" } else { "is unknown" }),
                format!("Bedingung '{cid}' verwendet Eigenschaft '{}', die {} ist.", c.property_id, if pok { "vorhanden" } else { "unbekannt" }),
            ),
            if pok { CheckStatus::Pass } else { CheckStatus::Fail },
            q_dim(1.0),
            q_dim(1.0),
            if pok {
                Vec::new()
            } else {
                vec![Remedy::one_of(
                    subject("selection", format!("selection.constraints[id={}].propertyId", cid), "Constraint property", "Eigenschaft der Bedingung"),
                    prop_ids.iter().cloned().collect(),
                    copy("Choose an existing property for the condition.", "Eine vorhandene Eigenschaft für die Bedingung wählen."),
                )]
            },
        ));
        let val_n = match &c.value {
            CatalogueValue::Decimal { value } | CatalogueValue::Quantity { value, .. } => *value,
            CatalogueValue::Integer { value } => *value as f64,
            CatalogueValue::Text { value } | CatalogueValue::Identifier { value } | CatalogueValue::Enumeration { value } => {
                if value.trim().is_empty() { 0.0 } else { 1.0 }
            }
            _ => 0.0,
        };
        let field = subject("selection", format!("selection.constraints[{ci}].value"), format!("Value of constraint '{cid}'"), format!("Wert der Bedingung '{cid}'"));
        let (value_id, value_title) = (format!("iso16757.1.4.2.constraintVal.{cid}"), copy("Selection constraint value", "Wert der Auswahlbedingung"));
        let note = zero_note(value_zero(&c.value));
        report.push(if value_missing(&c.value) {
            blank.push(field.clone());
            open(value_id, "1", "4.2", value_title, &[field])
        } else if c.operator == ConstraintOperator::GreaterThan && value_zero(&c.value) {
            zeros.push(field.clone());
            confirm(value_id, "1", "4.2", value_title, &[field])
        } else { assess(
            format!("iso16757.1.4.2.constraintVal.{cid}"),
            "1",
            "4.2",
            subject("selection", format!("selection.constraints[id={}].value", cid), "Constraint value", "Wert der Bedingung"),
            copy("Selection constraint value", "Wert der Auswahlbedingung"),
            copy(
                format!("The value of condition '{cid}' is {}{}.", entered(&c.value).en, note.en),
                format!("Der Wert der Bedingung '{cid}' ist {}{}.", entered(&c.value).de, note.de),
            ),
            CheckStatus::Pass,
            q_dim(val_n),
            q_dim(val_n),
            Vec::new(),
        ) });
    }
    let result = helpers::select_products(catalogue, selection);
    let title = copy("Product selection", "Produktauswahl");
    if !blank.is_empty() {
        report.push(open("iso16757.1.4.2.selection", "1", "4.2", title, &blank));
    } else if !zeros.is_empty() {
        report.push(confirm("iso16757.1.4.2.selection", "1", "4.2", title, &zeros));
    } else if result.matches.is_empty() {
        let mut prop_metric = 0.0;
        let mut value_opts: Vec<String> = Vec::new();
        let mut prop_opts: Vec<String> = Vec::new();
        for product in &catalogue.products {
            let Some(series) = catalogue.product_series.iter().find(|s| s.id == product.series_id) else { continue };
            if series.class_id != selection.class_id { continue; }
            for pv in product.static_properties.iter().chain(product.variants.iter().flat_map(|v| v.property_values.iter())) {
                match &pv.value {
                    CatalogueValue::Decimal { value } | CatalogueValue::Quantity { value, .. } => {
                        prop_metric += *value;
                        prop_opts.push(value.to_string());
                    }
                    CatalogueValue::Integer { value } => {
                        prop_metric += *value as f64;
                        prop_opts.push(value.to_string());
                    }
                    CatalogueValue::Text { value } | CatalogueValue::Enumeration { value } | CatalogueValue::Identifier { value } => {
                        prop_opts.push(value.clone());
                    }
                    _ => {}
                }
            }
            for variant in &product.variants {
                for (_k, v) in variant.parameter_values.iter() {
                    match v {
                        CatalogueValue::Decimal { value } | CatalogueValue::Quantity { value, .. } => value_opts.push(value.to_string()),
                        CatalogueValue::Integer { value } => value_opts.push(value.to_string()),
                        _ => {}
                    }
                }
            }
        }
        prop_opts.sort();
        prop_opts.dedup();
        value_opts.sort();
        value_opts.dedup();
        let mut opts = prop_opts;
        for v in value_opts {
            if !opts.contains(&v) {
                opts.push(v);
            }
        }
        let fits = |change: &dyn Fn(&mut SelectionRequest)| {
            let mut request = selection.clone();
            change(&mut request);
            !helpers::select_products(catalogue, &request).matches.is_empty()
        };
        let mut remedies = Vec::new();
        for (index, constraint) in selection.constraints.iter().enumerate().take(MAX_TRIED) {
            let options: Vec<String> = opts.iter().take(MAX_TRIED).filter(|text| with_text(&constraint.value, text).is_some_and(|value| fits(&|request| request.constraints[index].value = value.clone()))).cloned().collect();
            if !options.is_empty() {
                remedies.push(Remedy::one_of(
                    subject("selection", format!("selection.constraints[id={}].value.value", constraint.id), format!("Value of condition '{}'", constraint.id), format!("Wert der Bedingung '{}'", constraint.id)),
                    options,
                    copy("Choose a value with which a product index fits.", "Einen Wert wählen, mit dem ein Produktindex passt."),
                ));
            }
        }
        let classes: Vec<String> = catalogue.product_classes.iter().take(MAX_TRIED).map(|class| class.id.clone()).filter(|id| fits(&|request| request.class_id = id.clone())).collect();
        if !classes.is_empty() {
            remedies.push(Remedy::one_of(
                subject("selection", "selection.classId", "Selection class", "Auswahlklasse"),
                classes,
                copy("Choose a class with a fitting product index.", "Eine Klasse mit passendem Produktindex wählen."),
            ));
        }
        if remedies.is_empty() {
            remedies.push(Remedy::advisory(subject("selection", "selection.constraints", "Selection conditions", "Auswahlbedingungen"), copy("Remove a condition or change the class or series of the selection.", "Eine Bedingung entfernen oder die Klasse oder Serie der Auswahl ändern.")));
        }
        let (en, de): (Vec<_>, Vec<_>) = result.misses.iter().map(SelectionMiss::words).unzip();
        let causes = |words: Vec<String>| if words.is_empty() { String::new() } else { format!(": {}", words.join("; ")) };
        report.push(remedies.into_iter().fold(inform(
            "iso16757.1.4.2.selection.empty",
            "1",
            "4.2",
            subject("selection", "selection", "Selection", "Auswahl"),
            title,
            copy(
                format!("Selection for class '{}' matched no products{}. The standard is not known to require a match.", selection.class_id, causes(en)),
                format!("Auswahl für Klasse '{}' fand keine Produkte{}. Eine Forderung der Norm nach einem Treffer ist nicht bekannt.", selection.class_id, causes(de)),
            ),
            q_dim(prop_metric),
        ), |mut check, remedy| { check.remedies.push(remedy); check }));
    } else if result.ambiguity {
        let matches = quoted(result.matches.iter().map(|found| found.id.as_str()));
        report.push(inform(
            "iso16757.1.4.2.selection.ambiguous",
            "1",
            "4.2",
            subject("selection", "selection", "Selection", "Auswahl"),
            title,
            copy(
                format!("The selection has {} matches ({matches}). The standard is not known to require a single match.", result.matches.len()),
                format!("Die Auswahl hat {} Treffer ({matches}). Eine Forderung der Norm nach einem einzigen Treffer ist nicht bekannt.", result.matches.len()),
            ),
            q_dim(result.matches.len() as f64),
        ));
    } else {
        let note = zero_note(selection.constraints.is_empty());
        report.push(pass(
            "iso16757.1.4.2.selection",
            "1",
            "4.2",
            subject("selection", "selection", "Selection", "Auswahl"),
            title,
            copy(
                format!("The selection fits exactly one index, '{}'. Number of conditions: {}{}.", result.matches[0].id, selection.constraints.len(), note.en),
                format!("Die Auswahl trifft genau einen Index, '{}'. Anzahl der Bedingungen: {}{}.", result.matches[0].id, selection.constraints.len(), note.de),
            ),
        ));
    }
}

pub(super) fn check_bim_embeddings(catalogue: &Catalogue, geometry: &semio_s_artifact_norm_iso16757_model::part_2::GeometryCatalogue, report: &mut CheckReport) {
    if catalogue.product_indexes.is_empty() {
        report.push(na(
            "iso16757.1.10.bim",
            "1",
            "10",
            catalogue_subject(),
            copy("BIM embedding geometry", "BIM-Einbettungsgeometrie"),
            copy("Catalogue has no product indexes for BIM embedding.", "Katalog hat keine Produktindizes für die BIM-Einbettung."),
        ));
        return;
    }
    let mut failed = 0u32;
    for index in &catalogue.product_indexes {
        let product = match catalogue.products.iter().find(|p| p.id == index.product_id) {
            Some(p) => p,
            None => {
                failed += 1;
                continue;
            }
        };
        let mut params = BTreeMap::new();
        if let Some(vid) = &index.variant_id {
            if let Some(variant) = product.variants.iter().find(|v| &v.id == vid) {
                for (k, v) in variant.parameter_values.iter() {
                    params.insert(k.clone(), v.clone());
                }
            }
        }
        match helpers::resolve_bim_embedding(catalogue, &index.id, params.clone()) {
            Ok(embedding) => {
                failed += u32::from(embedding.resolved_geometry_id.as_ref().is_some_and(|id| !geometry.objects.contains_key(id)));
                if embedding.resolved_geometry_id.is_none() {
                    failed += 1;
                    report.push(fail(
                        format!("iso16757.1.10.bim.{}", index.id),
                        "1",
                        "10",
                        subject(&index.id, format!("catalogue.productIndexes[id={}]", index.id), &index.id, &index.id),
                        copy("BIM embedding geometry", "BIM-Einbettungsgeometrie"),
                        copy(
                            format!("BIM embedding for index '{}' resolved no geometry.", index.id),
                            format!("BIM-Einbettung für Index '{}' hat keine Geometrie aufgelöst.", index.id),
                        ),
                        {
                            let mut geom_opts: Vec<String> = catalogue.product_series.iter().filter_map(|s| s.geometry_id.clone()).collect();
                            geom_opts.extend(catalogue.products.iter().flat_map(|p| p.variants.iter().filter_map(|v| v.geometry_id.clone())));
                            geom_opts.retain(|g| !g.contains("missing"));
                            geom_opts.sort();
                            geom_opts.dedup();
                            let variant_id = index.variant_id.clone().unwrap_or_else(|| "variant".into());
                            vec![Remedy::one_of(
                                subject(&index.id, format!("catalogue.products[id={}].variants[id={}].geometryId", index.product_id, variant_id), &index.id, &index.id),
                                geom_opts,
                                copy(
                                    "Choose an existing geometry object for the resolved variant.",
                                    "Für die Variante ein vorhandenes Geometrieobjekt wählen.",
                                ),
                            )]
                        },
                    ));
                }
            }
            Err(error) => {
                let (en, de) = error.words();
                failed += 1;
                report.push(fail(
                    format!("iso16757.1.10.bim.{}", index.id),
                    "1",
                    "10",
                    subject(&index.id, format!("catalogue.productIndexes[id={}]", index.id), &index.id, &index.id),
                    copy("BIM embedding geometry", "BIM-Einbettungsgeometrie"),
                    copy(format!("BIM embedding for '{}' failed: {en}.", index.id), format!("BIM-Einbettung für '{}' fehlgeschlagen: {de}.", index.id)),
{
                        let variant_id = index.variant_id.clone().unwrap_or_else(|| "variant".into());
                        let mut remedies = Vec::new();
                        for (param_id, value) in &params {
                            if let Some(domain) = product.parameter_domains.iter().find(|d| &d.parameter_id == param_id) {
                                if !domain.allowed_values.is_empty() && !domain.allowed_values.contains(value) {
                                    let options = same_kind_texts(&domain.allowed_values, value);
                                    if !options.is_empty() {
                                        remedies.push(Remedy::one_of(
                                            subject(
                                                &index.id,
                                                format!(
                                                    "catalogue.products[id={}].variants[id={}].parameterValues.{param_id}.value",
                                                    index.product_id, variant_id
                                                ),
                                                &index.id,
                                                &index.id,
                                            ),
                                            options,
                                            copy(
                                                format!("Set parameter '{param_id}' to an allowed domain value so BIM embedding can resolve."),
                                                format!("Parameter '{param_id}' auf einen zulässigen Bereichswert setzen, damit die BIM-Einbettung auflöst."),
                                            ),
                                        ));
                                    }
                                }
                            }
                        }
                        if matches!(error, helpers::EmbeddingError::UnknownVariant(_)) {
                            remedies.push(Remedy::one_of(
                                subject(&index.id, format!("catalogue.productIndexes[id={}].variantId", index.id), &index.id, &index.id),
                                product.variants.iter().map(|variant| variant.id.clone()).collect(),
                                copy(format!("Choose a variant of the product '{}'.", product.id), format!("Eine Variante des Produkts '{}' wählen.", product.id)),
                            ));
                        }
                        if remedies.is_empty() {
                            remedies.push(Remedy::advisory(
                                subject(&index.id, format!("catalogue.products[id={}].parameterDomains", index.product_id), &index.id, &index.id),
                                copy("Enter an allowed value for the parameters of the variant, or extend the allowed values.", "Für die Parameter der Variante einen zulässigen Wert eingeben oder die zulässigen Werte ergänzen."),
                            ));
                        }
                        remedies
                    }
                ));
            }
        }
    }
    if failed == 0 {
        report.push(pass(
            "iso16757.1.10.bim",
            "1",
            "10",
            catalogue_subject(),
            copy("BIM embedding geometry", "BIM-Einbettungsgeometrie"),
            copy(
                format!("Every product index leads to a geometry for BIM embedding. Number of indexes: {}.", catalogue.product_indexes.len()),
                format!("Jeder Produktindex führt zu einer Geometrie für die BIM-Einbettung. Anzahl der Indizes: {}.", catalogue.product_indexes.len()),
            ),
        ));
    }
}
