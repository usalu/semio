//! 📃 Work-funded canonical retained XML doctype emission.

use super::{escape::EscapeTurn, fields::{Field, FieldCursor}, literal::LiteralCursor};
use super::super::escape_cursor::EscapeMode;
use crate::schema::snapshot::retained::{RetainedXmlDocument, RetainedXmlDtdDeclaration, RetainedXmlExternalId};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError};

#[derive(Clone, Copy)]
enum External { None, System, Public }
#[derive(Clone, Copy)]
enum Phase { Prefix, Name, ExternalPrefix, Public, PublicSeparator, System, ExternalEnd, DeclarationsOpen, DeclarationRead, EntityPrefix, EntityName, EntityEquals, EntityValue, EntityEnd, DeclarationsEnd, End, Done }

pub(crate) struct DoctypeCursor { phase: Phase, external: External, count: usize, index: usize, literal: LiteralCursor, field: Option<FieldCursor> }
pub(crate) const METADATA_COPY_BYTES: usize = std::mem::size_of::<External>() + std::mem::size_of::<usize>();

impl DoctypeCursor {
    pub(crate) fn new(document: &RetainedXmlDocument) -> Result<Self, ValueError> {
        let doctype = document.doctype.as_ref().ok_or_else(|| ValueError::invariant("XML doctype disappeared"))?;
        let external = match doctype.external_id.as_ref() { None => External::None, Some(RetainedXmlExternalId::System { .. }) => External::System, Some(RetainedXmlExternalId::Public { .. }) => External::Public };
        Ok(Self { phase: Phase::Prefix, external, count: doctype.declarations.len(), index: 0, literal: LiteralCursor::new(b"<!DOCTYPE "), field: None })
    }
    pub(crate) fn is_done(&self) -> bool { matches!(self.phase, Phase::Done) }
    fn field_active(&self) -> bool { matches!(self.phase, Phase::Name | Phase::Public | Phase::System | Phase::EntityName | Phase::EntityValue) && self.field.as_ref().is_some_and(|field| !field.is_done()) }
    fn literal_active(&self) -> bool { !matches!(self.phase, Phase::Name | Phase::Public | Phase::System | Phase::EntityName | Phase::EntityValue | Phase::DeclarationRead | Phase::Done) && !self.literal.is_done() }

    pub(crate) fn next_demand(&self, document: &RetainedXmlDocument) -> Result<(RetirementDemand, u64), ValueError> {
        if self.field_active() { return self.field.as_ref().unwrap().next_demand(document); }
        if self.literal_active() { return Ok((RetirementDemand { copy_bytes: 1, ..Default::default() }, 3)); }
        if matches!(self.phase, Phase::DeclarationRead) {
            let declarations = &document.doctype.as_ref().ok_or_else(|| ValueError::invariant("XML doctype disappeared"))?.declarations;
            let depth = declarations.next_get_depth_demand(self.index).map_err(ValueError::from)?;
            let work = declarations.get_source_work_demand(self.index).map_err(ValueError::from)?.checked_add(16).ok_or_else(|| ValueError::invariant("XML declaration Work overflow"))?;
            return Ok((RetirementDemand { copy_bytes: std::mem::size_of::<bool>(), depth, ..Default::default() }, work));
        }
        if self.is_done() { return Ok((RetirementDemand::default(), 0)); }
        Ok((RetirementDemand::default(), 16))
    }

    pub(crate) fn advance_vec(&mut self, document: &RetainedXmlDocument, output: &mut Vec<u8>, maximum_output_bytes: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<EscapeTurn>, ValueError> {
        if self.field_active() { return self.field.as_mut().unwrap().advance_vec(document, output, maximum_output_bytes, effect); }
        if self.literal_active() { return self.literal.advance_vec(output, maximum_output_bytes, effect); }
        if self.is_done() { return Ok(Some(EscapeTurn { written: 0, progress: Default::default() })); }
        let (demand, work) = self.next_demand(document)?;
        if effect.grant().maximum_items == 0 || !effect.funds(demand, work)? { return Ok(None); }
        if matches!(self.phase, Phase::DeclarationRead) {
            let declarations = &document.doctype.as_ref().ok_or_else(|| ValueError::invariant("XML doctype disappeared"))?.declarations;
            let read = declarations.get_source_step(self.index, effect.remaining_work_units()?);
            let actual = u64::try_from(read.work).map_err(|_| ValueError::invariant("XML declaration lookup Work overflow"))?;
            if !effect.performed(actual)? { return Err(ValueError::invariant("XML declaration lookup exceeded Work")); }
            let declaration = read.result.map_err(ValueError::from)?.ok_or_else(|| ValueError::invariant("XML entity disappeared"))?;
            let parameter = match declaration { RetainedXmlDtdDeclaration::Entity { parameter, .. } => *parameter };
            if !effect.performed(16)? { return Err(ValueError::invariant("XML doctype state exceeded Work")); }
            self.literal = LiteralCursor::new(if parameter { b"<!ENTITY % " } else { b"<!ENTITY " });
            self.phase = Phase::EntityPrefix;
            return Ok(Some(EscapeTurn { written: 0, progress: RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<bool>(), ..Default::default() } }));
        }
        if !effect.performed(16)? { return Err(ValueError::invariant("XML doctype state exceeded Work")); }
        self.phase = match self.phase {
            Phase::Prefix => { self.field = Some(FieldCursor::new(Field::DoctypeName, EscapeMode::Raw)); Phase::Name },
            Phase::Name => match self.external {
                External::None => self.after_external(),
                External::System => { self.literal = LiteralCursor::new(b" SYSTEM \""); Phase::ExternalPrefix },
                External::Public => { self.literal = LiteralCursor::new(b" PUBLIC \""); Phase::ExternalPrefix },
            },
            Phase::ExternalPrefix => match self.external {
                External::Public => { self.field = Some(FieldCursor::new(Field::PublicId, EscapeMode::Attribute)); Phase::Public },
                External::System => { self.field = Some(FieldCursor::new(Field::SystemId, EscapeMode::Attribute)); Phase::System },
                External::None => return Err(ValueError::invariant("XML external identifier disappeared")),
            },
            Phase::Public => { self.literal = LiteralCursor::new(b"\" \""); Phase::PublicSeparator },
            Phase::PublicSeparator => { self.field = Some(FieldCursor::new(Field::SystemId, EscapeMode::Attribute)); Phase::System },
            Phase::System => { self.literal = LiteralCursor::new(b"\""); Phase::ExternalEnd },
            Phase::ExternalEnd => self.after_external(),
            Phase::DeclarationsOpen => Phase::DeclarationRead,
            Phase::EntityPrefix => { self.field = Some(FieldCursor::new(Field::EntityName(self.index), EscapeMode::Raw)); Phase::EntityName },
            Phase::EntityName => { self.literal = LiteralCursor::new(b" \""); Phase::EntityEquals },
            Phase::EntityEquals => { self.field = Some(FieldCursor::new(Field::EntityValue(self.index), EscapeMode::Attribute)); Phase::EntityValue },
            Phase::EntityValue => { self.literal = LiteralCursor::new(b"\">"); Phase::EntityEnd },
            Phase::EntityEnd => { self.index += 1; if self.index < self.count { Phase::DeclarationRead } else { self.literal = LiteralCursor::new(b"]"); Phase::DeclarationsEnd } },
            Phase::DeclarationsEnd => { self.literal = LiteralCursor::new(b">"); Phase::End },
            Phase::End => Phase::Done,
            Phase::DeclarationRead | Phase::Done => unreachable!(),
        };
        Ok(Some(EscapeTurn { written: 0, progress: Default::default() }))
    }

    fn after_external(&mut self) -> Phase {
        if self.count == 0 { self.literal = LiteralCursor::new(b">"); Phase::End }
        else { self.literal = LiteralCursor::new(b" ["); Phase::DeclarationsOpen }
    }
}

#[cfg(test)]
mod tests {
use super::DoctypeCursor;
use crate::schema::snapshot::retained::RetainedXmlDocument;
use crate::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::{retained_clone::{RetainedCloneGrant, RetainedCloneStep}, retirement::{admit_owned_retirement, owned_retirement_birth_bytes}};

#[test]
fn retained_doctype_matches_shared_fixture() {
    let row = include_str!("../🧪️fixtures/🔣️.tsv").lines().nth(3).unwrap();
    let mut fields = row.split('\t');
    let decode = |hex: &str| hex.as_bytes().chunks_exact(2).map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()).collect::<Vec<_>>();
    let input = decode(fields.next().unwrap());
    let expected = decode(fields.next().unwrap());
    let source = xml_document_from_text(std::str::from_utf8(&input).unwrap()).unwrap();
    let document = RetainedXmlDocument::try_from_document(&source).unwrap();
    let mut cursor = DoctypeCursor::new(&document).unwrap();
    let stock = RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 16_777_216, maximum_capacity_bytes: 16_777_216, maximum_release_bytes: 16_777_216, maximum_depth: 256 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(0x584d44), Generation(1), stock, || Some(1_000), 1_500, 1_000_000);
    let mut actual = Vec::new();
    for _ in 0..100_000 {
        if cursor.is_done() { break; }
        let mut page = Vec::with_capacity(2);
        caller.turn(stock, |cx| {
            let (turn, _) = cx.with_original_effect(stock, |_, effect| cursor.advance_vec(&document, &mut page, 1, effect))?.expect("original effect");
            cx.consume_retained(turn.unwrap().expect("funded doctype advance").progress)?;
            Ok(())
        }).unwrap();
        actual.extend_from_slice(&page);
    }
    assert!(cursor.is_done());
    assert!(expected.windows(actual.len()).any(|window| window == actual.as_slice()));
    assert_eq!(actual, b"<!DOCTYPE svg [<!ENTITY x \"value\">]>");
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
