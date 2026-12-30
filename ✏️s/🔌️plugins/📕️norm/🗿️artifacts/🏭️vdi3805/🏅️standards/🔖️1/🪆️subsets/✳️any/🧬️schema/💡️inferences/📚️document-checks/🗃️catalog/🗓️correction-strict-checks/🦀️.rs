//! 🗓️ Correction date and strict mode checks: the correction date, its chronology and the strict mode header of the catalog integrity check. See [`super`].

use super::*;

/// 🗓 States the correction date. A month between 1990 and 2100 is a rule of this program; how it relates to the file date is not judged, see [`date_rules`].
pub(super) fn check_correction_date(document: &Vdi3805Snapshot, out: &mut Vec<CheckResult>) {
    let (year, month) = (document.correction_as_of.year, document.correction_as_of.month);
    let check = CheckResult::assess("vdi3805.1.correctionAsOf", part_label(1), clause("1", "4.3"), subject_dataset(), copy("Correction date", "Berichtigungsstand")).annex(ANNEX);
    if (1990..=2100).contains(&year) && (1..=12).contains(&month) {
        out.push(check.evidence_only(CheckStatus::Info).explanation(date_rules(document)).build());
        return;
    }
    let target = |leaf: &str, en: &str, de: &str| SubjectRef::new("", format!("correctionAsOf{leaf}"), copy(en, de));
    let writes = file_month(&document.catalog.file.created)
        .into_iter()
        .flat_map(|(to_year, to_month)| {
            [
                Write { target: target(".year", "Correction year", "Berichtigungsjahr"), kind: QuantityKind::Dimensionless, current: f64::from(year), required: f64::from(to_year) },
                Write { target: target(".month", "Correction month", "Berichtigungsmonat"), kind: QuantityKind::Dimensionless, current: f64::from(month), required: f64::from(to_month) },
            ]
        })
        .filter(|write| write.current != write.required)
        .collect();
    let check = check.status(CheckStatus::Fail).explanation(copy(format!("The correction date {year:04}-{month:02} is not a month between 1990 and 2100."), format!("Der Berichtigungsstand {year:04}-{month:02} ist kein Monat zwischen 1990 und 2100.")));
    let check = remedied(check, joint(target("", "Correction date", "Berichtigungsstand"), writes, copy("Set the correction date to the month of the file.", "Berichtigungsstand auf den Monat der Datei setzen.")));
    out.push(unsourced(check.build(), "the range of the correction date", "den Bereich des Berichtigungsstands"));
}

/// 🔒 Checks the charset and the header version of the strict mode.
pub(super) fn check_strict_mode(document: &Vdi3805Snapshot, out: &mut Vec<CheckResult>) {
    if document.strict_mode {
        let charset_ok = document.catalog.file.charset.eq_ignore_ascii_case("UTF-8");
        let hv_ok = document.catalog.file.header_version == "3805";
        let strict_ok = charset_ok && hv_ok;
        let mut strict_c = CheckResult::assess(
            "vdi3805.1.strictMode",
            part_label(1),
            clause("1", "4.3"),
            subject_dataset(),
            copy("Strict evaluation mode", "Strenger Auswertungsmodus"),
        )
        .annex(ANNEX)
        .minimum(Quantity::new(QuantityKind::Dimensionless, f64::from(u8::from(charset_ok) + u8::from(hv_ok))), Quantity::new(QuantityKind::Dimensionless, 2.0))
        .status(if strict_ok { CheckStatus::Pass } else { CheckStatus::Fail });
        if strict_ok {
            strict_c = strict_c.explanation(copy(
                "The strict mode needs the charset UTF-8 and the header version 3805; both are present.",
                "Der strenge Modus braucht den Zeichensatz UTF-8 und die Kopfversion 3805; beides ist vorhanden.",
            ));
        } else {
            strict_c = strict_c.explanation(copy("The strict mode needs the charset UTF-8 and the header version 3805.", "Der strenge Modus braucht den Zeichensatz UTF-8 und die Kopfversion 3805."));
            if !charset_ok {
                strict_c = strict_c.remedy(Remedy::one_of(SubjectRef::new("", "catalog.file.charset", copy("Charset", "Zeichensatz")), codes(&["UTF-8"]), copy("Set the charset to UTF-8.", "Zeichensatz auf UTF-8 setzen.")));
            }
            if !hv_ok {
                strict_c = strict_c.remedy(Remedy::one_of(SubjectRef::new("", "catalog.file.headerVersion", copy("Header version", "Kopfversion")), codes(&["3805"]), copy("Set the header version to 3805.", "Kopfversion auf 3805 setzen.")));
            }
        }
        out.push(unsourced(strict_c.build(), "the charset and the header version of the strict mode", "Zeichensatz und Kopfversion des strengen Modus"));
    } else {
        out.push(
            CheckResult::assess(
                "vdi3805.1.strictMode",
                part_label(1),
                clause("1", "4.3"),
                subject_dataset(),
                copy("Strict evaluation mode", "Strenger Auswertungsmodus"),
            )
            .annex(ANNEX)
            .not_applicable(copy(
                "The strict mode is off, so its charset and header rules do not apply.",
                "Der strenge Modus ist aus; seine Zeichensatz- und Kopfregeln gelten nicht.",
            ))
            .build(),
        );
    }
}
