//! 👷️ Retained file work stops at the separately implemented assembly boundary.
use super::file_transaction::{FileOutcome,FileTransaction};
use super::descriptor::{DescriptorPreflight,DescriptorResult,DescriptorStep};
use super::pending::Files;
use super::stable_source::{DirectTransfer,StableSource};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::SourcePreflight;
use super::wire_source::{WireKind,WireSource,WireView};
use super::wire_receive::WireReceive;
use super::direct_resources::{DirectResources,DirectResourceOutcome};
use super::buffer_rows::BufferRows;
use super::buffer_uri::BufferUri;
use super::snapshot_candidate::SnapshotCandidate;
use super::snapshot_publication::SnapshotPublication;
use semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot;
use semio_framework_pack_json::JsonReadLimits;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::{io::import::BufferSource, schema::snapshot::{GltfDocument,GltfSourceForm}};
use super::super::{GltfAnyEditCommand,GltfAnyEditor,GltfSnapshot};
use semio_framework_job::{InteractiveJobCloseStep,OriginalTurnFailure,StepContext};
use semio_framework_value::{RetainedCloneProgress,RetirementDemand,ValueError,ValueRefusalKind};
use semio_plugin::retained_command::{ArtifactCommandInputs,ArtifactCommandWork,ArtifactCommandWorkStep,ArtifactGenesisPublication};
use semio_plugin::{ArtifactInstanceOperationOwnerHandle,EditorApp,Emit};

type App=EditorApp<GltfAnyEditor>;
const CLOSE_PAGE:usize=4096;
const DOCUMENT_LIMITS:JsonReadLimits=JsonReadLimits{maximum_bytes:1u64<<30,maximum_allocation_bytes:1usize<<30,maximum_depth:128,maximum_items:1u64<<30};
const PREVIEW:&[u8]=r#"{"en":"Importing files. You can cancel at any time.","de":"Dateien werden importiert. Abbrechen ist jederzeit möglich."}"#.as_bytes();
fn unsupported(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::UnsupportedOwner,message)}

/// 🧺️ The original file-command work; final package assembly remains a distinct next boundary.
pub struct FileWork{natural:bool,transaction:FileTransaction,source:StableSource<Files>,descriptor:DescriptorPreflight,archive:SourcePreflight,wire:WireSource,receiver:WireReceive<GltfDocument>,direct:DirectTransfer,direct_resources:DirectResources,buffer_rows:Option<BufferRows>,snapshot:SnapshotCandidate,buffer_uri:BufferUri,publication:SnapshotPublication}
impl Default for FileWork{fn default()->Self{Self{natural:false,transaction:Default::default(),source:Default::default(),descriptor:Default::default(),archive:Default::default(),wire:Default::default(),receiver:WireReceive::new(DOCUMENT_LIMITS),direct:Default::default(),direct_resources:Default::default(),buffer_rows:None,snapshot:Default::default(),buffer_uri:Default::default(),publication:Default::default()}}}
impl FileWork{
 pub(super) fn natural()->Self{Self{natural:true,..Self::default()}}
 pub(super) fn admit_natural(&mut self,files:&mut Option<Files>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.source.admit(files,cx)}
 pub(super) fn advance_natural(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{if self.assembled_snapshot().is_some(){return Ok(true)}self.prepare_package(cx)?;Ok(self.assembled_snapshot().is_some())}
 pub(super) fn natural_slot(&mut self,cx:&StepContext<'_>)->Option<&mut Option<GltfSnapshot>>{self.snapshot.publication_slot(cx)}
 pub(super) fn natural_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{self.demands(body)}
 pub(super) fn natural_close(&mut self,cx:&mut StepContext<'_>)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{self.close_step(cx)}
 pub(super) fn natural_empty(&self)->bool{self.empty()}
 /// 📄️ Borrows the settled typed document for the later resource-assembly work.
 pub fn document(&self)->Option<&GltfDocument>{self.receiver.output()}
 /// 📦️ Lends the settled original file only after the JSON receiver returned its wire.
 pub fn direct_file_mut(&mut self,cx:&StepContext<'_>)->Option<&mut Option<(String,Vec<u8>)>>{if cx.is_cancelled()||!self.source.owns(cx)||!self.receiver.wire_released()||self.receiver.output().is_none(){None}else{self.direct.file_mut()}}
 pub fn wire_kind(&self)->Option<WireKind>{self.wire.kind()}
 pub fn bin_range(&self)->Option<std::ops::Range<usize>>{self.wire.bin_range()}
 /// 🧭️ Returns the completed descriptor preflight without claiming package normalization.
 pub fn descriptor_result(&self)->Option<DescriptorResult>{self.descriptor.result()}
 /// 🪟️ Reborrows validated direct JSON and its optional original BIN range.
 pub fn wire<'a>(&'a self,cx:&mut StepContext<'_>)->Result<Option<WireView<'a>>,OriginalTurnFailure>{if !self.wire.ready(){return Ok(None)}let Some(files)=self.source.source(cx)? else{return Ok(None)};self.wire.view(files,cx)}
 /// 📦️ Reborrows the immutable original package for one assembly turn.
 pub fn files<'a>(&'a self,cx:&mut StepContext<'_>)->Result<Option<&'a Files>,OriginalTurnFailure>{self.source.source(cx)}
 /// 🧵️ Advances the frozen package to a typed document, stopping before resource assembly.
 fn prepare_package(&mut self,cx:&mut StepContext<'_>)->Result<ArtifactCommandWorkStep<App>,OriginalTurnFailure>{
  if self.publication.started(){return self.prepare_publication(cx)}
  if self.snapshot.started(){return self.prepare_snapshot(cx)}
  if self.receiver.output().is_some(){
   if !self.receiver.wire_released(){let fuel=cx.fuel_remaining();let ready=self.receiver.finish_wire(cx)?;return Ok(if ready||cx.fuel_remaining()<fuel{ArtifactCommandWorkStep::Progress{stage:"gltf-import-wire-retire",preview:PREVIEW}}else{ArtifactCommandWorkStep::Pending{stage:"gltf-import-wire-retire",preview:PREVIEW}})}
   if !self.direct.ready(){let proof=self.receiver.release_proof().ok_or_else(||ValueError::invariant("glTF wire release proof is absent"))?;let range=self.wire.json_range().ok_or_else(||ValueError::invariant("glTF JSON range is absent"))?;let fuel=cx.fuel_remaining();let ready=self.direct.step(&mut self.source,&proof,range,cx)?;return Ok(if ready||cx.fuel_remaining()<fuel{ArtifactCommandWorkStep::Progress{stage:"gltf-import-direct-transfer",preview:PREVIEW}}else{ArtifactCommandWorkStep::Pending{stage:"gltf-import-direct-transfer",preview:PREVIEW}})}
   if let Some(outcome)=self.direct_resources.result(){return self.bind_direct_buffers(outcome,cx)}
   return self.prepare_direct_resources(cx)
  }
  if !self.source.ready(){let fuel=cx.fuel_remaining();let retained=cx.retained_progress();let package=self.transaction.files_mut().ok_or_else(||ValueError::invariant("glTF final package is not settled"))?;let ready=self.source.admit(package,cx)?;return Ok(if ready||cx.fuel_remaining()!=fuel||cx.retained_progress()!=retained{ArtifactCommandWorkStep::Progress{stage:"gltf-import-source",preview:PREVIEW}}else{ArtifactCommandWorkStep::Pending{stage:"gltf-import-source",preview:PREVIEW}})}
  if self.archive.confirmed(){if !self.source.owns(cx){return Err(ValueError::invariant("glTF archive caller changed").into())}return Ok(ArtifactCommandWorkStep::Pending{stage:"gltf-import-archive-members",preview:PREVIEW})}
  let Some(files)=self.source.source(cx)? else{return Ok(ArtifactCommandWorkStep::Pending{stage:"gltf-import-source",preview:PREVIEW})};let before=self.descriptor.work_done();match if self.natural{DescriptorStep::Complete(DescriptorResult::Direct(0))}else{self.descriptor.step(files,cx)?}{
   DescriptorStep::Complete(DescriptorResult::Direct(ordinal))=>{let before=self.wire.work_done();let ready=self.wire.step(files,ordinal,cx)?;if !ready{return Ok(if self.wire.work_done()>before{ArtifactCommandWorkStep::Progress{stage:"gltf-import-wire",preview:PREVIEW}}else{ArtifactCommandWorkStep::Pending{stage:"gltf-import-wire",preview:PREVIEW}})}let Some(view)=self.wire.view(files,cx)? else{return Ok(ArtifactCommandWorkStep::Pending{stage:"gltf-import-json",preview:PREVIEW})};let fuel=cx.fuel_remaining();let ready=self.receiver.advance(view.json,cx)?;Ok(if ready{ArtifactCommandWorkStep::Progress{stage:"gltf-import-wire-retire",preview:PREVIEW}}else if cx.fuel_remaining()<fuel{ArtifactCommandWorkStep::Progress{stage:"gltf-import-json",preview:PREVIEW}}else{ArtifactCommandWorkStep::Pending{stage:"gltf-import-json",preview:PREVIEW}})},
   DescriptorStep::Complete(DescriptorResult::NeedsArchive(ordinal)) if files.len()==1&&ordinal==0=>self.prepare_archive(ordinal,cx),
   DescriptorStep::Complete(_)=>Ok(ArtifactCommandWorkStep::Pending{stage:"gltf-import-package",preview:PREVIEW}),
   DescriptorStep::File(_)=>Ok(ArtifactCommandWorkStep::Progress{stage:"gltf-import-preflight",preview:PREVIEW}),
   DescriptorStep::Pending=>Ok(if self.descriptor.work_done()>before{ArtifactCommandWorkStep::Progress{stage:"gltf-import-preflight",preview:PREVIEW}}else{ArtifactCommandWorkStep::Pending{stage:"gltf-import-preflight",preview:PREVIEW}}),
  }
 }
 fn prepare_archive(&mut self,ordinal:usize,cx:&mut StepContext<'_>)->Result<ArtifactCommandWorkStep<App>,OriginalTurnFailure>{
  let fuel=cx.fuel_remaining();let before=cx.retained_progress();
  if !self.archive.admitted(){self.archive.admit(&self.source,ordinal,0,0,cx)?;}else{self.archive.advance(&self.source,ordinal,cx)?;}
  let stage=if self.archive.confirmed(){"gltf-import-archive-members"}else{"gltf-import-archive-envelope"};
  Ok(if cx.fuel_remaining()<fuel||cx.retained_progress()!=before{ArtifactCommandWorkStep::Progress{stage,preview:PREVIEW}}else{ArtifactCommandWorkStep::Pending{stage,preview:PREVIEW}})
 }
 fn prepare_direct_resources(&mut self, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<App>, OriginalTurnFailure> {
    if !self.source.owns(cx) {
        return Err(ValueError::invariant("glTF original file resource caller changed").into());
    }
    let document = self.receiver.output().ok_or_else(|| ValueError::invariant("glTF original document is absent"))?;
    let range = self.wire.bin_range();
    let file = self.direct.file_mut().and_then(Option::as_mut)
        .ok_or_else(|| ValueError::invariant("glTF original direct file is absent"))?;
    let before = cx.fuel_remaining();
    self.direct_resources.advance_mode(document, range, &mut file.1, self.natural, cx)?;
    let stage = match self.direct_resources.result() {
        Some(DirectResourceOutcome::Package) => "gltf-import-resource-package",
        Some(_) => "gltf-import-resource-binding",
        None => "gltf-import-resources",
    };
    Ok(if cx.fuel_remaining() < before {
        ArtifactCommandWorkStep::Progress { stage, preview: PREVIEW }
    } else {
        ArtifactCommandWorkStep::Pending { stage, preview: PREVIEW }
    })
 }
 /// 📚️ Lends the resource rows only after the final document ordinal is settled.
 pub fn resolved_buffers(&self) -> Option<&[Vec<u8>]> {
    if self.buffer_uri.active_ordinal().is_some() { None } else { self.buffer_rows.as_ref().and_then(BufferRows::output) }
 }

 fn bind_direct_buffers(&mut self, outcome: DirectResourceOutcome, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<App>, OriginalTurnFailure> {
    let pending = |stage| Ok(ArtifactCommandWorkStep::Pending { stage, preview: PREVIEW });
    let progress = |stage| Ok(ArtifactCommandWorkStep::Progress { stage, preview: PREVIEW });
    if outcome == DirectResourceOutcome::Package {
        return pending("gltf-import-resource-package");
    }
    if !self.source.owns(cx) {
        return Err(ValueError::invariant("glTF original buffer caller changed").into());
    }
    if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 {
        return pending("gltf-import-resource-binding");
    }
    let document = self.receiver.output().ok_or_else(|| ValueError::invariant("glTF original document is absent"))?;
    if self.buffer_rows.is_none() {
        let demand = RetainedCloneProgress {
            copied_items: 1,
            copied_bytes: std::mem::size_of::<Option<BufferRows>>(),
            ..Default::default()
        };
        if cx.retained_grant().maximum_depth == 0 || !demand.fits(cx.retained_grant()) {
            return pending("gltf-import-resource-binding");
        }
        cx.consume_fuel(1);
        cx.consume_retained(demand)?;
        self.buffer_rows = Some(BufferRows::new(document.buffers.len(), self.direct_resources.remaining_bytes()));
        return progress("gltf-import-resource-binding");
    }
    let rows = self.buffer_rows.as_mut().expect("glTF original buffer directory is present");
    let before = cx.fuel_remaining();
    if !rows.prepare(cx)? {
        return if cx.fuel_remaining() < before {
            progress("gltf-import-resource-binding")
        } else {
            pending("gltf-import-resource-binding")
        };
    }
    let ordinal = rows.next_ordinal();
    if self.buffer_uri.active_ordinal().is_some_and(|active| Some(active) != ordinal) {
        let fuel = cx.fuel_remaining();
        let retired = self.buffer_uri.close(cx)?;
        if retired && self.buffer_uri.reset(cx)? {
            return progress("gltf-import-inline-buffer");
        }
        return if cx.fuel_remaining() < fuel {
            progress("gltf-import-inline-buffer")
        } else {
            pending("gltf-import-inline-buffer")
        };
    }
    let Some(ordinal) = ordinal else {
        return self.prepare_snapshot(cx);
    };
    let buffer = document.buffers.get(ordinal).ok_or_else(|| ValueError::invariant("glTF buffer ordinal is absent"))?;
    let mut empty = Vec::new();
    let bytes = match BufferSource::for_buffer(buffer, ordinal) {
        BufferSource::GlbBin if outcome == DirectResourceOutcome::Bin => {
            &mut self.direct.file_mut().and_then(Option::as_mut)
                .ok_or_else(|| ValueError::invariant("glTF compacted BIN is absent"))?.1
        }
        BufferSource::GlbBin | BufferSource::Missing => &mut empty,
        BufferSource::DataUri(_) => {
            let fuel = cx.fuel_remaining();
            if !self.buffer_uri.step(document, ordinal, rows.remaining_bytes(), cx)? {
                return if cx.fuel_remaining() < fuel {
                    progress("gltf-import-inline-buffer")
                } else {
                    pending("gltf-import-inline-buffer")
                };
            }
            self.buffer_uri.output_mut(cx)
                .ok_or_else(|| ValueError::invariant("glTF original inline resource output is absent"))?
        }
        BufferSource::External(_) if self.natural => &mut empty,
        BufferSource::External(_) => return pending("gltf-import-resource-package"),
    };
    if rows.append(ordinal, bytes, cx)? {
        progress("gltf-import-resource-binding")
    } else {
        pending("gltf-import-resource-binding")
    }
 }

 /// 📸️ Borrows the settled candidate without publishing it into the mounted document.
 pub fn assembled_snapshot(&self) -> Option<&GltfSnapshot> { self.snapshot.output() }

 fn prepare_snapshot(&mut self, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<App>, OriginalTurnFailure> {
    if let Some(snapshot) = self.snapshot.output() {
        if self.natural{return Ok(ArtifactCommandWorkStep::Pending { stage: "gltf-natural-ready", preview: PREVIEW })}
        return if snapshot.native_pack_source().is_some() {
            self.prepare_publication(cx)
        } else {
            Ok(ArtifactCommandWorkStep::Pending { stage: "gltf-import-publication", preview: PREVIEW })
        };
    }
    let form = match self.wire.kind() {
        Some(WireKind::Glb) => GltfSourceForm::Glb,
        Some(WireKind::Json) => GltfSourceForm::Json,
        None => return Err(ValueError::invariant("glTF original source form is absent").into()),
    };
    let document = self.receiver.released_slot(cx)
        .ok_or_else(|| ValueError::invariant("glTF released typed document slot is absent"))?;
    let buffers = self.buffer_rows.as_mut().and_then(|rows| rows.settled_slot(cx))
        .ok_or_else(|| ValueError::invariant("glTF settled buffer directory slot is absent"))?;
    let budget = cx.fuel_remaining();
    let ready = self.snapshot.advance(document, buffers, form, cx)?;
    let stage = if ready { "gltf-import-publication" } else { "gltf-import-snapshot" };
    Ok(if cx.fuel_remaining() < budget {
        ArtifactCommandWorkStep::Progress { stage, preview: PREVIEW }
    } else {
        ArtifactCommandWorkStep::Pending { stage, preview: PREVIEW }
    })
 }

 fn prepare_publication(&mut self, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<App>, OriginalTurnFailure> {
    let before = cx.fuel_remaining();
    let maximum = 4 * super::super::commands::import::MAXIMUM_FILE_BYTES;
    let ready = self.publication.advance(&mut self.snapshot, maximum, cx)?;
    let stage = if ready { "gltf-import-mounted-replacement" } else { "gltf-import-pack" };
    Ok(if cx.fuel_remaining() < before {
        ArtifactCommandWorkStep::Progress { stage, preview: PREVIEW }
    } else {
        ArtifactCommandWorkStep::Pending { stage, preview: PREVIEW }
    })
 }
 fn demands(&self,body:usize)->Result<RetirementDemand,ValueError>{if !self.publication.empty(){self.publication.close_demands(body)}else if !self.snapshot.empty(){self.snapshot.close_demands(body)}else if self.buffer_uri.needs_close(){self.buffer_uri.close_demands(body)}else if !self.receiver.terminal_is_empty(){self.receiver.close_demands(body)}else if let Some(rows)=self.buffer_rows.as_ref().filter(|rows|!rows.empty()){rows.close_demands(body)}else if !self.direct.empty(){self.direct.close_demands(body)}else if !self.archive.empty(){self.archive.close_demands()}else if !self.source.empty(){self.source.close_demands(body)}else{self.transaction.close_demands(body)}}
 fn empty(&self)->bool{self.publication.empty()&&self.snapshot.empty()&&!self.buffer_uri.needs_close()&&self.receiver.terminal_is_empty()&&self.buffer_rows.as_ref().is_none_or(BufferRows::empty)&&self.direct.empty()&&self.archive.empty()&&self.source.empty()&&self.transaction.empty()}
}
impl ArtifactCommandWork<App> for FileWork{
 fn tool_id(&self)->&'static str{"gltfImportFiles"}
 fn receive_original_command(&mut self,command:&mut GltfAnyEditCommand,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.transaction.receive(command,cx)}
 fn original_wire_demands(&self,_:&[u8],_:usize)->Result<Option<RetirementDemand>,ValueError>{Err(unsupported("glTF file work requires the original command"))}
 fn extent(&self,command:&GltfAnyEditCommand,_:&GltfSnapshot,_:&protocol::InteractionState,_:Option<&semio_plugin::app::ArtifactOwnedToolJobContext<App>>)->Option<usize>{matches!(command,GltfAnyEditCommand::Run{tool,..}if tool=="gltfImportFiles").then_some(1)}
 fn step(&mut self,_:&ArtifactCommandInputs<'_,App>,_:&mut StepContext<'_>)->Result<ArtifactCommandWorkStep<App>,OriginalTurnFailure>{Err(unsupported("glTF file work requires its mounted instance owner").into())}
 fn step_with_instance_owner(&mut self,input:&ArtifactCommandInputs<'_,App>,owner:Option<&ArtifactInstanceOperationOwnerHandle>,cx:&mut StepContext<'_>)->Result<ArtifactCommandWorkStep<App>,OriginalTurnFailure>{
  let owner=owner.ok_or_else(||unsupported("glTF file work requires its mounted instance owner"))?;let fuel=cx.fuel_remaining();let before=cx.retained_progress();match self.transaction.step(owner,input.command,cx)?{FileOutcome::Pending=>Ok(if cx.fuel_remaining()<fuel||cx.retained_progress()!=before{ArtifactCommandWorkStep::Progress{stage:"gltf-import-stage",preview:PREVIEW}}else{ArtifactCommandWorkStep::Pending{stage:"gltf-import-stage",preview:PREVIEW}}),FileOutcome::Staged=>Ok(ArtifactCommandWorkStep::Complete(Emit::default())),FileOutcome::ReadyForAssembly=>self.prepare_package(cx)}
 }
 fn step_with_publication(
    &mut self,
    input: &ArtifactCommandInputs<'_, App>,
    owner: Option<&ArtifactInstanceOperationOwnerHandle>,
    publication: Option<&mut ArtifactGenesisPublication<'_, App>>,
    cx: &mut StepContext<'_>,
 ) -> Result<ArtifactCommandWorkStep<App>, OriginalTurnFailure> {
    if !self.publication.ready() {
        return self.step_with_instance_owner(input, owner, cx);
    }
    if !self.source.owns(cx) {
        return Err(ValueError::invariant("glTF original snapshot replacement caller changed").into());
    }
    let publication = publication.ok_or_else(|| unsupported("glTF replacement requires a mounted document publication"))?;
    if self.publication.publish(publication, cx)? {
        Ok(ArtifactCommandWorkStep::CompleteGenesis)
    } else {
        Ok(ArtifactCommandWorkStep::Pending { stage: "gltf-import-mounted-replacement", preview: PREVIEW })
    }
 }
 fn publishes_checkpoints(&self)->bool{false}
 fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{let before=cx.retained_progress();let complete=if !self.publication.empty(){self.publication.close(cx)?;false}else if !self.snapshot.empty(){self.snapshot.close(cx)?;false}else if self.buffer_uri.needs_close(){self.buffer_uri.close(cx)?;false}else if !self.receiver.terminal_is_empty(){self.receiver.close(cx)?;false}else if let Some(rows)=self.buffer_rows.as_mut().filter(|rows|!rows.empty()){rows.close(cx)?;false}else if !self.direct.empty(){self.direct.close(cx)?;false}else if !self.archive.empty(){let Some(DescriptorResult::NeedsArchive(ordinal))=self.descriptor.result()else{return Err(ValueError::invariant("glTF archive descriptor is absent").into())};self.archive.close(&self.source,ordinal,cx)?;false}else if !self.source.empty(){self.source.close(cx)?;false}else{self.transaction.close(cx)?};let after=cx.retained_progress();let progress=RetainedCloneProgress{copied_items:after.copied_items.saturating_sub(before.copied_items),copied_bytes:after.copied_bytes.saturating_sub(before.copied_bytes),retained_capacity_bytes:after.retained_capacity_bytes.saturating_sub(before.retained_capacity_bytes),released_bytes:after.released_bytes.saturating_sub(before.released_bytes)};Ok(if complete{InteractiveJobCloseStep::Complete{progress}}else{InteractiveJobCloseStep::Pending{progress}})}
 fn next_close_copy_byte_demand(&self)->Result<usize,ValueError>{Ok(self.demands(CLOSE_PAGE)?.copy_bytes)}
 fn next_close_capacity_byte_demand(&self,body:usize)->Result<usize,ValueError>{Ok(self.demands(body)?.capacity_bytes)}
 fn next_close_release_byte_demand(&self)->Result<usize,ValueError>{Ok(self.demands(CLOSE_PAGE)?.release_bytes)}
 fn next_close_depth_demand(&self)->Result<usize,ValueError>{Ok(self.demands(CLOSE_PAGE)?.depth)}
 fn terminal_is_empty(&self)->bool{self.empty()}
 fn terminal_frame_release_bytes(&self)->Option<usize>{self.empty().then_some(std::mem::size_of::<Self>())}
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
