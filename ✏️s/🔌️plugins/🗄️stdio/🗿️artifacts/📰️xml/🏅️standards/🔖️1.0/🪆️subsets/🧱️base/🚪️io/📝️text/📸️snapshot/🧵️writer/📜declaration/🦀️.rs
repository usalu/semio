//! 📜 Work-funded canonical retained XML declaration.

use super::{escape::EscapeTurn, fields::{Field, FieldCursor}, literal::LiteralCursor};
use super::super::escape_cursor::EscapeMode;
use crate::schema::snapshot::{XmlQuote, retained::RetainedXmlDocument};
use semio_framework_value::{RetainedAllocationEffect, RetirementDemand, ValueError};

#[derive(Clone, Copy)]
enum Phase { VersionPrefix, Version, VersionEnd, EncodingPrefix, Encoding, EncodingEnd, StandalonePrefix, Standalone, StandaloneEnd, End, Done }

pub(crate) struct DeclarationCursor { phase: Phase, literal: LiteralCursor, field: Option<FieldCursor>, quote: XmlQuote, encoding: bool, standalone: Option<bool> }
pub(crate) const METADATA_COPY_BYTES: usize = std::mem::size_of::<XmlQuote>() + std::mem::size_of::<bool>() + std::mem::size_of::<Option<bool>>();

impl DeclarationCursor {
    pub(crate) fn new(document: &RetainedXmlDocument) -> Result<Self, ValueError> {
        let declaration = document.declaration.as_ref().ok_or_else(|| ValueError::invariant("XML declaration disappeared"))?;
        let prefix: &'static [u8] = match declaration.quote { XmlQuote::Double => b"<?xml version=\"", XmlQuote::Single => b"<?xml version='" };
        Ok(Self { phase: Phase::VersionPrefix, literal: LiteralCursor::new(prefix), field: None, quote: declaration.quote, encoding: declaration.encoding.is_some(), standalone: declaration.standalone })
    }
    pub(crate) fn is_done(&self) -> bool { matches!(self.phase, Phase::Done) }
    fn quote(&self) -> &'static [u8] { match self.quote { XmlQuote::Double => b"\"", XmlQuote::Single => b"'" } }
    fn field_active(&self) -> bool { matches!(self.phase, Phase::Version | Phase::Encoding) && self.field.as_ref().is_some_and(|field| !field.is_done()) }
    fn literal_active(&self) -> bool { !matches!(self.phase, Phase::Version | Phase::Encoding | Phase::Done) && !self.literal.is_done() }

    pub(crate) fn next_demand(&self, document: &RetainedXmlDocument) -> Result<(RetirementDemand, u64), ValueError> {
        if self.field_active() { return self.field.as_ref().unwrap().next_demand(document); }
        if self.literal_active() { return Ok((RetirementDemand { copy_bytes: 1, ..Default::default() }, 3)); }
        if self.is_done() { return Ok((RetirementDemand::default(), 0)); }
        Ok((RetirementDemand::default(), 16))
    }

    pub(crate) fn advance_vec(&mut self, document: &RetainedXmlDocument, output: &mut Vec<u8>, maximum_output_bytes: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<EscapeTurn>, ValueError> {
        if self.field_active() { return self.field.as_mut().unwrap().advance_vec(document, output, maximum_output_bytes, effect); }
        if self.literal_active() { return self.literal.advance_vec(output, maximum_output_bytes, effect); }
        if self.is_done() { return Ok(Some(EscapeTurn { written: 0, progress: Default::default() })); }
        if effect.grant().maximum_items == 0 || !effect.funds(RetirementDemand::default(), 16)? { return Ok(None); }
        if !effect.performed(16)? { return Err(ValueError::invariant("XML declaration state exceeded Work")); }
        self.phase = match self.phase {
            Phase::VersionPrefix => { self.field = Some(FieldCursor::new(Field::DeclarationVersion, EscapeMode::Raw)); Phase::Version },
            Phase::Version => { self.literal = LiteralCursor::new(self.quote()); Phase::VersionEnd },
            Phase::VersionEnd if self.encoding => { self.literal = LiteralCursor::new(match self.quote { XmlQuote::Double => b" encoding=\"", XmlQuote::Single => b" encoding='" }); Phase::EncodingPrefix },
            Phase::VersionEnd | Phase::EncodingEnd if self.standalone.is_some() => { self.literal = LiteralCursor::new(match self.quote { XmlQuote::Double => b" standalone=\"", XmlQuote::Single => b" standalone='" }); Phase::StandalonePrefix },
            Phase::VersionEnd | Phase::EncodingEnd | Phase::StandaloneEnd => { self.literal = LiteralCursor::new(b"?>\n"); Phase::End },
            Phase::EncodingPrefix => { self.field = Some(FieldCursor::new(Field::DeclarationEncoding, EscapeMode::Raw)); Phase::Encoding },
            Phase::Encoding => { self.literal = LiteralCursor::new(self.quote()); Phase::EncodingEnd },
            Phase::StandalonePrefix => { self.literal = LiteralCursor::new(if self.standalone == Some(true) { b"yes" } else { b"no" }); Phase::Standalone },
            Phase::Standalone => { self.literal = LiteralCursor::new(self.quote()); Phase::StandaloneEnd },
            Phase::End => Phase::Done,
            Phase::Done => unreachable!(),
        };
        Ok(Some(EscapeTurn { written: 0, progress: Default::default() }))
    }
}

#[cfg(test)]
mod tests {
use super::DeclarationCursor;
use crate::schema::snapshot::retained::RetainedXmlDocument;
use crate::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::{retained_clone::{RetainedCloneGrant, RetainedCloneStep}, retirement::{admit_owned_retirement, owned_retirement_birth_bytes}};

#[test]
fn retained_declaration_matches_shared_fixture() {
    let row = include_str!("../🧪️fixtures/🔣️.tsv").lines().nth(3).unwrap();
    let mut fields = row.split('\t');
    let decode = |hex: &str| hex.as_bytes().chunks_exact(2).map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()).collect::<Vec<_>>();
    let input = decode(fields.next().unwrap());
    let expected = decode(fields.next().unwrap());
    let source = xml_document_from_text(std::str::from_utf8(&input).unwrap()).unwrap();
    let document = RetainedXmlDocument::try_from_document(&source).unwrap();
    let mut cursor = DeclarationCursor::new(&document).unwrap();
    let stock = RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 16_777_216, maximum_capacity_bytes: 16_777_216, maximum_release_bytes: 16_777_216, maximum_depth: 256 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(0x584d44), Generation(1), stock, || Some(1_000), 1_500, 1_000_000);
    let mut actual = Vec::new();
    for _ in 0..100_000 {
        if cursor.is_done() { break; }
        let mut page = Vec::with_capacity(2);
        caller.turn(stock, |cx| {
            let (turn, _) = cx.with_original_effect(stock, |_, effect| cursor.advance_vec(&document, &mut page, 1, effect))?.expect("original effect");
            cx.consume_retained(turn.unwrap().expect("funded declaration advance").progress)?;
            Ok(())
        }).unwrap();
        actual.extend_from_slice(&page);
    }
    assert!(cursor.is_done());
    assert!(expected.starts_with(&actual));
    assert_eq!(actual, b"<?xml version=\"1.0\"?>\n");
    caller.retire(stock);
    let birth = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 0, maximum_capacity_bytes: owned_retirement_birth_bytes::<RetainedXmlDocument>(), maximum_release_bytes: 0, maximum_depth: 2 };
    let (mut owner, _) = admit_owned_retirement(document, birth).map_err(|(error, _)| error).unwrap();
    for _ in 0..100_000 {
        if owner.terminal_is_empty() { break; }
        let demand = owner.next_demand(0).unwrap();
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth.max(1) };
        if matches!(owner.close_step(grant).unwrap(), RetainedCloneStep::Complete(_)) { break; }
    }
    assert!(owner.terminal_is_empty());
}

}
