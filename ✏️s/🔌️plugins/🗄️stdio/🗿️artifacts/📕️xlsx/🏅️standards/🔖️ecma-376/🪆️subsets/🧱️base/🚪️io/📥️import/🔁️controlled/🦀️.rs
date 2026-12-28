//! 🔁️ Mounted XLSX natural-file import over the original admitted source and step budgets: the same workbook the whole-buffer decoder reads, produced in turns of at most `max_work_units_per_step` units that honour cancellation and report their progress.

use semio_framework_deflate::{DeflateError, InflateOutcome, Inflater};
use semio_framework_value::{ByteReadSource, ErasedSnapshotRetirement, RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_plugin::{MediaError, NaturalFileDecodeCursor, NaturalFileDecodeFailure, NaturalFileDecodeOwner, NaturalFileDecodeProgress, NaturalFileDecodeStep, NaturalFilePagedSource, PluginLifecycleStep, StepContext, ToolExecutionContract, NATURAL_FILE_PORT};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::refusal::XlsxError;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::{xlsx_part_is_xml, XlsxSnapshot, XlsxXmlPart};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::{XmlCursorStep, XmlDocumentCursor, utf16::{utf16_signature, Utf16Measure, Utf16Order, Utf16OwnedWork, Utf16Signature}};
use semio_s_artifact_stdio_zip::opc::{check_opc_member_names, opc_content_types_from_document, opc_part_content_type, opc_relationships_from_document, OpcError, OpcPackage, OpcPart, CONTENT_TYPES_PART};
use semio_s_artifact_stdio_zip::standards::v2_0::subsets::base::io::{close_zip_directory, plan_zip_entry, validate_zip_comment, validate_zip_entry_headers, Crc32, ZipDirectory, ZipDirectoryLocator, ZipEntryPlan, ZipError};
use std::mem::size_of;
use store::os_store::snapshot_read::{artifact_retirement_box_close_step, artifact_retirement_box_demands, settle_close_poll};

/// 🚦️ The subset-specific acceptance a finished workbook still has to pass before it is published.
pub type XlsxConformanceGate = fn(&XlsxSnapshot) -> Result<(), XlsxError>;

/// 📏️ Bounds the independently admitted ordinary XLSX source extent.
pub const XLSX_PAGED_NATURAL_SOURCE_MAXIMUM_BYTES: u32 = 16 * 1024 * 1024;

/// 🔓️ The acceptance of the base subset: every structurally valid workbook.
pub fn accept_every_workbook(_snapshot: &XlsxSnapshot) -> Result<(), XlsxError> {
    Ok(())
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { Gather, OpenDirectory, Scan, Begin, Inflate, Seal, Utf16Measure, Utf16Create, Utf16Transfer, Utf16Retire, Parse, Assemble, Done, Closing }

enum Target {
    ContentTypes,
    Relationships(String),
    Part { path: String, content_type: String },
}

/// 📥️ Selects the mounted decoder before moving its original source.
pub fn admit_xlsx_natural_decode(
    bytes: &mut Option<Vec<u8>>, contract: ToolExecutionContract, gate: XlsxConformanceGate,
    receiving: &mut Option<NaturalFileDecodeOwner<XlsxSnapshot>>, context: &mut StepContext<'_>,
) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
    if receiving.is_some() { return Ok(true); }
    let source = bytes.as_ref().ok_or_else(|| ValueError::invariant("missing original XLSX natural file source"))?;
    let controlled = source.len() > contract.max_work_units_per_step as usize;
    let capacity = if controlled { size_of::<NaturalXlsxDecoder>() } else { 0 };
    let copy = capacity + size_of::<NaturalFileDecodeOwner<XlsxSnapshot>>();
    let grant = context.retained_grant();
    if context.should_yield() || context.is_cancelled() || grant.maximum_items == 0 || grant.maximum_depth == 0
        || copy > grant.maximum_copy_bytes || capacity > grant.maximum_capacity_bytes
    {
        return Ok(false);
    }
    let original = bytes.take().expect("original XLSX source is present");
    *receiving = Some(if controlled {
        NaturalFileDecodeOwner::Controlled(Box::new(NaturalXlsxDecoder::new(contract, gate, Some(original), None)))
    } else {
        NaturalFileDecodeOwner::Synchronous(original)
    });
    context.consume_fuel(1);
    context.consume_retained(RetainedCloneProgress {
        copied_items: 1, copied_bytes: copy, retained_capacity_bytes: capacity, ..Default::default()
    })?;
    Ok(true)
}

/// 🏗️ Creates the same native owner for explicit cold tool construction.
pub fn build_xlsx_natural_decode(bytes: Vec<u8>, contract: ToolExecutionContract, gate: XlsxConformanceGate) -> Result<NaturalFileDecodeOwner<XlsxSnapshot>, MediaError> {
    if bytes.len() <= contract.max_work_units_per_step as usize { return Ok(NaturalFileDecodeOwner::Synchronous(bytes)); }
    Ok(NaturalFileDecodeOwner::Controlled(Box::new(NaturalXlsxDecoder::new(contract, gate, Some(bytes), None))))
}

/// 📄️ Donates the exact sealed page owner to a paid XLSX decoder frame.
pub fn admit_xlsx_paged_natural_decode(
    source: &mut Option<NaturalFilePagedSource>, contract: ToolExecutionContract, gate: XlsxConformanceGate,
    receiving: &mut Option<NaturalFileDecodeOwner<XlsxSnapshot>>, context: &mut StepContext<'_>,
) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
    if receiving.is_some() { return Ok(true); }
    let original = source.as_ref().filter(|owner| owner.original_is_untouched()).and_then(|owner| owner.original())
        .ok_or_else(|| ValueError::invariant("missing sealed original XLSX pages"))?;
    if original.byte_len() == 0 || original.byte_len() > XLSX_PAGED_NATURAL_SOURCE_MAXIMUM_BYTES as usize {
        return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "original XLSX extent exceeds its declared source ceiling").into());
    }
    let capacity = size_of::<NaturalXlsxDecoder>();
    let copy = capacity + size_of::<NaturalFileDecodeOwner<XlsxSnapshot>>();
    let grant = context.retained_grant();
    if context.should_yield() || context.is_cancelled() || grant.maximum_items == 0 || grant.maximum_depth == 0
        || copy > grant.maximum_copy_bytes || capacity > grant.maximum_capacity_bytes
    {
        return Ok(false);
    }
    let paged = source.take().expect("sealed original XLSX pages");
    *receiving = Some(NaturalFileDecodeOwner::Controlled(Box::new(NaturalXlsxDecoder::new(contract, gate, None, Some(paged)))));
    context.consume_fuel(1);
    context.consume_retained(RetainedCloneProgress {
        copied_items: 1, copied_bytes: copy, retained_capacity_bytes: capacity, ..Default::default()
    })?;
    Ok(true)
}

struct NaturalXlsxDecoder {
    phase: Phase,
    gate: XlsxConformanceGate,
    contract: ToolExecutionContract,
    paged: Option<NaturalFilePagedSource>,
    archive: Option<Vec<u8>>,
    total: usize,
    directory_locator: Option<ZipDirectoryLocator>,
    directory: Option<ZipDirectory>,
    position: usize,
    members: Vec<Option<ZipEntryPlan>>,
    content_types: usize,
    ordinal: usize,
    current: Option<ZipEntryPlan>,
    inflater: Option<Box<Inflater>>,
    pending: Option<u8>,
    input: usize,
    crc: Crc32,
    output: Option<Vec<u8>>,
    target: Option<Target>,
    utf16_measure: Option<Utf16Measure>,
    utf16_order: Option<Utf16Order>,
    utf16_skip: usize,
    utf16_position: usize,
    utf16_extent: usize,
    utf16_work: Option<Utf16OwnedWork>,
    parsing: Option<Box<XmlDocumentCursor>>,
    parsed: usize,
    snapshot: Option<XlsxSnapshot>,
    partial: Option<XmlNode>,
    text: Option<Vec<u8>>,
    retained_bytes: usize,
    progress: NaturalFileDecodeProgress,
    retirement: Option<Box<dyn ErasedSnapshotRetirement>>,
}

impl NaturalXlsxDecoder {
    fn new(contract: ToolExecutionContract, gate: XlsxConformanceGate, contiguous: Option<Vec<u8>>, paged: Option<NaturalFilePagedSource>) -> Self {
        let total = contiguous.as_ref().map_or_else(|| paged.as_ref().and_then(|owner| owner.original()).map_or(0, |bytes| bytes.byte_len()), Vec::len);
        let phase = if contiguous.is_some() { Phase::OpenDirectory } else { Phase::Gather };
        Self {
            phase, gate, contract, paged, archive: contiguous, total, directory_locator: None, directory: None, position: 0, members: Vec::new(), content_types: 0, ordinal: 0,
            current: None, inflater: None, pending: None, input: 0, crc: Crc32::new(), output: None, target: None, utf16_measure: None, utf16_order: None, utf16_skip: 0, utf16_position: 0, utf16_extent: 0, utf16_work: None, parsing: None, parsed: 0,
            snapshot: Some(XlsxSnapshot::from_parts(OpcPackage::default(), Vec::new())), partial: None, text: None, retained_bytes: 0,
            progress: Default::default(), retirement: None,
        }
    }

    fn archive(&self) -> Result<&[u8], MediaError> {
        self.archive.as_deref().ok_or_else(|| failure("XLSX archive is no longer owned"))
    }

    fn member_index(&self) -> usize {
        match self.ordinal {
            0 => self.content_types,
            ordinal if ordinal - 1 < self.content_types => ordinal - 1,
            ordinal => ordinal,
        }
    }

    fn owned(&self) -> usize {
        self.archive.as_ref().map_or(0, Vec::len).saturating_add(self.retained_bytes)
    }

    fn next(&mut self, allowance: u64) -> Result<(u64, Option<XlsxSnapshot>), MediaError> {
        match self.phase {
            Phase::Gather => self.gather(allowance).map(|units| (units, None)),
            Phase::OpenDirectory => {
                let archive = self.archive.as_deref().ok_or_else(|| failure("XLSX archive is no longer owned"))?;
                if self.directory_locator.is_none() {
                    self.directory_locator = Some(ZipDirectoryLocator::new(archive.len()).map_err(zip_failure)?);
                }
                let locator = self.directory_locator.as_mut().expect("XLSX directory search is initialized");
                let Some(directory) = locator.directory(archive).map_err(zip_failure)? else {
                    let maximum = usize::try_from(allowance).unwrap_or(usize::MAX);
                    let (used, _) = locator.advance(archive, maximum).map_err(zip_failure)?;
                    return Ok((used as u64, None));
                };
                self.directory_locator = None;
                validate_zip_comment(&directory.comment, directory.comment_utf8).map_err(zip_failure)?;
                if directory.count > self.contract.max_decoded_items {
                    return Err(failure(&format!("workbook declares {} members; maximum is {}", directory.count, self.contract.max_decoded_items)));
                }
                self.members.try_reserve_exact(directory.count).map_err(|_| failure("unable to allocate the XLSX member table"))?;
                self.position = directory.offset;
                self.directory = Some(directory);
                self.progress.consumed_input_bytes = self.total;
                self.phase = Phase::Scan;
                Ok((1, None))
            }
            Phase::Scan => self.scan(allowance).map(|units| (units, None)),
            Phase::Begin => self.begin().map(|units| (units, None)),
            Phase::Inflate => self.inflate(allowance).map(|units| (units, None)),
            Phase::Seal => self.seal(allowance).map(|units| (units, None)),
            Phase::Utf16Measure => self.measure_utf16(allowance).map(|units| (units, None)),
            Phase::Utf16Create | Phase::Utf16Transfer | Phase::Utf16Retire => Err(failure("UTF-16 transfer requires original allocation effect")),
            Phase::Parse => self.parse(allowance).map(|units| (units, None)),
            Phase::Assemble => self.assemble().map(|snapshot| (1, Some(snapshot))),
            Phase::Done | Phase::Closing => Err(failure("XLSX natural file decoder no longer advanceable")),
        }
    }

    fn gather(&mut self, allowance: u64) -> Result<u64, MediaError> {
        let paged = self.paged.as_ref().ok_or_else(|| failure("XLSX source pages were retired before gathering"))?;
        let original = paged.original().ok_or_else(|| failure("XLSX source pages were retired before gathering"))?;
        let archive = self.archive.get_or_insert_with(Vec::new);
        if archive.capacity() == 0 {
            archive.try_reserve_exact(self.total).map_err(|_| failure("unable to allocate the gathered XLSX archive"))?;
        }
        let start = archive.len();
        let count = usize::try_from(allowance).unwrap_or(usize::MAX).min(self.total - start);
        archive.resize(start + count, 0);
        let read = original.read_bytes(start, &mut archive[start..]);
        archive.truncate(start + read);
        if read == 0 { return Err(failure("XLSX source pages ended before their declared extent")); }
        self.progress.consumed_input_bytes = archive.len();
        if archive.len() == self.total { self.phase = Phase::OpenDirectory; }
        Ok(read as u64)
    }

    fn scan(&mut self, allowance: u64) -> Result<u64, MediaError> {
        let directory = self.directory.clone().ok_or_else(|| failure("XLSX directory is missing"))?;
        let mut units = 0;
        while units < allowance && self.members.len() < directory.count {
            let (mut plan, next) = plan_zip_entry(self.archive()?, self.position).map_err(zip_failure)?;
            validate_zip_entry_headers(&plan.name, &plan.metadata).map_err(zip_failure)?;
            plan.metadata = Default::default();
            self.position = next;
            self.members.push(Some(plan));
            units += 1;
        }
        if self.members.len() < directory.count { return Ok(units); }
        close_zip_directory(&directory, self.position).map_err(zip_failure)?;
        let names = self.members.iter().filter_map(|plan| plan.as_ref().map(|plan| plan.name.as_str()));
        check_opc_member_names(names).map_err(opc_failure)?;
        self.content_types = self.members.iter().position(|plan| plan.as_ref().is_some_and(|plan| plan.name == CONTENT_TYPES_PART)).ok_or_else(|| opc_failure(OpcError::MissingContentTypes))?;
        if let Some(snapshot) = self.snapshot.as_mut() { snapshot.opc.comment = directory.comment; }
        self.phase = Phase::Begin;
        Ok(units.max(1))
    }

    fn begin(&mut self) -> Result<u64, MediaError> {
        let index = self.member_index();
        let plan = self.members[index].take().ok_or_else(|| failure("XLSX member was planned twice"))?;
        if plan.uncompressed_size > self.contract.max_output_bytes {
            return Err(failure(&format!("{} expands to {} bytes; maximum is {}", plan.name, plan.uncompressed_size, self.contract.max_output_bytes)));
        }
        let mut output = Vec::new();
        output.try_reserve_exact(plan.uncompressed_size).map_err(|_| failure("unable to allocate the XLSX member output"))?;
        self.retained_bytes = self.retained_bytes.saturating_add(output.capacity());
        self.output = Some(output);
        self.inflater = plan.deflated.then(|| Box::new(Inflater::new()));
        self.crc = Crc32::new();
        self.pending = None;
        self.input = plan.payload.start;
        self.current = Some(plan);
        self.phase = Phase::Inflate;
        Ok(1)
    }

    fn inflate(&mut self, allowance: u64) -> Result<u64, MediaError> {
        let plan = self.current.as_ref().ok_or_else(|| failure("XLSX member is missing"))?;
        let (end, size) = (plan.payload.end, plan.uncompressed_size);
        let archive = self.archive.as_deref().ok_or_else(|| failure("XLSX archive is no longer owned"))?;
        let output = self.output.as_mut().ok_or_else(|| failure("XLSX member output is missing"))?;
        let Some(inflater) = self.inflater.as_mut() else {
            let count = usize::try_from(allowance).unwrap_or(usize::MAX).min(end - self.input);
            let chunk = &archive[self.input..self.input + count];
            output.extend_from_slice(chunk);
            self.crc.update(chunk);
            self.input += count;
            if self.input == end { self.phase = Phase::Seal; }
            return Ok(count.max(1) as u64);
        };
        let mut units = 0;
        while units < allowance {
            if self.pending.is_none() && self.input < end {
                self.pending = Some(archive[self.input]);
                self.input += 1;
            }
            let outcome = inflater.advance(&mut self.pending, self.input == end).map_err(inflate_failure)?;
            units += 1;
            match outcome {
                InflateOutcome::NeedInput => {}
                InflateOutcome::Wrote(byte) => {
                    if output.len() == size { return Err(failure(&format!("{} expands past its declared {size} bytes", plan.name))); }
                    output.push(byte);
                    self.crc.update(&[byte]);
                }
                InflateOutcome::Done => {
                    self.phase = Phase::Seal;
                    break;
                }
            }
        }
        Ok(units)
    }

    fn seal(&mut self, allowance: u64) -> Result<u64, MediaError> {
        let plan = self.current.take().ok_or_else(|| failure("XLSX member is missing"))?;
        let raw = self.output.take().ok_or_else(|| failure("XLSX member output is missing"))?;
        self.inflater = None;
        self.retained_bytes = self.retained_bytes.saturating_sub(raw.capacity());
        let entry = plan.finish(raw, self.crc.value()).map_err(zip_failure)?;
        let (name, data) = (entry.name, entry.data);
        let snapshot = self.snapshot.as_mut().ok_or_else(|| failure("XLSX snapshot is missing"))?;
        let target = if name == CONTENT_TYPES_PART {
            Target::ContentTypes
        } else if name.ends_with(".rels") {
            Target::Relationships(name)
        } else {
            let content_type = opc_part_content_type(&snapshot.opc.content_types, &name).map_err(opc_failure)?;
            if !xlsx_part_is_xml(&content_type) {
                self.retained_bytes = self.retained_bytes.saturating_add(data.capacity());
                snapshot.opc.parts.push(OpcPart { path: name, content_type, bytes: data });
                self.finish_member();
                return Ok(1);
            }
            Target::Part { path: name, content_type }
        };
        let length = data.len();
        if let Utf16Signature::Utf16 { order, bom_bytes } = utf16_signature(&data[..data.len().min(4)], true) {
            self.retained_bytes = self.retained_bytes.saturating_add(data.capacity());
            self.output = Some(data);
            self.target = Some(target);
            self.utf16_order = Some(order);
            self.utf16_skip = bom_bytes;
            self.utf16_position = bom_bytes;
            self.utf16_measure = Some(Utf16Measure::new(order, self.contract.max_output_bytes));
            self.phase = Phase::Utf16Measure;
            return Ok(1);
        }
        let text = String::from_utf8(data).map_err(|_| match &target {
            Target::ContentTypes => opc_failure(OpcError::MalformedContentTypes("not valid utf-8".into())),
            Target::Relationships(part) => opc_failure(OpcError::MalformedRelationships { part: part.clone(), detail: "not valid utf-8".into() }),
            Target::Part { path, .. } => xlsx_failure(XlsxError::Xml { part: path.clone(), detail: "not valid utf-8".into() }),
        })?;
        self.retained_bytes = self.retained_bytes.saturating_add(length);
        self.parsing = Some(Box::new(XmlDocumentCursor::new(text)));
        self.parsed = 0;
        self.target = Some(target);
        self.phase = Phase::Parse;
        Ok((length as u64).div_ceil(64).clamp(1, allowance))
    }

    fn measure_utf16(&mut self, allowance: u64) -> Result<u64, MediaError> {
        let source = self.output.as_ref().ok_or_else(|| failure("UTF-16 member is missing"))?;
        let end = self.utf16_position.saturating_add(usize::try_from(allowance).unwrap_or(usize::MAX)).min(source.len());
        let measure = self.utf16_measure.as_mut().ok_or_else(|| failure("UTF-16 measurement is missing"))?;
        for byte in &source[self.utf16_position..end] { measure.push(*byte).map_err(|_| failure("invalid or oversized UTF-16 XML"))?; }
        let used = end.saturating_sub(self.utf16_position);
        self.utf16_position = end;
        if end == source.len() {
            self.utf16_extent = measure.finish().map_err(|_| failure("invalid UTF-16 XML tail"))?;
            self.utf16_measure = None;
            self.phase = Phase::Utf16Create;
        }
        Ok((used as u64).max(1))
    }

    fn advance_utf16(&mut self, context: &mut StepContext<'_>) -> Result<NaturalFileDecodeStep<XlsxSnapshot>, NaturalFileDecodeFailure> {
        use semio_framework_value::{RetainedCloneStep, RetainedWorkOutcome};
        let grant = context.retained_grant();
        if self.phase == Phase::Utf16Create {
            let demand = RetirementDemand { copy_bytes: 2 * size_of::<Utf16OwnedWork>() + 2 * size_of::<Option<Vec<u8>>>(), depth: 1, ..Default::default() };
            let Some((result, performed)) = context.with_original_source_effect(grant, |_, effect| -> Result<RetainedCloneStep, ValueError> {
                if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                let source = self.output.take().ok_or_else(|| ValueError::invariant("UTF-16 source is missing"))?;
                let order = self.utf16_order.expect("UTF-16 order is present");
                match Utf16OwnedWork::new(source, order, self.utf16_skip, self.utf16_extent) {
                    Ok(work) => self.utf16_work = Some(work),
                    Err((error, source)) => { self.output = Some(source); return Err(error); }
                }
                self.phase = Phase::Utf16Transfer;
                Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
            }).map_err(|error| NaturalFileDecodeFailure::Original(error.into()))? else { return Ok(NaturalFileDecodeStep::Yield); };
            semio_plugin::__job::receive_original_retained_work(context, RetainedWorkOutcome { result, work: performed })?;
            self.progress.completed_work_units = self.progress.completed_work_units.saturating_add(u64::try_from(performed).unwrap_or(u64::MAX));
            self.progress.owned_output_bytes = self.owned();
            return if performed == 0 { Ok(NaturalFileDecodeStep::Yield) } else { Ok(NaturalFileDecodeStep::Progress(self.progress)) };
        }
        let mut transferred = None;
        let work = self.utf16_work.as_mut().ok_or_else(|| failure("UTF-16 work is missing"))?;
        let retiring = self.phase == Phase::Utf16Retire;
        let Some((result, performed)) = context.with_original_source_effect(grant, |_, effect| -> Result<RetainedCloneStep, ValueError> {
            if retiring {
                return settle_close_poll(work.close_step(256, effect));
            }
            if work.ready() {
                let Some((text, progress)) = work.take(effect)? else { return Ok(RetainedCloneStep::Progress(Default::default())); };
                transferred = Some(text);
                work.begin_close();
                return Ok(RetainedCloneStep::Progress(progress));
            }
            Ok(RetainedCloneStep::Progress(work.step(effect)?))
        }).map_err(|error| NaturalFileDecodeFailure::Original(error.into()))? else { return Ok(NaturalFileDecodeStep::Yield); };
        let step = semio_plugin::__job::receive_original_retained_work(context, RetainedWorkOutcome { result, work: performed })?;
        let receipt = step.progress();
        self.retained_bytes = self.retained_bytes.saturating_add(receipt.retained_capacity_bytes).saturating_sub(receipt.released_bytes);
        if let Some(text) = transferred {
            let order = self.utf16_order.ok_or_else(|| failure("UTF-16 order is missing"))?;
            self.parsing = Some(Box::new(XmlDocumentCursor::new_transcoded_utf16(text, order)));
            self.parsed = 0;
            self.phase = Phase::Utf16Retire;
        } else if retiring && self.utf16_work.as_ref().is_some_and(Utf16OwnedWork::terminal_is_empty) {
            self.utf16_work = None;
            self.phase = Phase::Parse;
        }
        self.progress.completed_work_units = self.progress.completed_work_units.saturating_add(u64::try_from(performed).unwrap_or(u64::MAX));
        self.progress.owned_output_bytes = self.owned();
        if performed == 0 { Ok(NaturalFileDecodeStep::Yield) } else { Ok(NaturalFileDecodeStep::Progress(self.progress)) }
    }

    fn parse(&mut self, allowance: u64) -> Result<u64, MediaError> {
        let cursor = self.parsing.as_mut().ok_or_else(|| failure("XLSX XML cursor is missing"))?;
        let step = cursor.advance(usize::try_from(allowance).unwrap_or(usize::MAX));
        let units = (cursor.consumed().saturating_sub(self.parsed) as u64).clamp(1, allowance);
        self.parsed = cursor.consumed();
        let target = self.target.as_ref().ok_or_else(|| failure("XLSX XML target is missing"))?;
        let document = match step {
            Ok(XmlCursorStep::More) => return Ok(units),
            Ok(XmlCursorStep::Complete(document)) => document,
            Err(detail) => return Err(match target {
                Target::ContentTypes => opc_failure(OpcError::Xml { part: CONTENT_TYPES_PART.into(), detail }),
                Target::Relationships(part) => opc_failure(OpcError::Xml { part: part.clone(), detail }),
                Target::Part { path, .. } => xlsx_failure(XlsxError::Xml { part: path.clone(), detail }),
            }),
        };
        let snapshot = self.snapshot.as_mut().ok_or_else(|| failure("XLSX snapshot is missing"))?;
        match self.target.take().expect("XLSX XML target checked above") {
            Target::ContentTypes => snapshot.opc.content_types = opc_content_types_from_document(&document).map_err(opc_failure)?,
            Target::Relationships(part) => {
                let (owner, relationships) = opc_relationships_from_document(&document, &part).map_err(opc_failure)?;
                snapshot.opc.relationships.replace_owner(owner, relationships);
            }
            Target::Part { path, content_type } => snapshot.xml_parts.push(XlsxXmlPart { path, content_type, document }),
        }
        self.parsing = None;
        self.finish_member();
        Ok(units)
    }

    fn finish_member(&mut self) {
        self.ordinal += 1;
        self.progress.decoded_items = self.ordinal;
        self.phase = if self.ordinal == self.members.len() { Phase::Assemble } else { Phase::Begin };
    }

    fn assemble(&mut self) -> Result<XlsxSnapshot, MediaError> {
        let snapshot = self.snapshot.as_ref().ok_or_else(|| failure("XLSX snapshot is missing"))?;
        snapshot.validate_authority().map_err(xlsx_failure)?;
        (self.gate)(snapshot).map_err(xlsx_failure)?;
        self.phase = Phase::Done;
        self.snapshot.take().ok_or_else(|| failure("XLSX snapshot is missing"))
    }

    fn quote(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(retirement) = self.retirement.as_ref() { return artifact_retirement_box_demands(retirement, body); }
        if let Some(work) = self.utf16_work.as_ref() { return work.close_demand(body); }
        if self.output.is_some() || self.text.is_some() || self.archive.is_some() { return Ok(retirement_birth::<Vec<u8>>()); }
        if self.partial.is_some() { return Ok(retirement_birth::<XmlNode>()); }
        if self.snapshot.is_some() { return Ok(retirement_birth::<XlsxSnapshot>()); }
        if let Some(source) = self.paged.as_ref() { return source.next_demand(body); }
        Ok(RetirementDemand { depth: 1, ..Default::default() })
    }
}

impl NaturalFileDecodeCursor<XlsxSnapshot> for NaturalXlsxDecoder {
    fn next_work_demand(&self) -> Result<Option<RetirementDemand>, ValueError> {
        match self.phase {
            Phase::Utf16Create => Ok(Some(RetirementDemand { copy_bytes: 2 * size_of::<Utf16OwnedWork>() + 2 * size_of::<Option<Vec<u8>>>(), depth: 1, ..Default::default() })),
            Phase::Utf16Transfer => self.utf16_work.as_ref().ok_or_else(|| ValueError::invariant("UTF-16 work is missing"))?.demand().map(Some),
            Phase::Utf16Retire => self.utf16_work.as_ref().ok_or_else(|| ValueError::invariant("UTF-16 work is missing"))?.close_demand(256).map(Some),
            _ => Ok(None),
        }
    }
    fn advance(&mut self, context: &mut StepContext<'_>) -> Result<NaturalFileDecodeStep<XlsxSnapshot>, NaturalFileDecodeFailure> {
        if matches!(self.phase, Phase::Utf16Create | Phase::Utf16Transfer | Phase::Utf16Retire) { return self.advance_utf16(context); }
        let limit = self.contract.max_work_units_per_step.min(context.fuel_remaining());
        let mut spent = 0u64;
        let mut finished = None;
        while spent < limit && !context.is_cancelled() && !(spent > 0 && context.should_yield()) {
            let (units, snapshot) = self.next(limit - spent)?;
            spent = spent.saturating_add(units.min(limit - spent));
            if snapshot.is_some() { finished = snapshot; break; }
            if matches!(self.phase, Phase::Utf16Create | Phase::Utf16Transfer | Phase::Utf16Retire) { break; }
        }
        context.consume_fuel(spent);
        self.progress.completed_work_units = self.progress.completed_work_units.saturating_add(spent);
        self.progress.owned_output_bytes = self.owned();
        match finished {
            Some(snapshot) => Ok(NaturalFileDecodeStep::Complete { snapshot, progress: self.progress }),
            None if spent == 0 => Ok(NaturalFileDecodeStep::Yield),
            None => Ok(NaturalFileDecodeStep::Progress(self.progress)),
        }
    }

    fn begin_close(&mut self) {
        if let Some(work) = self.utf16_work.as_mut() { work.begin_close(); }
        if let Some(mut cursor) = self.parsing.take() {
            self.partial = cursor.take_partial();
            self.text = Some(cursor.take_text().into_bytes());
        }
        self.inflater = None;
        self.current = None;
        self.members = Vec::new();
        self.directory_locator = None;
        self.directory = None;
        self.target = None;
        self.phase = Phase::Closing;
    }

    fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<PluginLifecycleStep, ValueError> {
        if let Some(work) = self.utf16_work.as_mut() {
            let step = settle_close_poll(work.close_step(effect.grant().maximum_copy_bytes, effect))?;
            if work.terminal_is_empty() { self.utf16_work = None; }
            return Ok(PluginLifecycleStep::Progress(step.progress()));
        }
        if self.retirement.is_some() {
            let body = effect.grant().maximum_copy_bytes;
            let step = settle_close_poll(artifact_retirement_box_close_step(&mut self.retirement, body, effect))?;
            return Ok(PluginLifecycleStep::Progress(step.progress()));
        }
        if self.output.is_some() { return admit_retirement(&mut self.output, &mut self.retirement, effect); }
        if self.text.is_some() { return admit_retirement(&mut self.text, &mut self.retirement, effect); }
        if self.archive.is_some() { return admit_retirement(&mut self.archive, &mut self.retirement, effect); }
        if self.partial.is_some() { return admit_retirement(&mut self.partial, &mut self.retirement, effect); }
        if self.snapshot.is_some() { return admit_retirement(&mut self.snapshot, &mut self.retirement, effect); }
        let Some(source) = self.paged.as_mut() else { return Ok(PluginLifecycleStep::Complete(Default::default())); };
        let settled = settle_close_poll(source.step(effect.grant().maximum_copy_bytes, effect))?;
        if source.terminal_is_empty() { self.paged = None; return Ok(PluginLifecycleStep::Complete(settled.progress())); }
        Ok(PluginLifecycleStep::Progress(settled.progress()))
    }

    fn retirement_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        self.quote(body)
    }

    fn terminal_is_empty(&self) -> bool {
        self.phase == Phase::Closing && self.utf16_work.is_none() && self.retirement.is_none() && self.output.is_none() && self.text.is_none() && self.partial.is_none()
            && self.snapshot.is_none() && self.archive.is_none() && self.paged.is_none()
    }
}

fn retirement_birth<T: semio_framework_value::RetireOwned>() -> RetirementDemand {
    RetirementDemand { capacity_bytes: semio_framework_value::retirement::owned_retirement_birth_bytes::<T>(), depth: 1, ..Default::default() }
}

fn admit_retirement<T: semio_framework_value::RetireOwned + Send + 'static>(
    value: &mut Option<T>, owner: &mut Option<Box<dyn ErasedSnapshotRetirement>>, effect: &mut RetainedAllocationEffect<'_>,
) -> Result<PluginLifecycleStep, ValueError> {
    let progress = match semio_framework_value::retirement::admit_owned_retirement(value, effect).result? {
        Some((retirement, progress)) => { *owner = Some(retirement); progress }
        None => RetainedCloneProgress::default(),
    };
    Ok(PluginLifecycleStep::Progress(progress))
}

fn failure(reason: &str) -> MediaError { MediaError::Payload(NATURAL_FILE_PORT.into(), reason.into()) }

fn xlsx_failure(error: XlsxError) -> MediaError { failure(&error.to_string()) }

fn opc_failure(error: OpcError) -> MediaError { xlsx_failure(XlsxError::Opc(error)) }

fn zip_failure(error: ZipError) -> MediaError { opc_failure(OpcError::Zip(error)) }

fn inflate_failure(error: DeflateError) -> MediaError { zip_failure(ZipError::Malformed(format!("inflate refusal: {error:?}"))) }
