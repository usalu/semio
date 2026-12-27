//! 📝️ Text representation codec surface for `stdio.tsv` (snapshot).

pub const COMPONENT_GRAMMAR_SEMIO: &str = include_str!("📖️.grammar.semio");
pub const COMPONENT_GRAMMAR_PATH: &str = concat!(module_path!(), "::📖️.grammar.semio");

//#region 🚚️Carrier
/// 🚚️ The carrier this facet's `parse`/`print` speak, named as the schema names the export.
pub type TsvSnapshotText = String;
//#endregion 🚚️Carrier

#[allow(unused_imports)]
mod snapshot_codec {
use super::*;
use crate::standards::iana::subsets::any::schema::snapshot::*;
use framework_schema::ArtifactSchema;

impl pack::snapshot::ArtifactDsl for TsvSnapshot{
 const EXTENSION:&'static str="tsv";
 fn envelope_id()->&'static str{"stdio.tsv"}
 fn parse_dsl(text:&str)->Result<Self,semio_framework_diagnostic::TextError>{if !text.starts_with("semio "){return Ok(decode_tsv(text))}let(envelope,body)=store::semio_format::split_text_preamble(text).map_err(|error|semio_framework_diagnostic::TextError::from_value_error(error.into_value_error(),semio_framework_diagnostic::TextSpan::at(1,1)))?;if !envelope.matches_identity(Self::envelope_id(),store::semio_format::Component::Dsl,1){return Err(semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue,"TSV logical Text envelope mismatch",semio_framework_diagnostic::TextSpan::at(1,1)))}Self::__dsl_from_record(&semio_framework_dsl_record::parse_exact(body,&Self::__dsl_spec(),&Default::default())?)}
 fn print_dsl(&self)->String{let body=semio_framework_dsl_record::print(&self.__dsl_to_record(),&Self::__dsl_spec(),semio_framework_dsl_record::JoinMode::Document);let envelope=store::semio_format::SemioEnvelope::from_envelope_id(Self::envelope_id(),store::semio_format::Component::Dsl,1).expect("declared TSV logical envelope");store::semio_format::wrap_text(&envelope,&body)}
}
}

#[allow(unused_imports)]
mod snapshot_wire_codec {
use super::*;
use crate::standards::iana::subsets::any::schema::snapshot::*;
use framework_schema::ArtifactSchema;

/// 🧭️ A field is a byte span in the immutable input, so copying a large field stays under caller control.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TsvCursorEvent {
    Field { start: usize, end: usize },
    Row,
    End { line_ending: LineEnding, trailing_newline: bool },
}

/// 🪜️ Work charged to one grant and the optional event it produced.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TsvCursorAdvance { pub work: usize, pub event: Option<TsvCursorEvent> }

/// 📍️ The current pass and byte position within that pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TsvCursorStage { Detect, Parse, Done }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase { Detect, Prepare, Parse, End, Done }

/// 📄️ A resumable, allocation-free TSV scanner over borrowed or shared immutable UTF-8 input.
#[derive(Clone, Debug)]
pub struct TsvCursor<S> {
    source: S, phase: Phase, position: usize, previous_cr: bool, crlf: bool, trailing: bool, body_end: usize,
    field_start: usize, pending_cr: bool, pending_row: bool, final_row: bool,
}

impl<S: AsRef<str>> TsvCursor<S> {
    pub fn new(source: S) -> Self {
        Self { source, phase: Phase::Detect, position: 0, previous_cr: false, crlf: false, trailing: false, body_end: 0, field_start: 0, pending_cr: false, pending_row: false, final_row: false }
    }

    pub fn source(&self) -> &str { self.source.as_ref() }

    pub fn progress(&self) -> (TsvCursorStage, usize, usize) {
        let stage = match self.phase { Phase::Detect | Phase::Prepare => TsvCursorStage::Detect, Phase::Parse | Phase::End => TsvCursorStage::Parse, Phase::Done => TsvCursorStage::Done };
        let total = if stage == TsvCursorStage::Parse { self.body_end } else { self.source().len() };
        (stage, self.position, total)
    }

    pub fn advance(&mut self, budget: usize) -> TsvCursorAdvance {
        let mut work = 0;
        while work < budget {
            if self.pending_row {
                self.pending_row = false;
                if self.final_row { self.phase = Phase::End; }
                return TsvCursorAdvance { work: work + 1, event: Some(TsvCursorEvent::Row) };
            }
            match self.phase {
                Phase::Done => return TsvCursorAdvance { work, event: None },
                Phase::End => {
                    self.phase = Phase::Done;
                    return TsvCursorAdvance { work: work + 1, event: Some(TsvCursorEvent::End { line_ending: if self.crlf { LineEnding::Crlf } else { LineEnding::Lf }, trailing_newline: self.trailing }) };
                }
                Phase::Detect => {
                    if self.position == self.source().len() { self.phase = Phase::Prepare; work += 1; continue; }
                    let byte = self.source().as_bytes()[self.position];
                    self.position += 1; work += 1;
                    if self.previous_cr && byte == b'\n' { self.crlf = true; self.phase = Phase::Prepare; }
                    self.previous_cr = byte == b'\r';
                }
                Phase::Prepare => {
                    let bytes = self.source().as_bytes();
                    let length = bytes.len();
                    let size = if self.crlf { 2 } else { 1 };
                    self.trailing = length >= size && bytes[length - 1] == b'\n' && (!self.crlf || bytes[length - 2] == b'\r');
                    self.body_end = length - if self.trailing { size } else { 0 };
                    self.position = 0;
                    self.phase = if self.body_end == 0 { Phase::End } else { Phase::Parse };
                    work += 1;
                }
                Phase::Parse => {
                    if self.position == self.body_end {
                        self.pending_row = true; self.final_row = true;
                        return TsvCursorAdvance { work: work + 1, event: Some(TsvCursorEvent::Field { start: self.field_start, end: self.body_end }) };
                    }
                    let byte = self.source().as_bytes()[self.position];
                    if self.pending_cr {
                        self.pending_cr = false;
                        if byte == b'\n' {
                            let end = self.position - 1; self.position += 1; self.pending_row = true; work += 1;
                            let start = self.field_start; self.field_start = self.position;
                            return TsvCursorAdvance { work, event: Some(TsvCursorEvent::Field { start, end }) };
                        }
                    }
                    if byte == b'\t' || (!self.crlf && byte == b'\n') {
                        let start = self.field_start; let end = self.position; self.position += 1; self.field_start = self.position; self.pending_row = byte == b'\n'; work += 1;
                        return TsvCursorAdvance { work, event: Some(TsvCursorEvent::Field { start, end }) };
                    }
                    self.pending_cr = self.crlf && byte == b'\r'; self.position += 1; work += 1;
                }
            }
        }
        TsvCursorAdvance { work, event: None }
    }
}

/// 📥️ Decodes through the same bounded scanner, retaining the file's line ending and trailing terminator.
// 🚫️async: E1 synchronous codec entry; cooperative callers may drive TsvCursor directly.
pub fn decode_tsv(text: &str) -> TsvSnapshot {
    let mut cursor = TsvCursor::new(text);
    let mut records = Vec::new();
    let mut row = Vec::new();
    loop {
        match cursor.advance(65_536).event {
            Some(TsvCursorEvent::Field { start, end }) => row.push(text[start..end].to_owned()),
            Some(TsvCursorEvent::Row) => records.push(std::mem::take(&mut row)),
            Some(TsvCursorEvent::End { line_ending, trailing_newline }) => return TsvSnapshot { schema: STDIO_TSV_DOCUMENT_SCHEMA.into(), records, trailing_newline, line_ending },
            None => {}
        }
    }
}

/// 📤️ Encodes via a byte-exact rejoin: `\t` within a row, the snapshot's own `line_ending`
/// between rows, plus a final terminator iff `trailing_newline` is set.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn encode_tsv(snap: &TsvSnapshot) -> String {
    let sep = snap.line_ending.as_str();
    let mut out = snap.records.iter().map(|r| r.join("\t")).collect::<Vec<_>>().join(sep);
    if snap.trailing_newline {
        out.push_str(sep);
    }
    out
}

/// 📄️ The persisted document (`semio iana.tsv.dsl v1` envelope + body) through the artifact's own `ArtifactDsl` codec,
/// reachable for a caller that cannot name the trait.
pub fn parse_tsv_document(text: &str) -> Result<TsvSnapshot, String> {
    <TsvSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text).map_err(|error| error.to_string())
}

/// 📄️ The inverse of [`parse_tsv_document`]: the snapshot printed as its enveloped document.
pub fn print_tsv_document(snapshot: &TsvSnapshot) -> String {
    <TsvSnapshot as pack::snapshot::ArtifactDsl>::print_dsl(snapshot)
}
}
pub use snapshot_wire_codec::*;

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod cursor_tests;
