//! 🤝️ The exchange law every norm editor runs on its own examples: every input format reads back and imports, and third-party readers open every file.

use super::*;
use semio_framework_value::{FromValue, ToValue};
use semio_plugin::Effect;
use semio_s_plugin_norm_exchange::{read_inputs, InputFormat};
use std::io::{Cursor, Read};

fn downloaded<M>(emit: Emit<M, NoConfigMutation, semio_plugin::NoDraftMutation>) -> (String, Vec<u8>) {
    emit.effects
        .into_iter()
        .find_map(|effect| match effect {
            Effect::DownloadMediaExport { filename, data, encoding, .. } => Some((filename, match encoding {
                Some(_) => semio_framework_io_base64::base64_standard_decode(data.as_bytes()).expect("base64 download"),
                None => data.into_bytes(),
            })),
            _ => None,
        })
        .expect("a download effect")
}

fn third_party_reads(format: InputFormat, bytes: &[u8]) {
    match format {
        InputFormat::Json => drop(serde_json::from_slice::<serde_json::Value>(bytes).expect("serde_json reads the export")),
        InputFormat::Csv | InputFormat::Tsv => {
            let delimiter = if format == InputFormat::Csv { b',' } else { b'\t' };
            let mut reader = csv::ReaderBuilder::new().delimiter(delimiter).quoting(format == InputFormat::Csv).from_reader(bytes);
            assert_eq!(reader.headers().expect("header").iter().collect::<Vec<_>>(), ["path", "value"]);
            reader.records().for_each(|record| assert_eq!(record.expect("the csv crate reads the export").len(), 2));
        }
        InputFormat::Xlsx => {
            use calamine::Reader;
            let mut workbook: calamine::Xlsx<_> = calamine::open_workbook_from_rs(Cursor::new(bytes)).expect("calamine opens the export");
            for name in workbook.sheet_names().to_vec() {
                workbook.worksheet_range(&name).expect("calamine reads every sheet");
            }
        }
    }
}

fn third_party_report_text(extension: &str, bytes: &[u8]) -> String {
    if extension == "pdf" {
        let document = lopdf::Document::load_mem(bytes).expect("lopdf opens the report");
        let pages: Vec<u32> = document.get_pages().keys().copied().collect();
        return document.extract_text(&pages).expect("lopdf reads the report");
    }
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).expect("zip opens the report");
    let mut xml = String::new();
    archive.by_name("word/document.xml").expect("the document part").read_to_string(&mut xml).expect("utf-8 part");
    xml
}

/// 🤝️ Runs the exchange law of `A` over its reference document and every bundled example, reporting every failing example at once.
pub fn assert_exchange<A: NormRetainedEditor>(decode: impl Fn(&str) -> Result<A::Snapshot, String>)
where
    A::Snapshot: Clone + PartialEq + ToValue + FromValue,
    A::Mutation: protocol::ColdMutation<A::Snapshot>,
{
    let schema = semio_s_plugin_norm_exchange::Schema::parse(A::INPUT_SCHEMA).expect("the snapshot schema parses");
    let reference = A::reference_birth().map(|birth| birth().expect("reference document"));
    let mut samples: Vec<(String, A::Snapshot)> = reference.into_iter().map(|snapshot| ("reference".to_string(), snapshot)).collect();
    samples.extend(A::examples().iter().map(|example| (example.id().to_string(), decode(&example.document_json()).unwrap_or_else(|error| panic!("{}: {error}", example.id())))));
    assert!(samples.len() > 1, "the law needs at least two documents");
    let mut failures = Vec::new();
    for (index, (id, sample)) in samples.iter().enumerate() {
        let other = &samples[(index + 1) % samples.len()].1;
        for format in InputFormat::ALL {
            let (name, bytes) = downloaded(export_inputs::<A>(sample, format.extension()).unwrap_or_else(|fault| panic!("{id} {}: {fault:?}", format.extension())));
            third_party_reads(format, &bytes);
            match read_inputs(&bytes, &schema, format).map_err(|error| error.to_string()).and_then(|value| A::Snapshot::from_value(&value).map_err(|error| error.to_string())) {
                Ok(back) if back == *sample => {}
                Ok(_) => failures.push(format!("{id}: {name} reads back a different document")),
                Err(error) => failures.push(format!("{id}: {name} does not read back: {error}")),
            }
            match import_mutations::<A>(other, &name, &bytes) {
                Ok(mutations) => {
                    let mut document = other.clone();
                    for mutation in &mutations {
                        let raised = <A::Mutation as protocol::ColdMutation<A::Snapshot>>::diff(mutation, &document);
                        document = protocol::apply_diff_cold(raised.diff(), &document).expect("an imported mutation applies");
                    }
                    if document != *sample {
                        failures.push(format!("{id}: importing {name} leaves a different document"));
                    }
                }
                Err(fault) => failures.push(format!("{id}: {name} does not import: {fault:?}")),
            }
        }
        if let Some(codec) = A::record_codec() {
            let (name, bytes) = downloaded(export_inputs::<A>(sample, codec.extension).unwrap_or_else(|fault| panic!("{id} {}: {fault:?}", codec.extension)));
            match (codec.read)(sample, &bytes) {
                Ok(back) if (codec.write)(&back) == bytes => {}
                Ok(_) => failures.push(format!("{id}: {name} changes on a second write")),
                Err(error) => failures.push(format!("{id}: {name} does not read back: {error}")),
            }
            if let Err(fault) = import_mutations::<A>(sample, &name, &bytes) {
                failures.push(format!("{id}: {name} does not import: {fault:?}"));
            }
        }
        for format in ["docx", "pdf"] {
            for locale in ["en", "de"] {
                let (_, bytes) = downloaded(export_report::<A>(sample, format, locale).unwrap_or_else(|fault| panic!("{id} report {format} {locale}: {fault:?}")));
                let text = third_party_report_text(format, &bytes);
                let code = norm_code(A::DOCUMENT_SCHEMA).to_uppercase();
                if !text.contains(&code) {
                    failures.push(format!("{id}: the {locale} {format} report does not name {code}"));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
