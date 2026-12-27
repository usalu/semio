//! 📝️ Text representation codec surface for `stdio.csv` (snapshot).

/// 📖️ Grammar include.
pub const COMPONENT_GRAMMAR_SEMIO: &str = include_str!("📖️.grammar.semio");
pub const COMPONENT_GRAMMAR_PATH: &str = concat!(module_path!(), "::📖️.grammar.semio");

//#region 🚚️Carrier
/// 🚚️ The carrier this facet's `parse`/`print` speak, named as the schema names the export.
pub type CsvSnapshotText = String;
//#endregion 🚚️Carrier

#[allow(unused_imports)]
mod snapshot_codec {
use super::*;
use crate::standards::v_rfc4180::subsets::any::schema::snapshot::*;
use crate::STDIO_CSV_DOCUMENT_SCHEMA;
use framework_schema::ArtifactSchema;

impl pack::snapshot::ArtifactDsl for CsvSnapshot{
 const EXTENSION:&'static str="csv";
 fn envelope_id()->&'static str{"stdio.csv"}
 fn parse_dsl(text:&str)->Result<Self,semio_framework_diagnostic::TextError>{let(envelope,body)=store::semio_format::split_text_preamble(text).map_err(|error|semio_framework_diagnostic::TextError::from_value_error(error.into_value_error(),semio_framework_diagnostic::TextSpan::at(1,1)))?;if !envelope.matches_identity(Self::envelope_id(),store::semio_format::Component::Dsl,1){return Err(semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue,"CSV logical Text envelope mismatch",semio_framework_diagnostic::TextSpan::at(1,1)))}Self::__dsl_from_record(&semio_framework_dsl_record::parse_exact(body,&Self::__dsl_spec(),&Default::default())?)}
 fn print_dsl(&self)->String{let body=semio_framework_dsl_record::print(&self.__dsl_to_record(),&Self::__dsl_spec(),semio_framework_dsl_record::JoinMode::Document);let envelope=store::semio_format::SemioEnvelope::from_envelope_id(Self::envelope_id(),store::semio_format::Component::Dsl,1).expect("declared CSV logical envelope");store::semio_format::wrap_text(&envelope,&body)}
}
}

#[allow(unused_imports)]
mod snapshot_wire_codec {
use super::*;
use crate::standards::v_rfc4180::subsets::any::schema::snapshot::*;
use crate::STDIO_CSV_DOCUMENT_SCHEMA;
use framework_schema::ArtifactSchema;


/// 🫴️ Immutable CSV input, borrowed or retained without an additional copy.
#[derive(Debug)]
pub enum CsvParseInput<'a> {
    Borrowed(&'a str),
    Owned(String),
}

impl CsvParseInput<'_> {
    fn text(&self) -> &str {
        match self { Self::Borrowed(text) => text, Self::Owned(text) => text }
    }
    fn bytes(&self) -> &[u8] { self.text().as_bytes() }
}

/// 🚦️ The result of one bounded parser turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CsvCursorState { Pending, Complete, Cancelled }

/// 🧵️ Parses at most the granted input bytes per turn and retains partial fields across turns.
pub struct CsvRecordCursor<'a> {
    input: CsvParseInput<'a>,
    start: usize,
    offset: usize,
    end: usize,
    current: String,
    utf8_start: Option<usize>,
    fields: Vec<CsvField>,
    records: Vec<CsvRecord>,
    quoted: bool,
    in_quotes: bool,
    pending_quote: bool,
    skip_lf: bool,
    state: CsvCursorState,
}

impl<'a> CsvRecordCursor<'a> {
    /// 🎟️ Refuses inputs over the caller's byte ceiling and returns the original input on refusal.
    pub fn new(input: CsvParseInput<'a>, maximum_bytes: usize) -> Result<Self, CsvParseInput<'a>> {
        let end = input.bytes().len();
        Self::new_range(input, 0..end, maximum_bytes)
    }

    /// 📐️ Selects a UTF-8-aligned range while retaining the complete original input.
    pub fn new_range(input: CsvParseInput<'a>, range: std::ops::Range<usize>, maximum_bytes: usize) -> Result<Self, CsvParseInput<'a>> {
        if input.bytes().len() > maximum_bytes || range.start > range.end || range.end > input.bytes().len() || !input.text().is_char_boundary(range.start) || !input.text().is_char_boundary(range.end) { return Err(input); }
        Ok(Self { input, start: range.start, offset: range.start, end: range.end, current: String::new(), utf8_start: None, fields: Vec::new(), records: Vec::new(), quoted: false, in_quotes: false, pending_quote: false, skip_lf: false, state: CsvCursorState::Pending })
    }

    /// 📍️ The count of input bytes consumed, including incomplete UTF-8 characters.
    pub fn consumed(&self) -> usize { self.offset - self.start }

    fn append(&mut self, byte: u8) {
        if byte.is_ascii() {
            self.current.push(char::from(byte));
        } else {
            let start = *self.utf8_start.get_or_insert(self.offset - 1);
            if self.input.text().is_char_boundary(self.offset) {
                self.current.push_str(&self.input.text()[start..self.offset]);
                self.utf8_start = None;
            }
        }
    }

    fn finish_field(&mut self) {
        let value = std::mem::take(&mut self.current);
        self.fields.push(CsvField { value, quoted: std::mem::take(&mut self.quoted) });
    }

    fn finish_record(&mut self) {
        self.finish_field();
        self.records.push(CsvRecord { fields: std::mem::take(&mut self.fields) });
    }

    /// ⏭️ Consumes no more than `maximum_bytes`; a zero grant leaves the cursor unchanged.
    pub fn advance(&mut self, maximum_bytes: usize) -> CsvCursorState {
        if self.state != CsvCursorState::Pending || maximum_bytes == 0 { return self.state; }
        let end = self.offset.saturating_add(maximum_bytes).min(self.end);
        while self.offset < end {
            let byte = self.input.bytes()[self.offset];
            self.offset += 1;
            if self.skip_lf {
                self.skip_lf = false;
                if byte == b'\n' { continue; }
            }
            if self.pending_quote {
                self.pending_quote = false;
                if byte == b'"' { self.current.push('"'); continue; }
                self.in_quotes = false;
            }
            if self.in_quotes {
                if byte == b'"' { self.pending_quote = true; } else { self.append(byte); }
                continue;
            }
            match byte {
                b'"' => { self.in_quotes = true; self.quoted = true; }
                b',' => self.finish_field(),
                b'\r' => { self.finish_record(); self.skip_lf = true; }
                b'\n' => self.finish_record(),
                _ => self.append(byte),
            }
        }
        if self.offset == self.end {
            if !self.current.is_empty() || self.quoted || !self.fields.is_empty() { self.finish_record(); }
            self.state = CsvCursorState::Complete;
        }
        self.state
    }

    /// 📤️ Transfers completed records without exposing an incomplete field.
    pub fn take_records(&mut self) -> Vec<CsvRecord> { std::mem::take(&mut self.records) }

    /// 🛑️ Discards partial output and prevents any further parsing.
    pub fn cancel(&mut self) {
        if self.state == CsvCursorState::Pending {
            self.current.clear();
            self.utf8_start = None;
            self.fields.clear();
            self.records.clear();
            self.state = CsvCursorState::Cancelled;
        }
    }

    /// ↩️ Returns source custody to its caller.
    pub fn into_input(self) -> CsvParseInput<'a> { self.input }
}

/// 📥️ Reads the complete input using the same bounded parser as retained callers.
pub(crate) fn parse_csv_records(text: &str) -> Vec<CsvRecord> {
    let mut cursor = CsvRecordCursor::new(CsvParseInput::Borrowed(text), text.len()).expect("the exact input length is admitted");
    while cursor.advance(64 * 1024) == CsvCursorState::Pending {}
    cursor.take_records()
}

/// 📤 Quotes a field when the source quoted it OR when RFC 4180 §2 rule 6 REQUIRES
/// quoting (the value itself contains a comma, quote, or line break).
pub(crate) fn escape_field(field: &CsvField) -> String {
    let needs_quote = field.quoted || field.value.contains(',') || field.value.contains('"') || field.value.contains('\n') || field.value.contains('\r');
    if needs_quote {
        format!("\"{}\"", field.value.replace('"', "\"\""))
    } else {
        field.value.clone()
    }
}

pub(crate) fn write_csv_records(records: &[CsvRecord], line_ending: &str) -> String {
    let mut out = String::new();
    for record in records {
        let csv_field_separator = ",";
        out.push_str(&record.fields.iter().map(escape_field).collect::<Vec<_>>().join(csv_field_separator));
        out.push_str(line_ending);
    }
    out
}

/// 📥 Decodes RFC 4180 text into a snapshot. `has_header` is pure metadata about whether
/// `records[0]` should be read as a header row — RFC 4180 draws no structural distinction
/// between a header record and a data record on the wire, so decoding never drops or
/// relocates the first record.
pub fn decode_csv_with(text: &str, has_header: bool) -> CsvSnapshot {
    let records = parse_csv_records(text);
    CsvSnapshot { schema: STDIO_CSV_DOCUMENT_SCHEMA.into(), has_header, records }
}

/// 📥 Decodes assuming a header row is present (the pre-existing default behavior).
pub fn decode_csv(text: &str) -> Result<CsvSnapshot, String> {
    Ok(decode_csv_with(text, true))
}

/// 📤 Encodes with LF line endings.
pub fn encode_csv(snap: &CsvSnapshot) -> String {
    encode_csv_with(snap, "\n")
}

/// 📤 Encodes with a caller-chosen line ending (`"\n"` or `"\r\n"`).
pub fn encode_csv_with(snap: &CsvSnapshot, line_ending: &str) -> String {
    if snap.records.is_empty() {
        return String::new();
    }
    write_csv_records(&snap.records, line_ending)
}
}
pub use snapshot_wire_codec::*;

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod cursor_tests;

#[allow(unused_imports)]
mod snapshot_wire2_codec {
use super::*;
use crate::standards::v_rfc4180::subsets::any::schema::snapshot::*;
use crate::STDIO_CSV_DOCUMENT_SCHEMA;
use framework_schema::ArtifactSchema;

/// 📥️ Reads authored CSV files or the declared logical Text document.
pub fn read_csv_source_text(text:&str)->Result<CsvSnapshot,semio_framework_diagnostic::TextError>{if text.starts_with("semio "){<CsvSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text)}else{Ok(decode_csv_with(text,true))}}
}
pub use snapshot_wire2_codec::*;

#[allow(unused_imports)]
mod snapshot_wire3_codec {
use super::*;
use crate::standards::v_rfc4180::subsets::any::schema::snapshot::*;
use crate::STDIO_CSV_DOCUMENT_SCHEMA;
use framework_schema::ArtifactSchema;

/// 🌱 Empty persisted snapshot.
pub fn empty_csv_snapshot() -> CsvSnapshot {
    CsvSnapshot::default()
}

/// 📄️ The `demo` example, parsed once from `examples::demo::PRIMARY_TEXT` — the single source
/// of truth `🗣️.dsl.semio` is genuinely `print_dsl` of (P2-P1 `fixture_honesty_law`),
/// same pattern as `note::semio_example_snapshot`.
pub fn demo_csv_snapshot() -> CsvSnapshot {
    <CsvSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(crate::examples::demo::PRIMARY_TEXT).unwrap_or_else(|_| empty_csv_snapshot())
}
}
pub use snapshot_wire3_codec::*;
