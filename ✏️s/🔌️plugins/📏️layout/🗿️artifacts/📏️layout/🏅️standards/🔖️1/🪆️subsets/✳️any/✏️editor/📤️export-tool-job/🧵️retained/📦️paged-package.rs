//! 📦️ Connects the package archive to one authenticated paged Original at a time.
use super::{asset, invalid, paid, sum, LayoutExportJob, LayoutOriginalExportWork, ParentSource, WorkInput};
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{RetirementDemand, ValueError, paged::PagedBytes, retained_clone::{RetainedCloneRef, RetainedCloneSource, StagedSourceAdmission}, retirement::controlled::ControlledRetirement};
use semio_plugin::app::{DocumentOriginalPagedRead, DocumentOriginalReadAuthority};
use semio_s_artifact_layout_layout_engine_export::LayoutExportWorkTurn;
use semio_s_artifact_layout_layout_export_sources::asset_source::{
    PackageAssetProvider, PackageAssetRead, PackageAssetRequest,
    coordinator::{AssetSourceIdentity, PackageAssetCoordinator, RetainedPackageAssetProvider},
};
use semio_s_artifact_layout_layout_model::ImageLink;
use std::mem::size_of;

const MAXIMUM_SOURCE_BYTES: usize = 64 * 1024 * 1024;
type Bytes = PagedBytes<MAXIMUM_SOURCE_BYTES>;
type Reader = DocumentOriginalPagedRead<MAXIMUM_SOURCE_BYTES>;
type Pages = ControlledRetirement<Bytes>;
type Source = RetainedCloneSource<Bytes>;
type Admission = StagedSourceAdmission<Bytes, Bytes>;

pub(super) struct OriginalPackage {
    coordinator: PackageAssetCoordinator,
    provider: Provider,
}

struct Provider {
    identity: u64,
    input: Option<PackageInput>,
}

struct PackageInput {
    index: usize,
    reader: Reader,
    pages: Option<Pages>,
    admission: Option<ControlledRetirement<Admission>>,
    source: Option<Source>,
    missing: bool,
}

fn has_original(link: &ImageLink) -> bool {
    link.state.as_deref() == Some("ready") && link.hash.starts_with("blake3:")
}

fn authority<'a>(input: &WorkInput<'a>) -> Result<&'a DocumentOriginalReadAuthority, ValueError> {
    input.context.and_then(|context| context.document_original_read(input.operation))
        .ok_or_else(|| invalid("package Original read authority is absent"))
}

fn metadata<T>() -> RetirementDemand {
    RetirementDemand { copy_bytes: 2 * size_of::<Option<T>>(), depth: 1, ..Default::default() }
}

impl OriginalPackage {
    pub(super) fn birth_demand() -> RetirementDemand { metadata::<Self>() }

    pub(super) fn new(parent: &ParentSource, input: &WorkInput<'_>, cx: &mut StepContext<'_>) -> Result<Option<Self>, OriginalTurnFailure> {
        let demand = Self::birth_demand();
        if !LayoutOriginalExportWork::enter(cx, demand, 1) { return Ok(None); }
        let provider = Provider { identity: input.operation.operation_id, input: None };
        let coordinator = PackageAssetCoordinator::new(parent.try_borrow()?, &provider, input.operation.canonical_base_revision, cx.operation(), cx.generation())?;
        LayoutOriginalExportWork::consume(cx, demand, 0)?;
        Ok(Some(Self { coordinator, provider }))
    }

    fn needs_input(&self, parent: &ParentSource, input: &WorkInput<'_>) -> Result<Option<usize>, ValueError> {
        let Some(index) = self.coordinator.required_source() else { return Ok(None) };
        let link = asset::current_link(parent, input.snapshot, input.operation, index)?.ok_or_else(|| invalid("package Original link disappeared"))?;
        Ok((has_original(link) && self.provider.input.as_ref().is_none_or(|source| !source.ready() && !source.given_up())).then_some(index))
    }

    fn old_input(&self) -> bool {
        self.provider.input.as_ref().is_some_and(|source| Some(source.index) != self.coordinator.current_link())
    }

    pub(super) fn demand(&self, parent: &ParentSource, input: &WorkInput<'_>, export: &LayoutExportJob, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.old_input() { return self.input_close_demand(body); }
        if let Some(index) = self.needs_input(parent, input)? {
            if let Some(source) = self.provider.input.as_ref() {
                let link = asset::current_link(parent, input.snapshot, input.operation, index)?.ok_or_else(|| invalid("package Original link disappeared"))?;
                if source.missing { return source.close_demand(body); }
                return source.demand(authority(input)?, &link.id, body);
            }
            return PackageInput::birth_demand();
        }
        export.original_package_work_demand(&|output| self.coordinator.demand_with_source_depth(output, self.provider.read_depth()?), &|lookup| self.coordinator.lookup_demand(lookup).map(|(demand, _)| demand))
    }

    pub(super) fn advance(&mut self, parent: &ParentSource, input: &WorkInput<'_>, export: &mut LayoutExportJob, cx: &mut StepContext<'_>) -> Result<LayoutExportWorkTurn, OriginalTurnFailure> {
        if self.old_input() {
            self.close_input(cx)?;
            return Ok(LayoutExportWorkTurn::Pending);
        }
        if let Some(index) = self.needs_input(parent, input)? {
            let link = asset::current_link(parent, input.snapshot, input.operation, index)?.ok_or_else(|| invalid("package Original link disappeared"))?;
            let authority = authority(input)?;
            if let Some(source) = self.provider.input.as_mut() {
                if source.missing { source.close_step(cx)?; }
                else if let Err(failure) = source.advance(authority, &link.id, cx) {
                    if cx.is_cancelled() || !source.reading() || link.proxy_data_url.as_deref().is_none_or(str::is_empty) { return Err(failure); }
                    source.missing = true;
                    export.reject_original_package_link(&link.id);
                }
            }
            else if let Some(source) = PackageInput::new(index, link, authority, cx)? { self.provider.input = Some(source); }
            return Ok(LayoutExportWorkTurn::Pending);
        }
        let mut turn = self.coordinator.with_authority(parent, &self.provider, input.operation)?;
        export.advance_original_package(cx, &mut turn)
    }

    fn input_close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        let source = self.provider.input.as_ref().ok_or_else(|| invalid("package Original input is absent"))?;
        if source.terminal_is_empty() { Ok(metadata::<PackageInput>()) } else { source.close_demand(body) }
    }

    fn close_input(&mut self, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        let source = self.provider.input.as_mut().ok_or_else(|| invalid("package Original input is absent"))?;
        if !source.terminal_is_empty() { return source.close_step(cx); }
        let demand = metadata::<PackageInput>();
        if LayoutOriginalExportWork::enter_close(cx, demand) {
            LayoutOriginalExportWork::consume(cx, demand, 0)?;
            self.provider.input.take();
        }
        Ok(())
    }

    pub(super) fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.provider.input.is_some() { self.input_close_demand(body) } else { self.coordinator.close_demand() }
    }

    pub(super) fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if self.provider.input.is_some() { self.close_input(cx)?; } else { self.coordinator.close(cx)?; }
        Ok(())
    }

    pub(super) fn terminal_is_empty(&self) -> bool {
        self.provider.input.is_none() && self.coordinator.terminal_is_empty()
    }
}

impl PackageInput {
    fn birth_demand() -> Result<RetirementDemand, ValueError> {
        sum(Reader::begin_demand(), metadata::<usize>())
    }

    fn new(index: usize, link: &ImageLink, authority: &DocumentOriginalReadAuthority, cx: &mut StepContext<'_>) -> Result<Option<Self>, OriginalTurnFailure> {
        const HASH_WORK: u64 = 32;
        if !LayoutOriginalExportWork::enter(cx, Self::birth_demand()?, 3) || cx.fuel_remaining() < HASH_WORK + 3 { return Ok(None); }
        cx.consume_fuel(HASH_WORK);
        let source = asset::qualified_original_address(link)?;
        let Some(reader) = Reader::begin(authority, source.link, source.hash, cx)? else { return Ok(None) };
        LayoutOriginalExportWork::consume(cx, metadata::<usize>(), 0)?;
        Ok(Some(Self { index, reader, pages: None, admission: None, source: None, missing: false }))
    }

    /// 📖️ Whether the input still reads from its host, so a refusal means the Original is not to be had.
    fn reading(&self) -> bool { self.pages.is_none() && self.admission.is_none() && self.source.is_none() }

    /// 🕳️ Whether the Original proved unavailable and its read has closed; the package keeps the preview alone.
    fn given_up(&self) -> bool { self.missing && self.reader.terminal_is_empty() }

    fn ready(&self) -> bool { self.reader.terminal_is_empty() && self.admission.is_none() && self.source.is_some() }

    fn demand(&self, authority: &DocumentOriginalReadAuthority, link: &str, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(staging) = self.admission.as_ref().and_then(ControlledRetirement::original) {
            return if staging.terminal_is_empty() { Ok(metadata::<ControlledRetirement<Admission>>()) } else { staging.next_owned_demand() };
        }
        if self.pages.is_some() { return sum(metadata::<Pages>(), metadata::<ControlledRetirement<Admission>>()); }
        if self.reader.is_ready() { return sum(Reader::take_demand(), metadata::<Pages>()); }
        self.reader.demand(authority, link, body)
    }

    fn advance(&mut self, authority: &DocumentOriginalReadAuthority, link: &str, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if let Some(staging) = self.admission.as_mut().and_then(ControlledRetirement::original_mut) {
            if staging.terminal_is_empty() {
                LayoutOriginalExportWork::consume(cx, metadata::<ControlledRetirement<Admission>>(), 0)?;
                let mut owner = self.admission.take().expect("completed package source admission");
                owner.take_original().ok_or_else(|| invalid("completed package source admission became unavailable"))?;
            } else if let Some((turn, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| staging.advance_owned(&mut self.source, effect))? {
                cx.consume_work(work);
                paid(cx, turn.result, |step| step.progress())?;
            }
        } else if let Some(pages) = self.pages.as_mut() {
            let demand = sum(metadata::<Pages>(), metadata::<ControlledRetirement<Admission>>())?;
            LayoutOriginalExportWork::consume(cx, demand, 0)?;
            let original = pages.take_original().ok_or_else(|| invalid("package Original pages are unavailable for sealing"))?;
            self.admission = Some(ControlledRetirement::retain(Admission::owned(original)));
            self.pages.take();
        } else if self.reader.is_ready() {
            if cx.fuel_remaining() < 2 { return Ok(()); }
            if let Some(pages) = self.reader.take(cx)? {
                LayoutOriginalExportWork::consume(cx, metadata::<Pages>(), 0)?;
                self.pages = Some(pages);
            }
        } else {
            self.reader.advance(authority, link, cx)?;
        }
        Ok(())
    }

    fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.reader.terminal_is_empty() { return self.reader.close_demand(body); }
        if let Some(pages) = self.pages.as_ref().filter(|owner| !owner.terminal_is_empty()) { return pages.next_demand(body); }
        if let Some(staging) = self.admission.as_ref().filter(|owner| !owner.terminal_is_empty()) { return staging.next_demand(body); }
        self.source.as_ref().map_or_else(|| Ok(Default::default()), |source| source.next_close_demand(body))
    }

    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if !self.reader.terminal_is_empty() { self.reader.close_step(cx)?; return Ok(()); }
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.close_demand(body)?;
        if let Some(pages) = self.pages.as_mut().filter(|owner| !owner.terminal_is_empty()) {
            semio_framework_job::close_original_source_effect_step(cx, demand, |effect| pages.step(body, effect))?;
        } else if let Some(staging) = self.admission.as_mut().filter(|owner| !owner.terminal_is_empty()) {
            semio_framework_job::close_original_source_effect_step(cx, demand, |effect| staging.step(body, effect))?;
        } else if let Some(source) = self.source.as_mut().filter(|owner| !owner.terminal_is_empty()) {
            semio_framework_job::close_original_source_effect_step(cx, demand, |effect| source.close_step(body, effect))?;
        }
        Ok(())
    }

    fn terminal_is_empty(&self) -> bool {
        self.reader.terminal_is_empty() && self.pages.as_ref().is_none_or(ControlledRetirement::terminal_is_empty)
            && self.admission.as_ref().is_none_or(ControlledRetirement::terminal_is_empty)
            && self.source.as_ref().is_none_or(Source::terminal_is_empty)
    }
}

impl Provider {
    fn read_depth(&self) -> Result<usize, ValueError> {
        let Some(source) = self.input.as_ref().and_then(|input| input.source.as_ref()) else { return Ok(1) };
        Ok(source.try_borrow()?.get().byte_read_depth(0)?.max(1))
    }

    fn source<'a>(&'a self, request: &PackageAssetRequest<'_>) -> Result<Option<RetainedCloneRef<'a, Bytes>>, ValueError> {
        let Some(input) = self.input.as_ref() else { return Ok(None) };
        if input.index != request.link_index { return Err(invalid("package Original source changed links")); }
        if !input.ready() { return Ok(None); }
        input.source.as_ref().map(Source::try_borrow).transpose()
    }
}

impl PackageAssetProvider for Provider {
    type Bytes = Bytes;

    fn read<'a>(&'a self, request: &PackageAssetRequest<'_>, cx: &mut StepContext<'_>) -> Result<PackageAssetRead<'a, Bytes>, OriginalTurnFailure> {
        if !has_original(request.link()?) { return Ok(PackageAssetRead::Missing); }
        if self.input.as_ref().is_some_and(|input| input.index == request.link_index && input.given_up()) { return Ok(PackageAssetRead::Missing); }
        let demand = metadata::<RetainedCloneRef<'_, Bytes>>();
        if !LayoutOriginalExportWork::enter(cx, demand, 1) || cx.fuel_remaining() == 0 { return Ok(PackageAssetRead::Pending); }
        let Some(source) = self.source(request)? else { return Ok(PackageAssetRead::Pending) };
        LayoutOriginalExportWork::consume(cx, demand, 0)?;
        Ok(PackageAssetRead::Ready(source))
    }
}

impl RetainedPackageAssetProvider for Provider {
    fn retained_provider_identity(&self) -> u64 { self.identity }

    fn borrow_retained<'a>(&'a self, request: &PackageAssetRequest<'_>, identity: AssetSourceIdentity) -> Result<RetainedCloneRef<'a, Bytes>, ValueError> {
        self.source(request)?.filter(|source| source.reference_identity() == identity)
            .ok_or_else(|| invalid("package Original retained source changed"))
    }
}
