//! 📚️ Advances the elected archived document, its owned resources and the typed snapshot.
use super::archive_resources::ArchiveResources;
use super::pending::Files;
use super::snapshot_candidate::SnapshotCandidate;
use super::stable_source::StableSource;
use super::wire_receive::WireReceive;
use super::wire_source::{WireKind, WireSource};
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::{
    io::scene_assembly::SourceArchiveSet, schema::snapshot::{GltfDocument, GltfSourceForm},
};
use std::ops::Range;

#[derive(Clone, Default)]
enum Stage {
    #[default]
    Select,
    Format,
    ReuseSelect(GltfSourceForm, Range<usize>, Option<Range<usize>>, usize),
    ReuseGlb(Range<usize>, Option<Range<usize>>, usize),
    Extent(GltfSourceForm),
    Admit(GltfSourceForm, bool, Range<usize>),
    Copy(GltfSourceForm, bool),
    Trim(Option<usize>, bool),
    Decode(GltfSourceForm, bool, Option<usize>),
    Release(GltfSourceForm, bool, Option<usize>),
    Resources(GltfSourceForm),
    Snapshot(GltfSourceForm),
    Ready,
}

#[derive(Default)]
pub(super) struct ArchiveAssembly {
    started: bool,
    package: SourceArchiveSet,
    stage: Stage,
    resources: Option<ArchiveResources>,
    opaque_count: usize,
}

impl ArchiveAssembly {
    pub(super) fn started(&self) -> bool { self.started }

    pub(super) fn stage(&self) -> &'static str {
        match self.stage {
            Stage::Select | Stage::ReuseSelect(..) => "gltf-import-archive-members",
            Stage::Format | Stage::ReuseGlb(..) | Stage::Extent(_) | Stage::Admit(..) | Stage::Copy(..) | Stage::Trim(..) => "gltf-import-archive-wire",
            Stage::Decode(..) => "gltf-import-json",
            Stage::Release(..) => "gltf-import-wire-retire",
            Stage::Resources(_) => "gltf-import-resource-binding",
            Stage::Snapshot(_) => "gltf-import-snapshot",
            Stage::Ready => "gltf-import-publication",
        }
    }

    /// 🤝️ Reuses a released direct document only after proving its exact original JSON borrow.
    pub(super) fn begin_released(
        &mut self, source: &StableSource<Files>, wire: &WireSource, receiver: &WireReceive<GltfDocument>, cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        if self.started { return Err(ValueError::invariant("glTF archive assembly already started").into()); }
        if !receiver.wire_released() { return Err(ValueError::invariant("glTF direct wire is not released").into()); }
        let document = receiver.output().ok_or_else(|| ValueError::invariant("glTF direct document is absent"))?;
        let Some(files) = source.source(cx)? else { return Ok(false); };
        if files.len()!=1 { return Err(ValueError::invariant("glTF direct package is not singular").into()); }
        let Some(view) = wire.view(files, cx)? else { return Ok(false); };
        let proof=receiver.release_proof().ok_or_else(||ValueError::invariant("glTF direct wire proof is absent"))?;
        if view.ordinal!=0 || !proof.matches(view.json,cx) { return Err(ValueError::invariant("glTF direct wire release changed").into()); }
        let form=match view.kind { WireKind::Json=>GltfSourceForm::Json, WireKind::Glb=>GltfSourceForm::Glb };
        let copy=std::mem::size_of::<Stage>()+std::mem::size_of::<bool>()+std::mem::size_of::<usize>();
        if !pay(copy,cx)? { return Ok(false); }
        self.opaque_count=view.opaque_count;
        self.stage=Stage::ReuseSelect(form,view.json_range,view.bin_range,document as *const GltfDocument as usize);
        self.started=true;Ok(true)
    }

    /// 🧭️ Runs one funded step with the existing original reader, buffers and snapshot constructor.
    pub(super) fn advance(
        &mut self, source: &StableSource<Files>, receiver: &mut WireReceive<GltfDocument>,
        candidate: &mut SnapshotCandidate, cx: &mut StepContext<'_>,
    ) -> Result<(), OriginalTurnFailure> {
        if cx.is_cancelled() || cx.should_yield() { return Ok(()); }
        self.started = true;
        if let Stage::ReuseSelect(form,json,bin,address)=self.stage.clone() {
            let document=receiver.output().ok_or_else(||ValueError::invariant("glTF reused document is absent"))?;
            if document as *const GltfDocument as usize != address { return Err(ValueError::invariant("glTF reused document changed").into()); }
            let Some(member)=self.package.select(source,cx)? else{return Ok(())};
            if member!=0 { return Err(ValueError::invariant("glTF direct package selected a different member").into()); }
            if form==GltfSourceForm::Json {
                if !pay(std::mem::size_of::<Option<ArchiveResources>>()+std::mem::size_of::<Stage>(),cx)? { return Ok(()); }
                self.resources=Some(ArchiveResources::new(false));self.stage=Stage::Resources(form);
            } else {
                if !pay(std::mem::size_of::<Stage>(),cx)? { return Ok(()); }
                self.stage=Stage::ReuseGlb(json,bin,address);
            }
            return Ok(());
        }
        if matches!(self.stage, Stage::Select) {
            if self.package.select(source, cx)?.is_some() { self.stage = Stage::Format; }
            return Ok(());
        }
        let (package, archive) = self.package.selected().ok_or_else(|| ValueError::invariant("glTF package election is absent"))?;
        match self.stage.clone() {
            Stage::ReuseGlb(json,bin,address) => {
                let document=receiver.output().ok_or_else(||ValueError::invariant("glTF reused document is absent"))?;
                if document as *const GltfDocument as usize != address { return Err(ValueError::invariant("glTF reused document changed").into()); }
                let Some(layout)=package.glb_layout(source,archive,cx)? else{return Ok(())};
                if layout.json.start!=json.start || json.end>layout.json.end || layout.bin!=bin || layout.opaque_count!=self.opaque_count { return Err(ValueError::invariant("glTF direct and package GLB layouts disagree").into()); }
                if bin.is_none() && document.buffers.first().is_some_and(|buffer|buffer.uri.is_none()) { return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"the archived GLB first buffer requires a BIN chunk").into()); }
                if !pay(std::mem::size_of::<Option<ArchiveResources>>()+std::mem::size_of::<Stage>(),cx)? { return Ok(()); }
                self.resources=Some(ArchiveResources::new(bin.is_some()));self.stage=Stage::Resources(GltfSourceForm::Glb);
            }
            Stage::Format => {
                if let Some(form) = package.root_format(source, archive, cx)? { self.stage = Stage::Extent(form); }
            }
            Stage::Extent(GltfSourceForm::Glb) => {
                if let Some(layout) = package.glb_layout(source, archive, cx)? {
                    self.opaque_count = layout.opaque_count;
                    self.stage = Stage::Admit(GltfSourceForm::Glb, layout.bin.is_some(), layout.json);
                }
            }
            Stage::Extent(GltfSourceForm::Json) => {
                if let Some(length) = package.member_len(source, archive, cx)? {
                    self.stage = Stage::Admit(GltfSourceForm::Json, false, 0..length);
                }
            }
            Stage::Admit(form, bin, range) => {
                if package.begin_wire(source, archive, range, cx)? { self.stage = Stage::Copy(form, bin); }
            }
            Stage::Copy(form, bin) => {
                if package.advance_wire(source, archive, cx)? {
                    self.stage = if form == GltfSourceForm::Glb { Stage::Trim(None, bin) } else { Stage::Decode(form, bin, None) };
                }
            }
            Stage::Trim(limit, bin) => {
                let Some(bytes) = package.wire(source, archive, cx)? else { return Ok(()); };
                let end = limit.unwrap_or(bytes.len());
                let start = end.saturating_sub(cx.fuel_remaining().min(1024) as usize);
                let found = bytes[start..end].iter().rposition(|byte| !matches!(*byte, 0 | b' ' | b'\t' | b'\n' | b'\r'));
                let tested = found.map_or(end - start, |offset| end - start - offset);
                cx.consume_fuel(tested as u64);
                self.stage = match found {
                    Some(offset) => Stage::Decode(GltfSourceForm::Glb, bin, Some(start + offset + 1)),
                    None if start == 0 => Stage::Decode(GltfSourceForm::Glb, bin, Some(0)),
                    None => Stage::Trim(Some(start), bin),
                };
            }
            Stage::Decode(form, bin, length) => {
                let Some(wire) = package.wire(source, archive, cx)? else { return Ok(()); };
                let wire = json_wire(wire, form, length)?;
                if receiver.advance(wire, cx)? { self.stage = Stage::Release(form, bin, length); }
            }
            Stage::Release(form, bin, length) => {
                if form == GltfSourceForm::Glb && !bin
                    && receiver.output().and_then(|document| document.buffers.first()).is_some_and(|buffer| buffer.uri.is_none())
                {
                    return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "the archived GLB first buffer requires a BIN chunk").into());
                }
                if receiver.finish_wire(cx)? {
                    let Some(wire) = package.wire(source, archive, cx)? else { return Ok(()); };
                    let proof = receiver.release_proof().ok_or_else(|| ValueError::invariant("glTF archive wire release proof is absent"))?;
                    if !proof.matches(json_wire(wire, form, length)?, cx) { return Err(ValueError::invariant("glTF archive wire release changed").into()); }
                    self.resources = Some(ArchiveResources::new(bin));
                    self.stage = Stage::Resources(form);
                }
            }
            Stage::Resources(form) => {
                let resources = self.resources.as_mut().ok_or_else(|| ValueError::invariant("glTF archive resources are absent"))?;
                let document = receiver.released_slot(cx).ok_or_else(|| ValueError::invariant("glTF archive document is absent"))?;
                if resources.advance(source, package, archive, document, cx)? { self.stage = Stage::Snapshot(form); }
            }
            Stage::Snapshot(form) => {
                let document = receiver.released_slot(cx).ok_or_else(|| ValueError::invariant("glTF archive document is absent"))?;
                let buffers = self.resources.as_mut().and_then(|resources| resources.settled_slot(cx))
                    .ok_or_else(|| ValueError::invariant("glTF archive buffer directory is absent"))?;
                if candidate.advance(document, buffers, form, self.opaque_count != 0, cx)? { self.stage = Stage::Ready; }
            }
            Stage::Select | Stage::ReuseSelect(..) | Stage::Ready => {}
        }
        Ok(())
    }

    /// 📏️ Quotes the dependency that must retire next, keeping the original archive live for its decoder.
    pub(super) fn close_demands(
        &self, receiver: &WireReceive<GltfDocument>, body: usize,
    ) -> Result<RetirementDemand, ValueError> {
        if !receiver.terminal_is_empty() && !receiver.wire_released() { return receiver.close_demands(body); }
        if let Some(resources) = self.resources.as_ref().filter(|resources| !resources.empty()) { return resources.close_demands(body); }
        if !self.package.empty() { return self.package.close_demands(body); }
        if receiver.terminal_is_empty() { Ok(RetirementDemand::default()) } else { receiver.close_demands(body) }
    }

    /// ♻️ Returns a live decoder first, then resources and package, and finally the released typed document.
    pub(super) fn close(
        &mut self, source: &StableSource<Files>, receiver: &mut WireReceive<GltfDocument>, cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        if !receiver.terminal_is_empty() && !receiver.wire_released() {
            receiver.close(cx)?;
        } else if let Some(resources) = self.resources.as_mut().filter(|resources| !resources.empty()) {
            resources.close(cx)?;
        } else if !self.package.empty() {
            self.package.close(source, cx)?;
        } else if !receiver.terminal_is_empty() {
            receiver.close(cx)?;
        }
        Ok(self.empty(receiver))
    }

    pub(super) fn empty(&self, receiver: &WireReceive<GltfDocument>) -> bool {
        self.package.empty() && self.resources.as_ref().is_none_or(ArchiveResources::empty) && receiver.terminal_is_empty()
    }
}

fn json_wire(bytes: &[u8], form: GltfSourceForm, length: Option<usize>) -> Result<&[u8], ValueError> {
    let wire = bytes.get(..length.unwrap_or(bytes.len()))
        .ok_or_else(|| ValueError::invariant("glTF archive JSON extent changed"))?;
    Ok(if form == GltfSourceForm::Json { wire.strip_prefix(b"\xef\xbb\xbf").unwrap_or(wire) } else { wire })
}

fn pay(copy:usize,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
 let progress=RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()};
 if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||cx.retained_grant().maximum_depth==0||!progress.fits(cx.retained_grant()){return Ok(false)}
 cx.consume_fuel(1);cx.consume_retained(progress)?;Ok(true)
}
