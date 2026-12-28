//! 📦 Paid composition of a blank worksheet insertion payload.

use super::{blank_document::{BlankWorksheetDocumentBuilder, fixed, funded, progress, pending, fault}, part_fields::{WorksheetPartFieldsBuilder, WorksheetPartInput}, sheet_entry::{SheetEntryBuilder, SheetEntryInput}};
use semio_framework_value::{OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind, retained_clone::{OriginalSourceTurnIssuerIdentity, RetainedCloneClose}};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{snapshot::XlsxSheet, vocabulary::WORKSHEET_CONTENT_TYPE};
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::insert_sheet::{InsertSheet, XlsxSheetSlot};
use semio_s_artifact_stdio_xml::schema::snapshot::{XmlDocument, XmlNode};
use semio_s_artifact_stdio_zip::opc::OpcRelationship;
use std::mem::size_of;

/// 📥 Source-bound identities and a fixed caller-provided worksheet name.
#[derive(Clone, Copy)]
pub struct BlankWorksheetInput<'a> { pub entry: SheetEntryInput<'a>, pub part: WorksheetPartInput<'a>, pub strict_document: bool }

/// 📦 A single ownership transfer containing the insert mutation and its override path.
pub type BlankWorksheetPayload = (InsertSheet, String);

/// 🏗️ Owns all children and completed fields until paid payload transfer or retirement.
pub struct BlankWorksheetPayloadOwner {
    issuer: OriginalSourceTurnIssuerIdentity, prefix: (usize, usize), name: (usize, usize), parent: (usize, usize),
    sheet_id: u32, part_ordinal: usize, relationship_ordinal: usize, dialect: semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::WorksheetRelationshipDialect, strict: bool,
    document_builder: Option<BlankWorksheetDocumentBuilder>, entry_builder: Option<SheetEntryBuilder>, part_builder: Option<WorksheetPartFieldsBuilder>,
    document_closing: bool, entry_closing: bool, part_closing: bool,
    document: Option<XmlDocument>, entry: Option<XmlNode>, relationship: Option<OpcRelationship>, part: Option<String>, override_path: Option<String>, sheet_name: Option<String>, content_type: Option<String>,
    retirement: RetainedCloneClose, failed: bool, closing: bool,
}

impl BlankWorksheetPayloadOwner {
    /// 📏 Quotes fixed owner admission and final return.
    pub fn custody_demand() -> RetirementDemand { fixed(2 * size_of::<Option<Self>>()) }

    /// 📥 Binds the original issuer and all immutable source aliases without allocating.
    pub fn receive(input: BlankWorksheetInput<'_>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if output.is_some() || input.entry.sheet_name.is_empty() || input.entry.sheet_id == 0 || input.part.part_ordinal == 0 || input.entry.relationship_ordinal == 0 || input.entry.relationship_ordinal != input.part.relationship_ordinal || input.entry.relationship_dialect != input.part.relationship_dialect { return Err(fault()); }
        let issuer = effect.work_source_turn().map(|turn| turn.issuer()).ok_or_else(fault)?;
        let demand = Self::custody_demand(); if !funded(effect, demand, 1)? || !effect.performed(1)? { return Ok(pending()); }
        *output = Some(Self { issuer, prefix: (input.entry.sheet_prefix.as_ptr() as usize, input.entry.sheet_prefix.len()), name: (input.entry.sheet_name.as_ptr() as usize, input.entry.sheet_name.len()), parent: (input.part.workbook_parent.as_ptr() as usize, input.part.workbook_parent.len()), sheet_id: input.entry.sheet_id, part_ordinal: input.part.part_ordinal, relationship_ordinal: input.part.relationship_ordinal, dialect: input.part.relationship_dialect, strict: input.strict_document, document_builder: None, entry_builder: None, part_builder: None, document_closing: false, entry_closing: false, part_closing: false, document: None, entry: None, relationship: None, part: None, override_path: None, sheet_name: None, content_type: None, retirement: RetainedCloneClose::default(), failed: false, closing: false });
        Ok(RetainedCloneStep::Complete(progress(demand, 0)))
    }

    fn check(&self, input: BlankWorksheetInput<'_>, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        if effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) || self.prefix != (input.entry.sheet_prefix.as_ptr() as usize, input.entry.sheet_prefix.len()) || self.name != (input.entry.sheet_name.as_ptr() as usize, input.entry.sheet_name.len()) || self.parent != (input.part.workbook_parent.as_ptr() as usize, input.part.workbook_parent.len()) || self.sheet_id != input.entry.sheet_id || self.part_ordinal != input.part.part_ordinal || self.relationship_ordinal != input.entry.relationship_ordinal || self.relationship_ordinal != input.part.relationship_ordinal || self.dialect != input.entry.relationship_dialect || self.dialect != input.part.relationship_dialect || self.strict != input.strict_document { Err(fault()) } else { Ok(()) }
    }

    /// ✅ Reports when the blank insert and override path can move together.
    pub fn ready(&self, input: BlankWorksheetInput<'_>) -> bool {
        !self.failed && !self.closing && self.document.is_some() && self.entry.is_some() && self.relationship.is_some() && self.part.is_some() && self.override_path.is_some() && self.part_builder.is_none() && self.sheet_name.as_ref().is_some_and(|s| s.len() == input.entry.sheet_name.len()) && self.content_type.as_ref().is_some_and(|s| s.len() == WORKSHEET_CONTENT_TYPE.len())
    }

    fn text_demand(slot: &Option<String>, source: &str) -> (RetirementDemand, u64) {
        if slot.is_none() { (RetirementDemand { capacity_bytes: source.len(), ..fixed(size_of::<Option<String>>() + size_of::<bool>()) }, 1) }
        else { (fixed(size_of::<String>() + 4), 4) }
    }

    /// 📏 Quotes exactly one child action, scalar allocation/copy, or payload transfer.
    pub fn demand(&self, input: BlankWorksheetInput<'_>) -> Result<(RetirementDemand, u64), ValueError> {
        if self.failed || self.closing { return Err(fault()); }
        if self.document.is_none() { return match self.document_builder.as_ref() { None => Ok((BlankWorksheetDocumentBuilder::custody_demand(), 1)), Some(builder) if !builder.ready() => builder.demand(), Some(_) => Ok((BlankWorksheetDocumentBuilder::take_demand(), 3)) }; }
        if self.entry.is_none() { return match self.entry_builder.as_ref() { None => Ok((SheetEntryBuilder::custody_demand(), 1)), Some(builder) if !builder.ready() => builder.demand(input.entry), Some(_) => Ok((SheetEntryBuilder::take_demand(), 6)) }; }
        if self.relationship.is_none() || self.part.is_none() || self.override_path.is_none() || self.part_builder.is_some() {
            return match self.part_builder.as_ref() { None => Ok((WorksheetPartFieldsBuilder::custody_demand(), 1)), Some(builder) if !builder.ready() => builder.demand(input.part), Some(_) if self.relationship.is_none() => Ok((WorksheetPartFieldsBuilder::relationship_take_demand(), 4)), Some(_) if self.part.is_none() || self.override_path.is_none() => Ok((WorksheetPartFieldsBuilder::path_take_demand(), 1)), Some(_) => Ok((WorksheetPartFieldsBuilder::finish_demand(), 1)) };
        }
        if self.sheet_name.as_ref().is_none_or(|s| s.len() < input.entry.sheet_name.len()) { return Ok(Self::text_demand(&self.sheet_name, input.entry.sheet_name)); }
        if self.content_type.as_ref().is_none_or(|s| s.len() < WORKSHEET_CONTENT_TYPE.len()) { return Ok(Self::text_demand(&self.content_type, WORKSHEET_CONTENT_TYPE)); }
        Ok((Self::take_demand(), 8))
    }

    fn text_step(slot: &mut Option<String>, source: &str, failed: &mut bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let (demand, work) = Self::text_demand(slot, source);
        if slot.is_none() && effect.actual().is_some() { return Err(fault()); }
        if !funded(effect, demand, work)? || !effect.performed(work)? { return Ok(pending()); }
        if slot.is_none() {
            *effect.actual() = Some(0); let mut value = String::new(); let result = value.try_reserve_exact(source.len()); let actual = value.capacity(); *effect.actual() = Some(actual); *slot = Some(value);
            if result.is_err() || actual != demand.capacity_bytes { *failed = true; return Err(ValueError::literal(ValueRefusalKind::AllocationFailed, "worksheet payload text allocation refused").with_retained_progress(progress(demand, actual))); }
            return Ok(RetainedCloneStep::Progress(progress(demand, actual)));
        }
        let value = slot.as_mut().ok_or_else(fault)?;
        let ch = source.get(value.len()..).and_then(|s| s.chars().next()).ok_or_else(|| fault().with_retained_progress(progress(demand, 0)))?;
        if value.capacity() - value.len() < ch.len_utf8() { return Err(fault().with_retained_progress(progress(demand, 0))); }
        value.push(ch); let mut actual = demand; actual.copy_bytes -= 4 - ch.len_utf8(); Ok(RetainedCloneStep::Progress(progress(actual, 0)))
    }

    /// ⏭ Performs one paid child action or one bounded scalar-copy step.
    pub fn advance(&mut self, input: BlankWorksheetInput<'_>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        self.check(input, effect)?; if self.ready(input) { return Ok(RetainedCloneStep::Complete(Default::default())); }
        if self.failed || self.closing { return Err(fault()); }
        let step = if self.document.is_none() {
            match self.document_builder.as_mut() { None => BlankWorksheetDocumentBuilder::receive(input.strict_document, &mut self.document_builder, effect), Some(builder) if !builder.ready() => builder.advance(effect), Some(_) => BlankWorksheetDocumentBuilder::take(&mut self.document_builder, &mut self.document, effect) }
        } else if self.entry.is_none() {
            match self.entry_builder.as_mut() { None => SheetEntryBuilder::receive(input.entry, &mut self.entry_builder, effect), Some(builder) if !builder.ready() => builder.advance(input.entry, effect), Some(_) => SheetEntryBuilder::take(&mut self.entry_builder, input.entry, &mut self.entry, effect) }
        } else if self.relationship.is_none() || self.part.is_none() || self.override_path.is_none() || self.part_builder.is_some() {
            match self.part_builder.as_mut() { None => WorksheetPartFieldsBuilder::receive(input.part, &mut self.part_builder, effect), Some(builder) if !builder.ready() => builder.advance(input.part, effect), Some(builder) if self.relationship.is_none() => builder.take_relationship(input.part, &mut self.relationship, effect), Some(builder) if self.part.is_none() => builder.take_part_path(input.part, &mut self.part, effect), Some(builder) if self.override_path.is_none() => builder.take_override_path(input.part, &mut self.override_path, effect), Some(_) => WorksheetPartFieldsBuilder::finish(&mut self.part_builder, effect) }
        } else if self.sheet_name.as_ref().is_none_or(|s| s.len() < input.entry.sheet_name.len()) {
            Self::text_step(&mut self.sheet_name, input.entry.sheet_name, &mut self.failed, effect)
        } else if self.content_type.as_ref().is_none_or(|s| s.len() < WORKSHEET_CONTENT_TYPE.len()) {
            Self::text_step(&mut self.content_type, WORKSHEET_CONTENT_TYPE, &mut self.failed, effect)
        } else { return Err(fault()); }?;
        let mark = step.progress();
        Ok(if self.ready(input) { RetainedCloneStep::Complete(mark) } else { RetainedCloneStep::Progress(mark) })
    }

    /// 📏 Quotes the final fixed mutation and override-path ownership transfer.
    pub fn take_demand() -> RetirementDemand { fixed(2 * size_of::<Option<Self>>() + 2 * size_of::<Option<BlankWorksheetPayload>>() + size_of::<InsertSheet>() + size_of::<XlsxSheetSlot>()) }

    /// 📤 Transfers the complete blank InsertSheet and its override path together.
    pub fn take(owner: &mut Option<Self>, input: BlankWorksheetInput<'_>, output: &mut Option<BlankWorksheetPayload>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let current = owner.as_ref().ok_or_else(fault)?; current.check(input, effect)?;
        if !current.ready(input) || output.is_some() || current.document_builder.is_some() || current.entry_builder.is_some() { return Err(fault()); }
        let demand = Self::take_demand(); if !funded(effect, demand, 8)? || !effect.performed(8)? { return Ok(pending()); }
        let mut current = owner.take().expect("checked worksheet payload");
        let slot = XlsxSheetSlot { entry: current.entry.take().expect("paid sheet entry"), relationship: current.relationship.take().expect("paid relationship"), part_path: current.part.take().expect("paid worksheet path"), content_type: current.content_type.take().expect("paid content type"), document: current.document.take().expect("paid document"), part_relationships: Vec::new(), workbook_metadata: Vec::new(), placement: None };
        *output = Some((InsertSheet { sheet: XlsxSheet { name: current.sheet_name.take().expect("paid sheet name"), cells: Vec::new() }, index: None, slot: Some(slot) }, current.override_path.take().expect("paid override path")));
        Ok(RetainedCloneStep::Complete(progress(demand, 0)))
    }

    /// 🛑 Begins funded cancellation without dropping any retained child or completed field.
    pub fn begin_close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) { return Err(fault()); }
        if self.closing { return Ok(RetainedCloneStep::Complete(Default::default())); }
        let demand = fixed(size_of::<bool>()); if !funded(effect, demand, 1)? || !effect.performed(1)? { return Ok(pending()); }
        self.closing = true; Ok(RetainedCloneStep::Complete(progress(demand, 0)))
    }

    /// 📏 Quotes one child close or one typed original-retirement action.
    pub fn close_demand(&self, body: usize) -> Result<(RetirementDemand, u64), ValueError> {
        if !self.closing { return Err(fault()); }
        if let Some(child) = self.document_builder.as_ref() { return if self.document_closing { child.close_demand() } else { Ok((fixed(2 * size_of::<bool>()), 2)) }; }
        if let Some(child) = self.entry_builder.as_ref() { return if self.entry_closing { child.close_demand() } else { Ok((fixed(2 * size_of::<bool>()), 2)) }; }
        if let Some(child) = self.part_builder.as_ref() { return if self.part_closing { child.close_demand() } else { Ok((fixed(2 * size_of::<bool>()), 2)) }; }
        if !self.retirement.is_empty() { return Ok((self.retirement.demands(body)?, self.retirement.close_work_demand(body)?)); }
        macro_rules! quote { ($slot:expr, $ty:ty) => { if $slot.is_some() { return Ok((self.retirement.next_owner_demands::<$ty>(true, &None, body)?, self.retirement.next_owner_work::<$ty>(true, &None, body)?)); } }; }
        quote!(self.document, XmlDocument); quote!(self.entry, XmlNode); quote!(self.relationship, OpcRelationship); quote!(self.part, String); quote!(self.override_path, String); quote!(self.sheet_name, String); quote!(self.content_type, String);
        Ok((Self::custody_demand(), 1))
    }

    /// 👶 Reports whether an admitted typed retirement needs its original birth loan.
    pub fn close_requires_original_birth(&self) -> bool { self.retirement.requires_original_birth() }

    /// 🪪 Reports whether the active typed retirement needs original source control.
    pub fn close_requires_original_control(&self) -> bool { self.retirement.requires_original_control() }

    /// 👶 Advances an admitted typed retirement's original birth without moving its owner.
    pub fn close_original_birth(&mut self, original: &mut semio_framework_value::OriginalRetirementCloseLoan<'_>, grant: semio_framework_value::RetainedCloneGrant) -> OriginalRetirementPoll {
        if !self.closing || !self.retirement.requires_original_birth() { return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(fault().into()), work: 0 }); }
        partial_close(self.retirement.step_original_birth(original, grant))
    }

    /// 🪪 Advances a typed retirement under its original control loan.
    pub fn close_original(&mut self, original: &mut semio_framework_value::OriginalRetirementCloseLoan<'_>, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        if !self.closing || !self.retirement.requires_original_control() || effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) { return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(fault().into()), work: 0 }); }
        partial_close(self.retirement.step_original(original, body, effect))
    }

    /// ♻ Advances one child close or typed retained retirement, preserving pending custody.
    pub fn close(owner: &mut Option<Self>, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        let before = effect.performed_work();
        let mut child_work = 0;
        let result = (|| -> Result<Option<RetainedCloneStep>, ValueError> {
            let current = owner.as_mut().ok_or_else(fault)?;
            if effect.work_source_turn().map(|turn| turn.issuer()) != Some(current.issuer) { return Err(fault()); }
            let (demand, work) = current.close_demand(body)?; if !funded(effect, demand, work)? { return Ok(Some(pending())); }
            macro_rules! close_child { ($field:ident, $flag:ident, $builder:ty) => { if current.$field.is_some() {
                if !current.$flag { let step = current.$field.as_mut().expect("checked child").begin_close(effect)?; let mut mark = step.progress(); if matches!(step, RetainedCloneStep::Complete(_)) { if !effect.performed(1)? { return Err(fault().with_retained_progress(mark)); } current.$flag = true; mark.copied_bytes += size_of::<bool>(); } return Ok(Some(RetainedCloneStep::Progress(mark))); }
                let step = <$builder>::close(&mut current.$field, effect)?; return Ok(Some(RetainedCloneStep::Progress(step.progress())));
            } }; }
            close_child!(document_builder, document_closing, BlankWorksheetDocumentBuilder); close_child!(entry_builder, entry_closing, SheetEntryBuilder); close_child!(part_builder, part_closing, WorksheetPartFieldsBuilder);
            if !current.retirement.is_empty() { return Ok(None); }
            macro_rules! retire { ($field:ident) => { if current.$field.is_some() { let turn = current.retirement.begin_granted(&mut current.$field, effect); child_work = turn.work; return turn.result; } }; }
            retire!(document); retire!(entry); retire!(relationship); retire!(part); retire!(override_path); retire!(sheet_name); retire!(content_type);
            if !effect.performed(1)? { return Ok(Some(pending())); }
            *owner = None; Ok(Some(RetainedCloneStep::Complete(progress(demand, 0))))
        })();
        match result {
            Ok(None) => partial_close(owner.as_mut().expect("retirement owner remains").retirement.step_granted(body, effect)),
            Ok(Some(step)) => RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Ok(step), work: (effect.performed_work() - before).max(child_work) }),
            Err(error) => RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(error.into()), work: (effect.performed_work() - before).max(child_work) }),
        }
    }
}

impl Drop for BlankWorksheetPayloadOwner {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.document_builder.is_none() && self.entry_builder.is_none() && self.part_builder.is_none() && self.document.is_none() && self.entry.is_none() && self.relationship.is_none() && self.part.is_none() && self.override_path.is_none() && self.sheet_name.is_none() && self.content_type.is_none() && self.retirement.is_empty(), "blank worksheet payload requires paid transfer or retirement");
    }
}

fn partial_close(turn: OriginalRetirementPoll) -> OriginalRetirementPoll {
    match turn {
        RetainedWorkPoll::Pending { work } => RetainedWorkPoll::Pending { work },
        RetainedWorkPoll::Complete(turn) => RetainedWorkPoll::Complete(RetainedWorkOutcome { result: turn.result.map(|step| RetainedCloneStep::Progress(step.progress())), work: turn.work }),
    }
}
