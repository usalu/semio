//! 📜️ Receives the typed glTF metadata using the original document's funded JSON decoder.
use super::stl_source::{HeaderProgress, MountedGlbMetadata, MountedStlPages};
use semio_framework_job::{close_original_effect_step, OriginalTurnFailure, StepContext};
use semio_framework_job_native_decode::OriginalNativeDecodePolicy;
use semio_framework_pack_json::JsonReadLimits;
use semio_framework_pack_json_output_receiving::{OriginalJsonOutputClose, OriginalJsonOutputFailure, OriginalJsonOutputOutcome, OriginalJsonOutputReceiving, OriginalJsonOutputSource};
use semio_framework_value::{retirement::controlled::ControlledRetirement, RetainedCloneProgress, RetirementDemand, ValueError};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfDocument;
use semio_s_plugin_puzzle_assembly::{glb_ranges::MAXIMUM_GLB_METADATA_BYTES, glb_triangles::scene::GlbSceneLayout, MAXIMUM_PART_BYTES};

const METADATA_STEP_WORK: u64 = semio_plugin::app::ArtifactOutputChunks::CHUNK_BYTES as u64;

fn invalid(message: &'static str) -> ValueError { ValueError::invariant(message) }

fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }

/// 🧳️ Keeps metadata, the typed result and all decoder phases on the original document operation.
pub struct MountedGlbSceneDecode {
    metadata: MountedGlbMetadata,
    decoder: OriginalJsonOutputSource<GltfDocument>,
    document: Option<GltfDocument>,
    retiring: Option<ControlledRetirement<GltfDocument>>,
}

impl MountedGlbSceneDecode {
    /// 📏️ Quotes the inline owner move that starts typed metadata decoding.
    pub fn begin_demand() -> RetirementDemand { fixed(size_of::<Option<Self>>() + size_of::<Option<MountedGlbMetadata>>()) }

    /// 🎟️ Starts from an original metadata receipt under the calling Source.
    pub fn begin_original(metadata: &mut Option<MountedGlbMetadata>, slot: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if let Some(owner) = slot {
            owner.metadata.json_bytes(cx)?;
            return Ok(true);
        }
        let source = metadata.as_ref().ok_or_else(|| invalid("stl-metadata-decoder-source-missing"))?;
        source.json_bytes(cx)?;
        let demand = Self::begin_demand();
        if cx.should_yield() || cx.is_cancelled() || cx.retained_grant().maximum_items == 0 || !cx.retained_work_can_enter(demand) { return Ok(false); }
        let policy = OriginalNativeDecodePolicy { maximum_owned_bytes: MAXIMUM_PART_BYTES };
        let maximum = MAXIMUM_GLB_METADATA_BYTES;
        let limits = JsonReadLimits {
            maximum_bytes: maximum as u64,
            maximum_allocation_bytes: MAXIMUM_PART_BYTES,
            maximum_depth: maximum,
            maximum_items: maximum as u64,
        };
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
        cx.consume_fuel(1);
        let source = metadata.take().ok_or_else(|| invalid("stl-metadata-decoder-source-missing"))?;
        *slot = Some(Self { metadata: source, decoder: OriginalJsonOutputSource::new(policy, limits), document: None, retiring: None });
        Ok(true)
    }

    /// 📐️ Quotes incoming bytes, typed conversion or return to the original owner.
    pub fn demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.document.is_some() {
            if !self.decoder.terminal_is_empty() { return self.decoder.close_demands(body); }
            return self.metadata.retire_json_demand(body);
        }
        let Some(input) = self.metadata.json_bytes_for_demand() else { return self.metadata.demand(body); };
        if let Some(receiver) = self.decoder.receiver() {
            return if self.decoder.ready() { receiver.take_demand() } else { receiver.demands(input, body, METADATA_STEP_WORK) };
        }
        Ok(OriginalJsonOutputReceiving::<GltfDocument>::constructor_demand())
    }

    fn observe(&mut self, outcome: Option<OriginalJsonOutputOutcome>) -> Result<(), OriginalTurnFailure> {
        let Some(outcome) = outcome else { return Ok(()); };
        if let Some(ticket) = outcome.receiving_refusal {
            return Err(self.decoder.take_receiving_refusal(ticket));
        }
        match outcome.value {
            Ok(_) => Ok(()),
            Err(OriginalJsonOutputFailure::Refused(error)) => Err(error.into()),
            Err(OriginalJsonOutputFailure::Stored(_)) => Err(invalid("stl-glb-metadata-refused").into()),
        }
    }

    fn close_decoder(&mut self, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        match self.decoder.close_step(cx)? {
            OriginalJsonOutputClose::Source(_) | OriginalJsonOutputClose::Producer(None) => {}
            OriginalJsonOutputClose::Producer(Some(outcome)) => {
                if let Some(ticket) = outcome.receiving_refusal {
                    return Err(self.decoder.take_receiving_refusal(ticket));
                }
                outcome.value?;
            }
        }
        Ok(())
    }

    /// 📥️ Drives the receipt and native decoder before retiring the borrowed JSON bytes.
    pub fn advance(&mut self, cx: &mut StepContext<'_>) -> Result<HeaderProgress, OriginalTurnFailure> {
        if self.document.is_some() {
            if !self.decoder.terminal_is_empty() {
                self.close_decoder(cx)?;
                return Ok(HeaderProgress::Running);
            }
            return Ok(if self.metadata.retire_json(cx)? { HeaderProgress::Ready } else { HeaderProgress::Running });
        }
        let Some(input) = self.metadata.json_bytes(cx)? else {
            return self.metadata.advance(cx);
        };
        let outcome = if self.decoder.ready() {
            self.decoder.take_step(&mut self.document, cx)?
        } else {
            self.decoder.receive_step(input, cx)?
        };
        self.observe(outcome)?;
        Ok(HeaderProgress::Running)
    }

    /// ♻️ Whether both the original read and the native decoder have retired.
    pub fn terminal_is_empty(&self) -> bool {
        self.decoder.terminal_is_empty() && self.metadata.terminal_is_empty() && self.document.is_none() && self.retiring.is_none()
    }

    /// 📍️ The metadata and BIN layout discovered before decoding.
    pub fn layout(&self) -> GlbSceneLayout { self.metadata.layout() }

    /// 🫳️ Lends the unique typed output slot after the borrowed receipt has retired.
    pub fn document_slot(&mut self, cx: &StepContext<'_>) -> Result<&mut Option<GltfDocument>, ValueError> {
        if !self.decoder.terminal_is_empty() || self.metadata.json_bytes(cx)?.is_some() {
            return Err(invalid("stl-glb-decoder-still-holds-metadata"));
        }
        Ok(&mut self.document)
    }

    /// 📦️ Continues with the same authenticated file after the scene has taken the typed document.
    pub fn into_bin(self) -> Result<MountedStlPages, Self> {
        if self.document.is_some() || self.retiring.is_some() || !self.decoder.terminal_is_empty() {
            return Err(self);
        }
        let Self { metadata, decoder, document, retiring } = self;
        metadata.into_bin().map_err(|metadata| Self { metadata, decoder, document, retiring })
    }

    /// 📏️ Quotes the next cleanup without releasing the borrowed metadata early.
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.decoder.terminal_is_empty() { return self.decoder.close_demands(body); }
        if let Some(owner) = &self.retiring {
            return if owner.terminal_is_empty() { Ok(fixed(size_of::<Option<ControlledRetirement<GltfDocument>>>())) } else { owner.next_demand(body) };
        }
        if self.document.is_some() { return Ok(Self::retire_document_demand()); }
        self.metadata.close_demand(body)
    }

    fn retire_document_demand() -> RetirementDemand {
        fixed(size_of::<Option<GltfDocument>>() + size_of::<Option<ControlledRetirement<GltfDocument>>>())
    }

    /// 🛑️ Closes the decoder, typed owner and authenticated range access in that order.
    pub fn close(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.decoder.terminal_is_empty() {
            self.close_decoder(cx)?;
            return Ok(false);
        }
        let demand = self.close_demand(cx.retained_grant().maximum_copy_bytes)?;
        if cx.retirement_should_yield() || cx.retained_grant().maximum_items == 0 || !cx.retained_work_can_enter(demand) { return Ok(false); }
        if let Some(owner) = self.retiring.as_mut().filter(|owner| !owner.terminal_is_empty()) {
            let body = cx.retained_grant().maximum_copy_bytes;
            close_original_effect_step(cx, demand, |effect| owner.step(body, effect))?;
        } else if self.retiring.is_some() || self.document.is_some() {
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
            cx.consume_fuel(1);
            self.retiring = self.document.take().map(ControlledRetirement::retain);
        } else {
            return self.metadata.close(cx);
        }
        Ok(false)
    }
}
