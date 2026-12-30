//! 🔥️ VDI 3805 heat generator and operative sheet checks.

use super::*;

pub(super) fn check_heat_generator(product: &CatalogueProduct, attrs: &HeatGeneratorAttributes) -> Vec<CheckResult> {
    let mut out = Vec::new();
    let article = product.id.as_str();
    let subject = subject_product(product);
    let part = part_label(3);
    let mut qn = CheckResult::assess(format!("vdi3805.3.qn.{article}"), part.clone(), clause("3", "4.1"), subject.clone(), copy("Nominal heat output", "Nennwärmeleistung"))
        .annex(ANNEX)
        .minimum(Quantity::new(QuantityKind::Power, attrs.nominal_heat_output_w), Quantity::new(QuantityKind::Power, 1.0));
    if attrs.nominal_heat_output_w >= 1.0 {
        qn = qn.explanation(copy(format!("The nominal heat output is {:.0} W.", attrs.nominal_heat_output_w), format!("Die Nennwärmeleistung beträgt {:.0} W.", attrs.nominal_heat_output_w)));
    } else {
        qn = qn
            .explanation(copy("The nominal heat output is missing or below 1 W.", "Die Nennwärmeleistung fehlt oder liegt unter 1 W."))
            .remedy(Remedy::at_least(
                SubjectRef::new(article, product_path(article, "configuration.attributes.nominalHeatOutputW"), copy("Nominal heat output", "Nennwärmeleistung")),
                Quantity::new(QuantityKind::Power, attrs.nominal_heat_output_w),
                Quantity::new(QuantityKind::Power, 1.0),
                copy("Enter the nominal heat output from the supplier data, at least 1 W.", "Nennwärmeleistung aus den Herstellerdaten eintragen, mindestens 1 W."),
            ));
    }
    out.push(unsourced_unless(attrs.nominal_heat_output_w < 0.0, qn.build(), "a smallest nominal heat output", "eine kleinste Nennwärmeleistung"));

    let fuel_ok = !attrs.fuel_type.trim().is_empty();
    let mut fuel = CheckResult::assess(format!("vdi3805.3.fuel.{article}"), part.clone(), clause("3", "4.2"), subject.clone(), copy("Fuel / energy type", "Brennstoff-/Energieträger"))
        .annex(ANNEX)
        .status(if fuel_ok { CheckStatus::Pass } else { CheckStatus::Fail });
    if fuel_ok {
        let name = semio_s_artifact_norm_vdi3805_checks::names::fuel_type_name(&attrs.fuel_type);
        fuel = fuel.explanation(copy(format!("Fuel type: {}.", name.en), format!("Energieträger: {}.", name.de)));
    } else {
        fuel = fuel
            .explanation(copy("Fuel type is empty.", "Energieträger fehlt."))
            .remedy(Remedy::one_of(
                SubjectRef::new(article, product_path(article, "configuration.attributes.fuelType"), copy("Fuel type", "Energieträger")),
                attribute_options("fuel_type"),
                copy("Choose an energy carrier of the code list.", "Energieträger aus der Codeliste wählen."),
            ));
    }
    out.push(unsourced(fuel.build(), "the energy carrier as a mandatory entry", "den Energieträger als Pflichtangabe"));

    let (flow_min, flow_max) = (registry_limit(FLOW_TEMPERATURE_MIN), registry_limit(FLOW_TEMPERATURE_MAX));
    let flow_ok = attrs.flow_temp_max_c >= flow_min && attrs.flow_temp_max_c <= flow_max;
    let mut flow = CheckResult::assess(
        format!("vdi3805.3.flowTempMaxC.{article}"),
        part.clone(),
        clause("3", "4.3"),
        subject.clone(),
        copy("Maximum flow temperature", "Maximale Vorlauftemperatur"),
    )
    .annex(ANNEX)
    .status(if flow_ok { CheckStatus::Pass } else { CheckStatus::Fail });
    if flow_ok {
        flow = flow.explanation(copy(format!("t_flow,max = {:.1} °C.", attrs.flow_temp_max_c), format!("t_VL,max = {} °C.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", attrs.flow_temp_max_c)))));
    } else {
        flow = flow
            .explanation(copy(format!("The maximum flow temperature must lie between {flow_min} and {flow_max} °C."), format!("Die maximale Vorlauftemperatur muss zwischen {} und {} °C liegen.", semio_s_plugin_norm_compliance::german_number(flow_min), semio_s_plugin_norm_compliance::german_number(flow_max))))
            .remedy(Remedy::exactly(
                SubjectRef::new(article, attr_leaf_path(article, "flowTempMaxC"), copy("Flow temperature max", "Vorlauftemperatur max")),
                semio_s_plugin_norm_compliance::temperature_c(attrs.flow_temp_max_c),
                semio_s_plugin_norm_compliance::temperature_c(attrs.flow_temp_max_c.max(flow_min).min(flow_max)),
                copy(format!("Move the maximum flow temperature into {flow_min} to {flow_max} °C."), format!("Maximale Vorlauftemperatur in den Bereich {} bis {} °C bringen.", semio_s_plugin_norm_compliance::german_number(flow_min), semio_s_plugin_norm_compliance::german_number(flow_max))),
            ));
    }
    out.push(rests_on_rows(false, flow.build(), &[FLOW_TEMPERATURE_MIN, FLOW_TEMPERATURE_MAX]));

    let return_min = registry_limit(RETURN_TEMPERATURE_MIN);
    let ret_ok = attrs.return_temp_min_c >= return_min && attrs.return_temp_min_c < attrs.flow_temp_max_c.max(flow_min);
    let mut ret = CheckResult::assess(
        format!("vdi3805.3.returnTempMinC.{article}"),
        part,
        clause("3", "4.4"),
        subject,
        copy("Minimum return temperature", "Minimale Rücklauftemperatur"),
    )
    .annex(ANNEX)
    .status(if ret_ok { CheckStatus::Pass } else { CheckStatus::Fail });
    if ret_ok {
        ret = ret.explanation(copy(format!("t_return,min = {:.1} °C.", attrs.return_temp_min_c), format!("t_RL,min = {} °C.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", attrs.return_temp_min_c)))));
    } else {
        let required = if attrs.return_temp_min_c < return_min { return_min } else { (attrs.flow_temp_max_c - 20.0).clamp(20.0, 70.0) };
        ret = ret
            .explanation(copy(format!("The minimum return temperature must be at least {return_min} °C and lie below the maximum flow temperature."), format!("Die minimale Rücklauftemperatur muss mindestens {} °C betragen und unter der maximalen Vorlauftemperatur liegen.", semio_s_plugin_norm_compliance::german_number(return_min))))
            .remedy(Remedy::exactly(
                SubjectRef::new(article, attr_leaf_path(article, "returnTempMinC"), copy("Return temperature min", "Rücklauftemperatur min")),
                semio_s_plugin_norm_compliance::temperature_c(attrs.return_temp_min_c),
                semio_s_plugin_norm_compliance::temperature_c(required),
                copy(format!("Set the minimum return temperature to {required:.0} °C."), format!("Minimale Rücklauftemperatur auf {required:.0} °C setzen.")),
            ));
    }
    let reversed = attrs.flow_temp_max_c > 0.0 && attrs.return_temp_min_c >= attrs.flow_temp_max_c;
    out.push(rests_on_rows(reversed, ret.build(), &[RETURN_TEMPERATURE_MIN, FLOW_TEMPERATURE_MIN]));
    out
}

pub(super) fn check_operative_sheet(document: &Vdi3805Snapshot, product: &CatalogueProduct) -> Vec<CheckResult> {
    let mut out = Vec::new();
    let article = product.id.as_str();
    let sheet = product.sheet.0;
    let entry = SHEET_ENTRIES.iter().find(|entry| entry.id.0 == sheet);
    let status = entry.map(|e| e.status).unwrap_or(SchemaStatus::Reserved);
    if status == SchemaStatus::Reserved {
        return vec![CheckResult::assess(
            format!("vdi3805.{sheet}.reserved.{article}"),
            part_label(sheet),
            clause(&sheet.to_string(), "scope"),
            subject_product(product),
            copy("Reserved sheet", "Reserviertes Blatt"),
        )
        .annex(ANNEX)
        .status(CheckStatus::Fail)
        .explanation(copy(format!("VDI 3805 has no published product sheet {sheet}."), format!("Zu VDI 3805 ist kein Produktblatt {sheet} veröffentlicht.")))
        .remedy(Remedy::advisory(
            SubjectRef::new(article, product_path(article, "sheet"), copy("Product sheet", "Produktblatt")),
            copy("Assign the product to the published sheet of its product group.", "Produkt dem veröffentlichten Blatt seiner Produktgruppe zuordnen."),
        ))
        .build()];
    }
    if status == SchemaStatus::HistoricalProposal {
        return Vec::new();
    }
    let profile = profile_for_sheet(document, sheet);
    let keys = sheet_mandatory_keys(sheet, profile);
    let kv = record_kv(&product.records);
    let profile = profile_name(profile);
    let generic_entries = match &product.configuration.attributes {
        SheetAttributes::Generic(g) => g.entries.clone(),
        _ => GenericAttributes::from_map(&kv).entries,
    };
    let mut missing = Vec::new();
    for key in keys {
        let present = match *key {
            "product_group" => !product.identity.product_group.trim().is_empty() || kv.get("product_group").is_some_and(|v| !v.trim().is_empty()) || generic_entries.iter().any(|e| e.key.eq_ignore_ascii_case("product_group") && !e.value.trim().is_empty()),
            other => {
                kv.get(other).is_some_and(|v| !v.trim().is_empty())
                    || generic_entries.iter().any(|e| e.key.eq_ignore_ascii_case(other) && !e.value.trim().is_empty())
            }
        };
        if !present {
            missing.push(*key);
        }
    }
    let title_ok = !product.title.is_empty() && product.title.iter().any(|t| t.locale == "en" || t.locale == "de");
    let identity_ok = !product.identity.article_number.is_empty() && product.id == product.identity.article_number;
    let mut b = CheckResult::assess(
        format!("vdi3805.{sheet}.mandatory.{article}"),
        part_label(sheet),
        clause(&sheet.to_string(), "4.1"),
        subject_product(product),
        copy("Mandatory Blatt attributes", "Pflichtattribute des Blatts"),
    )
    .annex(ANNEX);
    let defects = missing.len() + usize::from(!title_ok) + usize::from(!identity_ok);
    b = b
        .utilization(Quantity::new(QuantityKind::Dimensionless, defects as f64), Quantity::new(QuantityKind::Dimensionless, 1.0))
        .status(if defects == 0 { CheckStatus::Pass } else { CheckStatus::Fail });
    if defects == 0 {
        b = b.explanation(copy(
            format!("The native records hold the mandatory attributes of sheet {sheet} ({}).", profile.en),
            format!("Die nativen Sätze enthalten die Pflichtattribute von Blatt {sheet} ({}).", profile.de),
        ));
    } else {
        let mut findings = Vec::new();
        let mut remedies: Vec<Remedy> = missing.iter().map(|key| if *key == "product_group" { product_group_remedy(product) } else { mandatory_attribute_remedy(product, key) }).collect();
        if !missing.is_empty() {
            let names = listed_attributes(&missing);
            findings.push(copy(format!("missing attributes: {}", names.en), format!("fehlende Attribute: {}", names.de)));
        }
        if !title_ok {
            findings.push(copy("the title has neither a German nor an English text", "der Titel hat weder einen deutschen noch einen englischen Text"));
            remedies.push(Remedy::advisory(SubjectRef::new(article, product_path(article, "title"), copy("Product title", "Produkttitel")), copy("Enter the product title.", "Produkttitel eintragen.")));
        }
        if !identity_ok {
            findings.push(copy("the product id is not the article number", "die Produkt-ID ist nicht die Artikelnummer"));
            remedies.extend(identity_remedies(product));
        }
        let joined = |pick: fn(&LocalizedCopy) -> &String| findings.iter().map(|finding| pick(finding).as_str()).collect::<Vec<_>>().join("; ");
        b = b.explanation(copy(
            format!("Sheet {sheet} ({}): {}.", profile.en, joined(|finding| &finding.en)),
            format!("Blatt {sheet} ({}): {}.", profile.de, joined(|finding| &finding.de)),
        ));
        b = remedied(b, remedies);
    }
    out.push(unsourced_unless(!identity_ok && !product.identity.article_number.is_empty(), b.build(), "the mandatory attributes of the sheet", "die Pflichtattribute des Blatts"));

    for (ei, entry) in generic_entries.iter().enumerate() {
        let key_ok = !entry.key.is_empty();
        let mut kc = CheckResult::assess(
            format!("vdi3805.{sheet}.generic.key.{article}.{ei}"),
            part_label(sheet),
            clause(&sheet.to_string(), "4.1"),
            subject_product(product),
            copy("Attribute key", "Schlüssel des Attributs"),
        )
        .annex(ANNEX)
        .status(if key_ok { CheckStatus::Pass } else { CheckStatus::Fail });
        if key_ok {
            kc = kc.explanation(copy(format!("Attribute {} has the key `{}`.", ei + 1, entry.key), format!("Attribut {} hat den Schlüssel `{}`.", ei + 1, entry.key)));
        } else {
            kc = kc.explanation(copy(format!("Attribute {} has no key.", ei + 1), format!("Attribut {} hat keinen Schlüssel.", ei + 1))).remedy(Remedy::advisory(
                SubjectRef::new(article, product_path(article, &format!("configuration.attributes.entries[{ei}].key")), copy("Attribute key", "Attributschlüssel")),
                copy("Enter the key of the attribute.", "Schlüssel des Attributs eintragen."),
            ));
        }
        out.push(unsourced(kc.build(), "a rule that every attribute has a key", "eine Regel, dass jedes Attribut einen Schlüssel hat"));
        if sheet_numeric_bounds(sheet).iter().any(|(k, _, _)| *k == entry.key) || keys.iter().any(|k| *k == entry.key) {
            let (value_ok, value_metric) = if let Some(codes) = code_list_for_key(&entry.key) {
                let ok = codes.iter().any(|c| *c == entry.value.as_str());
                (ok, if ok { 1.0 } else { 0.0 })
            } else if let Ok(v) = entry.value.parse::<f64>() {
                (true, v.abs().max(1e-12))
            } else if sheet_numeric_bounds(sheet).iter().any(|(key, _, _)| *key == entry.key) {
                (false, 0.0)
            } else {
                (!entry.value.is_empty(), if entry.value.is_empty() { 0.0 } else { 1.0 })
            };
            let mut vc = CheckResult::assess(
                format!("vdi3805.{sheet}.generic.value.{article}.{ei}"),
                part_label(sheet),
                clause(&sheet.to_string(), "4.1"),
                subject_product(product),
                copy("Attribute value", "Wert des Attributs"),
            )
            .annex(ANNEX)
            .minimum(Quantity::new(QuantityKind::Dimensionless, value_metric), Quantity::new(QuantityKind::Dimensionless, 1e-12))
            .status(if value_ok { CheckStatus::Pass } else { CheckStatus::Fail });
            let (name, value) = (semio_s_artifact_norm_vdi3805_checks::names::attribute_name(&entry.key), semio_s_artifact_norm_vdi3805_checks::names::attribute_value_name(&entry.key, &entry.value));
            if value_ok {
                vc = vc.explanation(copy(
                    format!("{}: the value {} is admitted.", name.en, value.en),
                    format!("{}: Der Wert {} ist zulässig.", name.de, value.de),
                ));
            } else {
                vc = vc
                    .explanation(copy(
                        format!("{}: the value {} is not admitted.", name.en, value.en),
                        format!("{}: Der Wert {} ist unzulässig.", name.de, value.de),
                    ))
                    .remedy(choice(
                        SubjectRef::new(article, product_path(article, &format!("configuration.attributes.entries[{ei}].value")), copy("Attribute value", "Attributwert")),
                        attribute_options(&entry.key),
                        copy(format!("Enter an admitted value: {}.", name.en), format!("Zulässigen Wert eintragen: {}.", name.de)),
                    ));
            }
            if value_ok && entry.value.parse::<f64>().is_ok_and(|value| value == 0.0) {
                vc = left_open(vc, vec![SubjectRef::new(article, product_path(article, &format!("configuration.attributes.entries[{ei}].value")), name)]);
            }
            out.push(unsourced(vc.build(), "the admitted values of the attribute", "die zulässigen Werte des Attributs"));
        }
    }

    for key in keys {
        let Some(codes) = code_list_for_key(key) else { continue };
        let raw = kv.get(*key).cloned().or_else(|| generic_entries.iter().find(|e| e.key.eq_ignore_ascii_case(key)).map(|e| e.value.clone())).unwrap_or_default();
        if raw.is_empty() {
            continue;
        }
        let ord = codes.iter().position(|c| *c == raw.as_str()).map(|i| (i + 1) as f64).unwrap_or(0.0);
        let ok = ord > 0.0;
        let label = semio_s_artifact_norm_vdi3805_checks::names::attribute_label(key);
        let (name, value) = (semio_s_artifact_norm_vdi3805_checks::names::attribute_name(key), semio_s_artifact_norm_vdi3805_checks::names::attribute_value_name(key, &raw));
        let mut c = CheckResult::assess(
            format!("vdi3805.{sheet}.domain.{key}.{article}"),
            part_label(sheet),
            clause(&sheet.to_string(), "4.1"),
            subject_product(product),
            copy(format!("Sheet {sheet}, admitted values: {}", label.en), format!("Blatt {sheet}, zulässige Werte: {}", label.de)),
        )
        .annex(ANNEX)
        .minimum(Quantity::new(QuantityKind::Dimensionless, ord), Quantity::new(QuantityKind::Dimensionless, 1.0))
        .status(if ok { CheckStatus::Pass } else { CheckStatus::Fail });
        if ok {
            c = c.explanation(copy(format!("{}: {} is in the code list.", name.en, value.en), format!("{}: {} steht in der Codeliste.", name.de, value.de)));
        } else {
            c = c
                .explanation(copy(format!("{}: {} is not an admitted code.", name.en, value.en), format!("{}: {} ist kein zugelassener Code.", name.de, value.de)))
                .remedy(mandatory_attribute_remedy(product, key));
        }
        out.push(unsourced(c.build(), "the code list of the attribute", "die Codeliste des Attributs"));
    }

    for (key, min_v, max_v) in sheet_numeric_bounds(sheet) {
        let raw = kv.get(*key).cloned().or_else(|| generic_entries.iter().find(|e| e.key.eq_ignore_ascii_case(key)).map(|e| e.value.clone()));
        let Some(raw) = raw.filter(|s| !s.is_empty()) else { continue };
        let Ok(value) = raw.parse::<f64>() else { continue };
        let ok = value >= *min_v && value <= *max_v;
        let (name, label) = (semio_s_artifact_norm_vdi3805_checks::names::attribute_name(key), semio_s_artifact_norm_vdi3805_checks::names::attribute_label(key));
        let mut c = CheckResult::assess(
            format!("vdi3805.{sheet}.range.{key}.{article}"),
            part_label(sheet),
            clause(&sheet.to_string(), "4.2"),
            subject_product(product),
            copy(format!("Sheet {sheet}, range: {}", label.en), format!("Blatt {sheet}, Bereich: {}", label.de)),
        )
        .annex(ANNEX)
        .utilization(Quantity::new(QuantityKind::Dimensionless, value), Quantity::new(QuantityKind::Dimensionless, *max_v))
        .status(if ok { CheckStatus::Pass } else { CheckStatus::Fail });
        if ok {
            c = c.explanation(copy(format!("{}: {value} lies within {min_v} to {max_v}.", name.en), format!("{}: {} liegt zwischen {} und {}.", name.de, semio_s_plugin_norm_compliance::german_number(value), semio_s_plugin_norm_compliance::german_number(min_v), semio_s_plugin_norm_compliance::german_number(max_v))));
        } else {
            c = c
                .explanation(copy(format!("{}: {value} lies outside {min_v} to {max_v}.", name.en), format!("{}: {} liegt außerhalb von {} bis {}.", name.de, semio_s_plugin_norm_compliance::german_number(value), semio_s_plugin_norm_compliance::german_number(min_v), semio_s_plugin_norm_compliance::german_number(max_v))))
                .remedy(mandatory_attribute_remedy(product, key));
        }
        out.push(unsourced(c.build(), "the range of the attribute", "den Bereich des Attributs"));
    }

    for curve_id in &product.configuration.function_refs {
        if let Some(curve) = document.curves.get(curve_id) {
            let mono = curve.points.windows(2).all(|w| w[1].x + 1e-12 >= w[0].x);
            let mut c = CheckResult::assess(
                format!("vdi3805.{sheet}.curve.{article}.{curve_id}"),
                part_label(sheet),
                clause(&sheet.to_string(), "5.1"),
                subject_product(product),
                copy("Characteristic data monotonicity", "Kennlinien-Monotonie"),
            )
            .annex(ANNEX)
            .status(if mono { CheckStatus::Pass } else { CheckStatus::Fail });
            if mono {
                c = c.explanation(copy(format!("Curve `{curve_id}`: x never decreases from point to point."), format!("Kennlinie `{curve_id}`: x nimmt von Punkt zu Punkt nie ab.")));
            } else {
                c = c.explanation(copy(format!("Curve `{curve_id}` is not ordered."), format!("Kennlinie `{curve_id}` ist nicht geordnet.")));
                c = remedied(c, curve_order_remedies(curve_id, curve, Course::Free, copy("Order the points by x.", "Punkte nach x ordnen.")));
            }
            out.push(unsourced(c.build(), "a rule for the order of the points", "eine Regel für die Reihenfolge der Punkte"));
        }
    }
    out
}
