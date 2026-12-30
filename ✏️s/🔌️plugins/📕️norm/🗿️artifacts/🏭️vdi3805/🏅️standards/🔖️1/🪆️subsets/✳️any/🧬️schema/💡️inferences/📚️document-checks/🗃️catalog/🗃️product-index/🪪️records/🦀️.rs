//! 🪪️ Product identity and record checks: the identity, the configuration id, the part 7 record and the native part 1 records of one catalogue product. See [`super`].

use super::*;

/// 🪪 Checks the product id against the identity record 100 fields.
pub(super) fn check_product_identity(out: &mut Vec<CheckResult>, product: &semio_s_artifact_norm_vdi3805_model::CatalogueProduct, article: &str) {
    let identity = &product.identity;
    let sheet = product.sheet.0.to_string();
    let native = |field: usize, value: &String| !value.trim().is_empty() && identity_field(product, field).first() == Some(value);
    let parts = [
        (product.id == identity.article_number, copy("the product id is not the article number", "die Produkt-ID ist nicht die Artikelnummer")),
        (native(1, &identity.manufacturer_code), copy("the manufacturer code differs from record 100", "der Herstellercode weicht von Satz 100 ab")),
        (native(2, &identity.product_group), copy("the product group differs from record 100", "die Produktgruppe weicht von Satz 100 ab")),
        (identity_field(product, 3).first() == Some(&product.id), copy("the article number in record 100 is not the product id", "die Artikelnummer in Satz 100 ist nicht die Produkt-ID")),
        (identity_field(product, 4).first().is_some_and(|held| held.trim() == sheet), copy("the sheet in record 100 is not the sheet of the product", "das Blatt in Satz 100 ist nicht das Blatt des Produkts")),
        (second_identities(product).is_empty(), copy("a second record 100 names another product", "ein zweiter Satz 100 nennt ein anderes Produkt")),
    ];
    let met = parts.iter().filter(|(holds, _)| *holds).count();
    let id_ok = met == parts.len();
    let mut idc = CheckResult::assess(
        format!("vdi3805.1.identity.{article}"),
        part_label(1),
        clause("1", "4.1"),
        subject_product(product),
        copy("Product identity consistency", "Produktidentitätskonsistenz"),
    )
    .annex(ANNEX)
    .minimum(Quantity::new(QuantityKind::Dimensionless, met as f64), Quantity::new(QuantityKind::Dimensionless, parts.len() as f64))
    .status(if id_ok { CheckStatus::Pass } else { CheckStatus::Fail });
    if id_ok {
        idc = idc.explanation(copy(
            format!("The product id `{article}`, the manufacturer, the product group and the sheet match record 100."),
            format!("Die Produkt-ID `{article}`, der Hersteller, die Produktgruppe und das Blatt entsprechen Satz 100."),
        ));
    } else {
        let defects: Vec<&LocalizedCopy> = parts.iter().filter(|(holds, _)| !holds).map(|(_, defect)| defect).collect();
        let joined = |pick: fn(&LocalizedCopy) -> &String| defects.iter().map(|defect| pick(defect).as_str()).collect::<Vec<_>>().join("; ");
        idc = idc.explanation(copy(format!("Product `{article}`: {}.", joined(|defect| &defect.en)), format!("Produkt `{article}`: {}.", joined(|defect| &defect.de))));
        idc = remedied(idc, identity_remedies(product));
    }
    let contradicts = |field: usize, value: &String| !value.is_empty() && identity_field(product, field).first().is_some_and(|native| !native.is_empty() && native != value);
    let proven = id_ok || (!identity.article_number.is_empty() && product.id != identity.article_number) || contradicts(1, &identity.manufacturer_code) || contradicts(2, &identity.product_group) || contradicts(3, &product.id) || contradicts(4, &sheet) || !second_identities(product).is_empty();
    out.push(unsourced_unless(proven, idc.build(), "record 100 and its identity fields as mandatory entries", "Satz 100 und seine Identitätsfelder als Pflichtangaben"));
}

/// ⚙ Checks that the configuration id is cfg dot the article number.
pub(super) fn check_product_configuration(out: &mut Vec<CheckResult>, product: &semio_s_artifact_norm_vdi3805_model::CatalogueProduct, article: &str) {
    let expected_cfg = format!("cfg.{article}");
    let cfg_ok = product.configuration.id == expected_cfg;
    let mut cfg = CheckResult::assess(
        format!("vdi3805.1.configuration.id.{article}"),
        part_label(1),
        clause("1", "4.1"),
        subject_product(product),
        copy("Configuration id", "Konfigurations-ID"),
    )
    .annex(ANNEX)
    .minimum(Quantity::new(QuantityKind::Dimensionless, if cfg_ok { 1.0 } else { 0.0 }), Quantity::new(QuantityKind::Dimensionless, 1.0))
    .status(if cfg_ok { CheckStatus::Pass } else { CheckStatus::Fail });
    if cfg_ok {
        cfg = cfg.explanation(copy(format!("The configuration id `{expected_cfg}` matches the product id."), format!("Die Konfigurations-ID `{expected_cfg}` entspricht der Produkt-ID.")));
    } else {
        cfg = cfg
            .explanation(copy(
                format!("The configuration id `{}` must be `{expected_cfg}`.", product.configuration.id),
                format!("Die Konfigurations-ID `{}` muss `{expected_cfg}` sein.", product.configuration.id),
            ))
            .remedy(Remedy::one_of(
                SubjectRef::new(article, product_path(article, "configuration.id"), copy("Configuration id", "Konfigurations-ID")),
                vec![expected_cfg.clone()],
                copy(format!("Set the configuration id to `{expected_cfg}`."), format!("Konfigurations-ID auf `{expected_cfg}` setzen.")),
            ));
    }
    out.push(unsourced(cfg.build(), "the form of the configuration id", "die Form der Konfigurations-ID"));
}

/// 🧾 Checks the native title projection where the sheet uses it.
pub(super) fn check_product_record_700(out: &mut Vec<CheckResult>, product: &semio_s_artifact_norm_vdi3805_model::CatalogueProduct, article: &str) {
    if !semio_s_artifact_norm_vdi3805_model::record_700_projects_title(product.sheet) {
        return;
    }
    let records: Vec<_> = product.records.iter().enumerate().filter(|(_, r)| r.family.0 == "700").collect();
    if !records.is_empty() {
        for (locale, field_i) in [("de", 2usize), ("en", 4usize)] {
            let want = text_in(&product.title, locale);
            let title_in = |rec: &NativeRecord| rec.fields.get(field_i).cloned().unwrap_or_default();
            let matches = |rec: &NativeRecord| !want.trim().is_empty() && title_in(rec) == want;
            let (ri, rec) = records.iter().copied().find(|(_, rec)| !matches(rec)).unwrap_or(records[0]);
            let (ok, got) = (matches(rec), title_in(rec));
            let mut tc = CheckResult::assess(
                format!("vdi3805.1.title.700.{article}.{locale}"),
                part_label(1),
                clause("1", "4.1"),
                subject_product(product),
                copy("Record 700 title", "Satz-700-Titel"),
            )
            .annex(ANNEX)
            .minimum(Quantity::new(QuantityKind::Dimensionless, if ok { 1.0 } else { 0.0 }), Quantity::new(QuantityKind::Dimensionless, 1.0))
            .status(if ok { CheckStatus::Pass } else { CheckStatus::Fail });
            let language = semio_s_artifact_norm_vdi3805_checks::names::language_name(locale);
            if ok {
                tc = tc.explanation(copy(format!("The title in record 700 ({}) matches the product title.", language.en), format!("Der Titel in Satz 700 ({}) entspricht dem Produkttitel.", language.de)));
            } else {
                tc = tc
                    .explanation(copy(
                        format!("The title in record 700 ({}) is `{got}`, the product title is `{want}`.", language.en),
                        format!("Der Titel in Satz 700 ({}) lautet `{got}`, der Produkttitel `{want}`.", language.de),
                    ))
                    .remedy(record_field_remedy(product, ri, field_i, &want, copy("Title in record 700", "Titel in Satz 700"), copy("Enter the product title in record 700.", "Produkttitel in Satz 700 eintragen.")));
                if let Some(position) = product.title.iter().position(|text| text.locale == locale).filter(|_| !got.is_empty()) {
                    tc = tc.remedy(Remedy::one_of(
                        SubjectRef::new(article, product_path(article, &format!("title[{position}].text")), copy("Product title", "Produkttitel")),
                        vec![got.clone()],
                        copy("Take the product title from record 700.", "Produkttitel aus Satz 700 übernehmen."),
                    ));
                }
            }
            out.push(tc.build());
        }
    }
}

/// 📚 Checks that every native record echoes its family code and the identity fields.
pub(super) fn check_native_records(out: &mut Vec<CheckResult>, product: &semio_s_artifact_norm_vdi3805_model::CatalogueProduct, article: &str) {
    for (ri, record) in product.records.iter().enumerate() {
        let family = record.family.0.as_str();
        let head_ok = record.fields.first().map(|f| f.as_str() == family).unwrap_or(false);
        let mut rf = CheckResult::assess(
            format!("vdi3805.1.records.family.{article}.{ri}"),
            part_label(1),
            clause("1", "4.1"),
            subject_product(product),
            copy("Family field of the native record", "Familienfeld des nativen Datensatzes"),
        )
        .annex(ANNEX)
        .status(if head_ok { CheckStatus::Pass } else { CheckStatus::Fail });
        if head_ok {
            rf = rf.explanation(copy(format!("Record {} opens with its family `{family}`.", ri + 1), format!("Satz {} beginnt mit seiner Satzart `{family}`.", ri + 1)));
        } else {
            rf = rf
                .explanation(copy(
                    format!("Record {} must open with its family `{family}`.", ri + 1),
                    format!("Satz {} muss mit seiner Satzart `{family}` beginnen.", ri + 1),
                ))
                .remedy(record_field_remedy(product, ri, 0, family, copy("Record family field", "Datensatz-Familienfeld"), copy(format!("Enter the family `{family}`."), format!("Satzart `{family}` eintragen."))));
        }
        if family.trim().is_empty() {
            rf = left_open(rf, vec![SubjectRef::new(article, product_path(article, &format!("records[{ri}].family")), copy(format!("Family of record {}", ri + 1), format!("Satzart von Satz {}", ri + 1)))]);
        }
        out.push(rf.build());
        if (product.sheet.0 == 22 && record.family.has_part22_correction_fields())
            || (product.sheet.0 == 27 && matches!(family, "710.03" | "710.04" | "710.31" | "710.32"))
            || (family == "700" && !semio_s_artifact_norm_vdi3805_model::record_700_projects_title(product.sheet)) {
            continue;
        }
        for (fi, field) in record.fields.iter().enumerate().skip(1) {
            let ok = !field.is_empty();
            let mut ff = CheckResult::assess(
                format!("vdi3805.1.records.field.{article}.{ri}.{fi}"),
                part_label(1),
                clause("1", "4.1"),
                subject_product(product),
                copy("Native record field", "Natives Datensatzfeld"),
            )
            .annex(ANNEX)
            .minimum(Quantity::new(QuantityKind::Dimensionless, if ok { 1.0 } else { 0.0 }), Quantity::new(QuantityKind::Dimensionless, 1.0));
            if ok {
                ff = ff.explanation(copy(format!("Field {} of record {} is filled.", fi + 1, ri + 1), format!("Feld {} von Satz {} ist gefüllt.", fi + 1, ri + 1)));
            } else {
                ff = ff
                    .explanation(copy(format!("Field {} of record {} is empty.", fi + 1, ri + 1), format!("Feld {} von Satz {} ist leer.", fi + 1, ri + 1)))
                    .remedy(record_field_choice(product, ri, fi, empty_field_options(product, record, fi), copy("Record field", "Datensatzfeld"), copy("Fill the field from the supplier data.", "Feld aus den Herstellerdaten füllen.")));
            }
            out.push(unsourced(ff.build(), "a rule that every field is filled", "eine Regel, dass jedes Feld gefüllt ist"));
        }
    }
}
