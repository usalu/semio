//! 📊️ One table as RFC 4180 or IANA tab-separated records, header first.

use crate::{from_records, Cell, LossKind, Losses, Table};
use semio_s_artifact_stdio_csv::schema::snapshot::{CsvField, CsvRecord};
use semio_s_artifact_stdio_csv::standards::v_rfc4180::subsets::any::io::text::snapshot::{decode_csv_with, encode_csv_with};
use semio_s_artifact_stdio_csv::{CsvSnapshot, STDIO_CSV_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_tsv_snapshot::standards::iana::subsets::any::io::text::snapshot::{decode_tsv, encode_tsv};
use semio_s_artifact_stdio_tsv_snapshot::standards::iana::subsets::any::schema::snapshot::{LineEnding, TsvSnapshot, STDIO_TSV_DOCUMENT_SCHEMA};

fn records(table: &Table, losses: &mut Losses) -> Vec<Vec<String>> {
    let mut records = vec![table.columns.clone()];
    for row in &table.rows {
        records.push(row.iter().map(|cell| {
            if matches!(cell, Cell::Formula { cached: Some(_), .. }) {
                losses.add(LossKind::FormulaFlattened, &table.name);
            }
            cell.text()
        }).collect());
    }
    records
}

pub(crate) fn write_csv(table: Option<&Table>, losses: &mut Losses) -> Vec<u8> {
    let Some(table) = table else { return Vec::new() };
    let records = records(table, losses).into_iter().map(|record| {
        let lone_empty = record.len() == 1 && record[0].is_empty();
        CsvRecord { fields: record.into_iter().map(|value| CsvField { value, quoted: lone_empty }).collect() }
    }).collect();
    encode_csv_with(&CsvSnapshot { schema: STDIO_CSV_DOCUMENT_SCHEMA.into(), has_header: true, records }, "\r\n").into_bytes()
}

pub(crate) fn read_csv(text: &str, losses: &mut Losses) -> Vec<Table> {
    let records = decode_csv_with(text, true).records.into_iter().map(|record| record.fields.into_iter().map(|field| field.value).collect()).collect();
    from_records(records, losses)
}

pub(crate) fn write_tsv(table: Option<&Table>, losses: &mut Losses) -> Vec<u8> {
    let Some(table) = table else { return Vec::new() };
    let mut records = records(table, losses);
    for field in records.iter_mut().flatten() {
        if field.contains(['\t', '\r', '\n']) {
            losses.add(LossKind::ControlCharacterReplaced, &table.name);
            *field = field.replace("\r\n", " ").replace(['\t', '\r', '\n'], " ");
        }
    }
    encode_tsv(&TsvSnapshot { schema: STDIO_TSV_DOCUMENT_SCHEMA.into(), records, trailing_newline: true, line_ending: LineEnding::Lf }).into_bytes()
}

pub(crate) fn read_tsv(text: &str, losses: &mut Losses) -> Vec<Table> {
    from_records(decode_tsv(text).records, losses)
}
