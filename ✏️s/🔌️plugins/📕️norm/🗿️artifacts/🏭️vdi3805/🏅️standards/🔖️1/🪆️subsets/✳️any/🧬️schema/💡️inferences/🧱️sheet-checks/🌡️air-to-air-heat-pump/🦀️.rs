//! 🌡️ Part 22 heat-pump records and published correction fields in catalogue reports.

use super::*;

#[path = "📏️fields.rs"]
mod fields;

#[path = "⚖️published-corrections.rs"]
mod corrections;

fn check_published_fields(product: &CatalogueProduct, record: &NativeRecord, index: usize, fields: corrections::PublishedFields) -> CheckResult {
    let family = record.family.0.as_str();
    let check_id = fields.check;
    let correction = fields.corrections;
    let check = CheckResult::assess(
        format!("{check_id}.{}.{index}", product.id),
        part_label(22),
        clause("22", fields.clause),
        subject_product(product),
        copy(format!("Published correction fields in record {family}"), format!("Veröffentlichte Berichtigungsfelder in Datensatz {family}")),
    ).annex(ANNEX);
    if fields.invalid.is_empty() {
        let blank = blank_fields(&record.fields, &fields.positions);
        return check.status(CheckStatus::Pass).explanation(copy(
            format!("Positions {} satisfy the selected edition of the published correction {correction}.{} Other fields, blank ones included, are not judged.", places(&fields.positions), blank.en),
            format!("Die Felder {} erfüllen den gewählten Stand der veröffentlichten Berichtigung {correction}.{} Andere Felder, auch leere, sind nicht beurteilt.", places(&fields.positions), blank.de),
        )).build();
    }
    check.status(CheckStatus::Fail).explanation(copy(
        format!("Positions {} are missing or invalid at the selected correction date ({correction}).", places(&fields.invalid)),
        format!("Die Felder {} fehlen oder sind für den gewählten Berichtigungsstand ungültig ({correction}).", places(&fields.invalid)),
    )).remedy(published_record_field_remedy(product, index)).build()
}

pub(super) fn check_records(document: &Vdi3805Snapshot, product: &CatalogueProduct) -> Vec<CheckResult> {
    product.records.iter().enumerate().filter_map(|(index, record)| {
        let family = record.family.0.as_str();
        let (check, correction) = match family {
            RecordFamilyId::R710_15 => ("vdi3805.22.record71015", "22-0005"),
            RecordFamilyId::R710_16 => ("vdi3805.22.record71016", "22-0006 / 22-0007"),
            RecordFamilyId::R710_17 => ("vdi3805.22.record71017", "22-0008"),
            _ => return corrections::published_fields(family, &record.fields, document.correction_as_of.key()).map(|fields| check_published_fields(product, record, index, fields)),
        };
        let result = fields::validate_fields(family, &record.fields)?;
        let part = CheckResult::assess(
            format!("{check}.{}.{index}", product.id),
            part_label(22),
            clause("22", "5.2.3"),
            subject_product(product),
            copy(format!("Air-to-air heat pump record {family}"), format!("Datensatz {family} für Luft-Luft-Wärmepumpen")),
        ).annex(ANNEX);
        let part = match (document.correction_as_of.key() >= 202201, result) {
            (false, _) => part.status(CheckStatus::Fail).remedy(published_record_field_remedy(product, index)).explanation(copy(
                format!("Correction {correction} took effect on 1 January 2022, after the selected correction date."),
                format!("Berichtigung {correction} gilt ab 1. Januar 2022 und damit nach dem gewählten Berichtigungsstand."),
            )),
            (_, Ok(())) => {
                let blank = blank_fields(&record.fields, &(1..=record.fields.len()).collect::<Vec<_>>());
                part.status(CheckStatus::Pass).explanation(copy(
                    format!("Field count, numeric formats, codes and conditional fields match correction {correction}.{}", blank.en),
                    format!("Feldanzahl, Zahlenformate, Kennziffern und bedingte Felder entsprechen Berichtigung {correction}.{}", blank.de),
                ))
            }
            (_, Err(fields::RecordError::FieldCount(count))) => part.status(CheckStatus::Fail).remedy(published_record_field_remedy(product, index)).explanation(copy(
                format!("Record {family} contains {} fields. Correction {correction} specifies {count}.", record.fields.len()),
                format!("Datensatz {family} enthält {} Felder. Berichtigung {correction} gibt {count} vor.", record.fields.len()),
            )),
            (_, Err(fields::RecordError::Fields(positions))) => part.status(CheckStatus::Fail).remedy(published_record_field_remedy(product, index)).explanation(copy(
                format!("Fields {} do not match correction {correction}.", places(&positions)),
                format!("Felder {} entsprechen Berichtigung {correction} nicht.", places(&positions)),
            )),
        };
        Some(part.build())
    }).collect()
}
