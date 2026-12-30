//! 🗂️ VDI 3805 catalog file header, historical sheet, edition profile and operative sheet coverage checks.

use super::*;

/// 🗂️ Catalog file header checks of [`check_catalog_integrity`] (header version, building-system number, created date, manufacturer, charset).
pub(super) fn check_catalog_file_header(document: &Vdi3805Snapshot, out: &mut Vec<CheckResult>) {
    let file = &document.catalog.file;
    let expected_hv = "3805";
    let hv_ok = file.header_version == expected_hv;
    let mut hv = CheckResult::assess(
        "vdi3805.1.headerVersion",
        part_label(1),
        clause("1", "4.1"),
        subject_dataset(),
        copy("Manufacturer file header version", "Herstellerdatei-Kopfversion"),
    )
    .annex(ANNEX)
    .status(if hv_ok { CheckStatus::Pass } else { CheckStatus::Fail });
    if hv_ok {
        hv = hv.explanation(copy("The header version names VDI 3805.", "Die Kopfversion nennt VDI 3805."));
    } else {
        hv = hv
            .explanation(copy(format!("The header version `{}` must be `{expected_hv}`.", file.header_version), format!("Die Kopfversion `{}` muss `{expected_hv}` sein.", file.header_version)))
            .remedy(Remedy::one_of(SubjectRef::new("", "catalog.file.headerVersion", copy("Header version", "Kopfversion")), codes(&[expected_hv]), copy("Set the header version to 3805.", "Kopfversion auf 3805 setzen.")));
    }
    out.push(unsourced(hv.build(), "the content of the header version", "den Inhalt der Kopfversion"));

    let sheets: BTreeSet<u16> = document.catalog.products.iter().map(|p| p.sheet.0).collect();
    let bsn = &file.building_system_number;
    let numeric = |code: &String| !code.is_empty() && code.chars().all(|c| c.is_ascii_digit());
    let codes_ok = numeric(&bsn.system_code) && numeric(&bsn.subsystem);
    let bsn_ok = codes_ok && bsn.sequence >= 1;
    let mut bs = CheckResult::assess(
        "vdi3805.1.buildingSystemNumber",
        part_label(1),
        clause("1", "4.2"),
        subject_dataset(),
        copy("Building system number", "Gewerknummer"),
    )
    .annex(ANNEX)
    .minimum(
        Quantity::new(QuantityKind::Dimensionless, if codes_ok { bsn.sequence as f64 } else { 0.5 }),
        Quantity::new(QuantityKind::Dimensionless, 1.0),
    )
    .status(if bsn_ok { CheckStatus::Pass } else { CheckStatus::Fail });
    if bsn_ok {
        let (held_en, held_de) = if sheets.is_empty() { ("there are no products".to_owned(), "es gibt keine Produkte".to_owned()) } else { (format!("the products belong to the sheets {}", places(&sheets)), format!("die Produkte gehören zu den Blättern {}", places(&sheets))) };
        bs = bs.explanation(copy(format!("The building system number is {}; {held_en}.", bsn.render()), format!("Die Gewerknummer ist {}; {held_de}.", bsn.render())));
    } else {
        bs = bs.explanation(copy(
            format!("The building system number `{}` needs a numeric system code, a numeric subsystem and a sequence of at least 1.", bsn.render()),
            format!("Die Gewerknummer `{}` braucht einen numerischen Systemcode, ein numerisches Teilsystem und eine laufende Nummer ab 1.", bsn.render()),
        ));
        for (leaf, name, code) in [("systemCode", copy("System code", "Systemcode"), &bsn.system_code), ("subsystem", copy("Subsystem", "Teilsystem"), &bsn.subsystem)] {
            if !numeric(code) {
                bs = bs.remedy(Remedy::advisory(SubjectRef::new("", format!("catalog.file.buildingSystemNumber.{leaf}"), name), copy("Enter the number of the trade the products belong to.", "Nummer des Gewerks eintragen, zu dem die Produkte gehören.")));
            }
        }
        if bsn.sequence < 1 {
            bs = bs.remedy(Remedy::at_least(
                SubjectRef::new("", "catalog.file.buildingSystemNumber.sequence", copy("Sequence", "Laufende Nummer")),
                Quantity::new(QuantityKind::Dimensionless, 0.0),
                Quantity::new(QuantityKind::Dimensionless, 1.0),
                copy("Set the sequence to at least 1.", "Laufende Nummer auf mindestens 1 setzen."),
            ));
        }
    }
    out.push(unsourced(bs.build(), "the format of the building system number", "das Format der Gewerknummer"));

    out.push(file_date(document));

    for (key, geom) in document.geometry.iter() {
        let refusal = map_id_refusal(key);
        let ok = key == &geom.id && refusal.is_none();
        let mut gk = CheckResult::assess(
            format!("vdi3805.1.geometry.idKey.{key}"),
            part_label(1),
            clause("1", "5.2"),
            subject_dataset(),
            copy("Geometry key", "Schlüssel der Geometrie"),
        )
        .annex(ANNEX)
        .status(if ok { CheckStatus::Pass } else { CheckStatus::Fail });
        if ok {
            gk = gk.explanation(copy(format!("The key of the geometry `{key}` matches its id."), format!("Der Schlüssel der Geometrie `{key}` entspricht ihrer ID.")));
        } else if let Some(reason) = refusal {
            gk = gk.explanation(reason).remedy(Remedy::advisory(SubjectRef::new(key, "geometry", copy("Geometry id", "Geometrie-ID")), copy("Rename the geometry in the source file, also where products refer to it, and import the file again.", "Geometrie in der Quelldatei umbenennen, auch in den Verweisen der Produkte, und die Datei erneut importieren.")));
        } else {
            gk = gk
                .explanation(copy(format!("The geometry with the key `{key}` has the id `{}`.", geom.id), format!("Die Geometrie mit dem Schlüssel `{key}` hat die ID `{}`.", geom.id)))
                .remedy(Remedy::one_of(
                    SubjectRef::new(key, format!("geometry[id={key}].id"), copy("Geometry id", "Geometrie-ID")),
                    vec![key.clone()],
                    copy("Set the id to the key.", "ID auf den Schlüssel setzen."),
                ));
        }
        out.push(unsourced_unless(ok || key != &geom.id, gk.build(), "a rule for the characters of an id", "eine Regel für die Zeichen einer ID"));
    }
    for (key, curve) in document.curves.iter() {
        let refusal = map_id_refusal(key);
        let ok = key == &curve.id && refusal.is_none();
        let mut ck = CheckResult::assess(
            format!("vdi3805.1.curve.idKey.{key}"),
            part_label(1),
            clause("1", "5.1"),
            subject_dataset(),
            copy("Curve key", "Schlüssel der Kennlinie"),
        )
        .annex(ANNEX)
        .status(if ok { CheckStatus::Pass } else { CheckStatus::Fail });
        if ok {
            ck = ck.explanation(copy(format!("The key of the curve `{key}` matches its id."), format!("Der Schlüssel der Kennlinie `{key}` entspricht ihrer ID.")));
        } else if let Some(reason) = refusal {
            ck = ck.explanation(reason).remedy(Remedy::advisory(SubjectRef::new(key, "curves", copy("Curve id", "Kennlinien-ID")), copy("Rename the curve in the source file, also where products refer to it, and import the file again.", "Kennlinie in der Quelldatei umbenennen, auch in den Verweisen der Produkte, und die Datei erneut importieren.")));
        } else {
            ck = ck
                .explanation(copy(format!("The curve with the key `{key}` has the id `{}`.", curve.id), format!("Die Kennlinie mit dem Schlüssel `{key}` hat die ID `{}`.", curve.id)))
                .remedy(Remedy::one_of(
                    SubjectRef::new(key, format!("curves[id={key}].id"), copy("Curve id", "Kennlinien-ID")),
                    vec![key.clone()],
                    copy("Set the id to the key.", "ID auf den Schlüssel setzen."),
                ));
        }
        out.push(unsourced_unless(ok || key != &curve.id, ck.build(), "a rule for the characters of an id", "eine Regel für die Zeichen einer ID"));
    }

    let named = !file.manufacturer.trim().is_empty();
    let mfr_match = named
        && document.catalog.products.iter().all(|p| p.identity.manufacturer_code == file.manufacturer);
    let mut mf = CheckResult::assess(
        "vdi3805.1.manufacturer",
        part_label(1),
        clause("1", "4.1"),
        subject_dataset(),
        copy("Manufacturer code", "Herstellercode"),
    )
    .annex(ANNEX)
    .status(if mfr_match { CheckStatus::Pass } else { CheckStatus::Fail });
    if named && document.catalog.products.is_empty() {
        mf = mf.not_applicable(copy(format!("No product is entered, so the manufacturer `{}` is compared with no code.", file.manufacturer), format!("Kein Produkt eingetragen; der Hersteller `{}` wird mit keinem Code verglichen.", file.manufacturer)));
    } else if mfr_match {
        mf = mf.explanation(copy(
            format!("The manufacturer `{}` matches the codes of the products.", file.manufacturer),
            format!("Der Hersteller `{}` entspricht den Codes der Produkte.", file.manufacturer),
        ));
    } else {
        mf = mf
            .explanation(copy(
                format!("The manufacturer `{}` must match the code of every product.", file.manufacturer),
                format!("Der Hersteller `{}` muss mit dem Code jedes Produkts übereinstimmen.", file.manufacturer),
            ))
            .remedy(choice(
                SubjectRef::new("", "catalog.file.manufacturer", copy("Manufacturer", "Hersteller")),
                shared_manufacturer(document).into_iter().filter(|code| *code != file.manufacturer).collect(),
                copy("Use one manufacturer code in the file header and in every product.", "Im Dateikopf und in jedem Produkt denselben Herstellercode verwenden."),
            ));
    }
    out.push(unsourced_unless(named, mf.build(), "the manufacturer code as a mandatory entry", "den Herstellercode als Pflichtangabe"));

    let charset_ok = matches!(file.charset.as_str(), "UTF-8" | "utf-8" | "ISO-8859-1" | "CP1252");
    let mut cs = CheckResult::assess(
        "vdi3805.1.charset",
        part_label(1),
        clause("1", "4.1"),
        subject_dataset(),
        copy("Manufacturer file charset", "Zeichensatz der Herstellerdatei"),
    )
    .annex(ANNEX)
    .status(if charset_ok { CheckStatus::Pass } else { CheckStatus::Fail });
    if charset_ok {
        cs = cs.explanation(copy(format!("The charset `{}` is in the list of this program.", file.charset), format!("Der Zeichensatz `{}` steht in der Liste dieses Programms.", file.charset)));
    } else {
        cs = cs
            .explanation(copy(format!("The charset `{}` is not in the list of this program.", file.charset), format!("Der Zeichensatz `{}` steht nicht in der Liste dieses Programms.", file.charset)))
            .remedy(Remedy::one_of(
                SubjectRef::new("", "catalog.file.charset", copy("Charset", "Zeichensatz")),
                vec!["UTF-8".into(), "ISO-8859-1".into(), "CP1252".into()],
                copy("Choose an admitted charset, preferably UTF-8.", "Zugelassenen Zeichensatz wählen, vorzugsweise UTF-8."),
            ));
    }
    out.push(unsourced(cs.build(), "the list of charsets", "die Liste der Zeichensätze"));
}

/// 🗓️ States the file date. Its form is a rule of this program; how it relates to the correction date is not judged, see [`date_rules`].
fn file_date(document: &Vdi3805Snapshot) -> CheckResult {
    let created = &document.catalog.file.created;
    let check = CheckResult::assess("vdi3805.1.created", part_label(1), clause("1", "4.3"), subject_dataset(), copy("Manufacturer file created date", "Erstellungsdatum der Herstellerdatei")).annex(ANNEX);
    if file_month(created).is_some() {
        return check.evidence_only(CheckStatus::Info).explanation(date_rules(document)).build();
    }
    let stamp = document.correction_as_of;
    let month = (stamp.year >= 1990 && (1..=12).contains(&stamp.month)).then(|| format!("{:04}-{:02}-01", stamp.year, stamp.month));
    let check = check
        .status(CheckStatus::Fail)
        .explanation(copy(format!("The file date `{created}` is not a date of the form YYYY-MM-DD."), format!("Das Dateidatum `{created}` ist kein Datum der Form JJJJ-MM-TT.")))
        .remedy(choice(
            SubjectRef::new("", "catalog.file.created", copy("File date", "Dateidatum")),
            month.into_iter().collect(),
            copy("Set the file date to the month of the correction date.", "Dateidatum auf den Monat des Berichtigungsstands setzen."),
        ));
    unsourced(check.build(), "the form of the file date", "die Form des Dateidatums")
}

pub(super) fn check_historical(document: &Vdi3805Snapshot) -> Vec<CheckResult> {
    let mut out = Vec::new();
    for (product, row) in document.catalog.products.iter().zip(document.catalog.product_paths()) {
        let entry = SHEET_ENTRIES.iter().find(|entry| entry.id == product.sheet);
        if entry.is_some_and(|e| e.status == SchemaStatus::HistoricalProposal) {
            let mut b = CheckResult::assess(
                format!("vdi3805.{}.historical.{}", product.sheet.0, product.id),
                part_label(product.sheet.0),
                clause(&product.sheet.0.to_string(), "status"),
                subject_product(product),
                copy("Historical proposal sheet", "Historisches Vorschlagsblatt"),
            )
            .annex(ANNEX);
            if document.strict_mode {
                b = b
                    .status(CheckStatus::Fail)
                    .explanation(copy("Historical proposal sheet not allowed in strict mode.", "Historisches Vorschlagsblatt im strengen Modus nicht zulässig."))
                    .remedy(Remedy::advisory(
                        SubjectRef::new(&product.id, product_path(&product.id, "sheet"), copy("Product sheet", "Produktblatt")),
                        copy("Assign the product to the published sheet of its product group, or remove it.", "Produkt dem veröffentlichten Blatt seiner Produktgruppe zuordnen oder entfernen."),
                    ))
                    .remedy(Remedy::exactly(
                        SubjectRef::new("", "strictMode", copy("Strict mode", "Strenger Modus")),
                        Quantity::new(QuantityKind::Dimensionless, 1.0),
                        Quantity::new(QuantityKind::Dimensionless, 0.0),
                        copy("Turn the strict mode off; the product then stays unverified.", "Strengen Modus ausschalten; das Produkt bleibt dann ungeprüft."),
                    ));
            } else {
                b = b.status(CheckStatus::UnverifiedBasis).explanation(copy(
                    format!("Sheet {} exists only as a historical proposal, so the product has no published basis. The strict mode is off and this is not counted as a failure.", product.sheet.0),
                    format!("Blatt {} gibt es nur als historischen Vorschlag; das Produkt hat keine veröffentlichte Grundlage. Der strenge Modus ist aus, daher zählt dies nicht als Verstoß.", product.sheet.0),
                ));
            }
            out.extend(addressed(vec![b.build()], &product.id, &row));
        }
    }
    out
}

pub(super) fn check_edition_profiles(document: &Vdi3805Snapshot) -> Vec<CheckResult> {
    let mut out = Vec::new();
    for (key, profile) in document.edition_profile.iter() {
        let Ok(sheet) = key.parse::<u16>() else { continue };
        let keys = sheet_mandatory_keys(sheet, *profile);
        let missing_in = |product: &CatalogueProduct| -> Vec<&'static str> {
            let kv = record_kv(&product.records);
            let held = |key: &str| kv.get(key).is_some_and(|value| !value.trim().is_empty());
            keys.iter().copied().filter(|key| !held(key) && !(*key == "product_group" && !product.identity.product_group.trim().is_empty())).collect()
        };
        let members: Vec<_> = document.catalog.products.iter().filter(|p| p.sheet.0 == sheet).map(|product| (product, missing_in(product))).collect();
        let governing = members.iter().rev().max_by_key(|(_, missing)| missing.len());
        let mut b = CheckResult::assess(
            format!("vdi3805.{sheet}.edition_profile"),
            part_label(sheet),
            clause(&sheet.to_string(), "edition"),
            subject_dataset(),
            copy("Edition profile selection", "Editionsprofilwahl"),
        )
        .annex(ANNEX);
        let Some((product, missing)) = governing else {
            out.push(b.not_applicable(copy(format!("No product for multi-profile sheet {sheet}."), format!("Kein Produkt für Mehrprofil-Blatt {sheet}."))).build());
            continue;
        };
        if keys.is_empty() {
            continue;
        }
        let (whose_en, whose_de) = if members.len() == 1 { (String::new(), String::new()) } else { (format!(", product `{}`", product.id), format!(", Produkt `{}`", product.id)) };
        let profile = profile_name(*profile);
        b = b
            .utilization(Quantity::new(QuantityKind::Dimensionless, missing.len() as f64), Quantity::new(QuantityKind::Dimensionless, 1.0))
            .status(if missing.is_empty() { CheckStatus::Pass } else { CheckStatus::Fail });
        if missing.is_empty() {
            b = b.explanation(copy(format!("The product holds the mandatory attributes of sheet {sheet} ({}).", profile.en), format!("Das Produkt enthält die Pflichtattribute von Blatt {sheet} ({}).", profile.de)));
        } else {
            b = b.explanation(copy(
                format!("Sheet {sheet} ({}){whose_en}: missing attributes: {}.", profile.en, listed_attributes(missing).en),
                format!("Blatt {sheet} ({}){whose_de}: fehlende Attribute: {}.", profile.de, listed_attributes(missing).de),
            ));
            b = remedied(b, missing.iter().map(|key| if *key == "product_group" { product_group_remedy(product) } else { mandatory_attribute_remedy(product, key) }));
        }
        out.push(unsourced(b.build(), "the mandatory attributes of the sheet", "die Pflichtattribute des Blatts"));
    }
    out
}

pub(super) fn check_operative_sheet_coverage(document: &Vdi3805Snapshot) -> Vec<CheckResult> {
    let missing: Vec<u16> = SHEET_ENTRIES
        .iter()
        .filter(|e| is_operative(e.status) && e.id.0 != 1)
        .filter(|e| !document.catalog.products.iter().any(|p| p.sheet == e.id))
        .map(|e| e.id.0)
        .collect();
    if missing.is_empty() {
        return Vec::new();
    }
    vec![CheckResult::assess(
        "vdi3805.coverage.operative",
        part_label(1),
        clause("1", "scope"),
        subject_dataset(),
        copy("Coverage of the published sheets", "Abdeckung der veröffentlichten Blätter"),
    )
    .annex(ANNEX)
    .not_applicable(copy(
        format!("{} published sheets have no product, for example {}.", missing.len(), places(missing.iter().take(8))),
        format!("{} veröffentlichte Blätter haben kein Produkt, zum Beispiel {}.", missing.len(), places(missing.iter().take(8))),
    ))
    .build()]
}
