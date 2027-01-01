//! 🪟️ Prepares one original document GLB for bounded STL assembly.
use super::stl_metadata::MountedGlbSceneDecode;
use super::stl_source::{HeaderProgress, MountedGlbHeaders, MountedGlbMetadata, MountedStlPages};
use semio_framework_job::{close_original_effect_step, OriginalTurnFailure, StepContext};
use semio_framework_value::{retirement::controlled::ControlledRetirement, RetainedCloneProgress, RetirementDemand, ValueError};
use semio_plugin::app::DocumentOriginalReadAuthority;
use semio_s_plugin_puzzle_assembly::glb_triangles::scene::{prepare::{GlbScenePreparation, PreparationStep}, GlbTriangleScene};

fn invalid(message: &'static str) -> ValueError { ValueError::invariant(message) }

fn fixed<T>() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<Option<T>>(), depth: 1, ..Default::default() } }

fn admits(cx: &StepContext<'_>, demand: RetirementDemand) -> bool {
    cx.retained_grant().maximum_items != 0 && cx.retained_work_can_enter(demand)
}

fn paid(cx: &mut StepContext<'_>, demand: RetirementDemand) -> Result<(), OriginalTurnFailure> {
    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
    cx.consume_fuel(1);
    Ok(())
}

/// 🧩️ The prepared geometry and still-authorized BIN source of one document asset.
pub struct PreparedStlGeometry { pub scene: GlbTriangleScene, pub pages: MountedStlPages }

/// 🛂️ Connects header admission, the typed native JSON receiver, and funded scene preparation.
pub struct StlGeometryPreparation {
    headers: Option<MountedGlbHeaders>,
    metadata: Option<MountedGlbMetadata>,
    decoder: Option<MountedGlbSceneDecode>,
    preparing: Option<GlbScenePreparation>,
    decoder_ready: bool,
    preparation_ready: bool,
    scene: Option<GlbTriangleScene>,
    retiring_scene: Option<ControlledRetirement<GlbTriangleScene>>,
}

impl StlGeometryPreparation {
    fn bookkeeping() -> usize {
        size_of::<Option<Self>>() - size_of::<Option<MountedGlbHeaders>>()
    }

    /// 📏️ Quotes the enclosing frame and an original GLB header scope.
    pub fn begin_demand() -> Result<RetirementDemand, ValueError> {
        MountedGlbHeaders::begin_in_frame_demand(Self::bookkeeping())
    }

    /// 🎟️ Starts one asset on the command's exact mounted document Source.
    pub fn begin(authority: &DocumentOriginalReadAuthority, url: &str, cx: &mut StepContext<'_>) -> Result<Option<Self>, OriginalTurnFailure> {
        Ok(MountedGlbHeaders::begin_in_frame(authority, url, cx, Self::bookkeeping())?.map(|headers| Self {
            headers: Some(headers), metadata: None, decoder: None, preparing: None, decoder_ready: false,
            preparation_ready: false, scene: None, retiring_scene: None,
        }))
    }

    fn header_move_demand() -> RetirementDemand {
        RetirementDemand {
            copy_bytes: size_of::<Option<MountedGlbHeaders>>() + size_of::<Option<MountedGlbMetadata>>(),
            depth: 1, ..Default::default()
        }
    }

    /// 📏️ Quotes the exact next bounded owner and work frontier.
    pub fn demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(preparing) = &self.preparing {
            if self.scene.is_some() {
                return if preparing.terminal_is_empty() { Ok(fixed::<GlbScenePreparation>()) } else { preparing.close_demand(body) };
            }
            return if self.preparation_ready { Ok(GlbScenePreparation::take_demand()) } else { preparing.next_demand() };
        }
        if let Some(decoder) = &self.decoder {
            if self.scene.is_some() { return Ok(Self::take_demand()); }
            return if self.decoder_ready { Ok(GlbScenePreparation::birth_demand()) } else { decoder.demand(body) };
        }
        if self.metadata.is_some() { return Ok(MountedGlbSceneDecode::begin_demand()); }
        let headers = self.headers.as_ref().ok_or_else(|| invalid("stl-geometry-source-missing"))?;
        if headers.ready() { Ok(Self::header_move_demand()) } else { headers.demand(body) }
    }

    /// 📥️ Advances one original receipt, typed decode or scene preparation turn.
    pub fn advance(&mut self, cx: &mut StepContext<'_>) -> Result<HeaderProgress, OriginalTurnFailure> {
        if let Some(preparing) = self.preparing.as_mut() {
            if self.scene.is_some() {
                if !preparing.terminal_is_empty() {
                    preparing.close_step(cx)?;
                } else {
                    let demand = fixed::<GlbScenePreparation>();
                    if !cx.retirement_should_yield() && admits(cx, demand) {
                        paid(cx, demand)?;
                        self.preparing = None;
                    }
                }
            } else if self.preparation_ready {
                self.scene = preparing.take_scene(cx)?;
            } else if matches!(preparing.advance(cx)?, PreparationStep::Ready) {
                self.preparation_ready = true;
            }
        } else if let Some(decoder) = self.decoder.as_mut() {
            if self.scene.is_some() { return Ok(HeaderProgress::Ready); }
            if self.decoder_ready {
                let bin = decoder.layout().bin;
                GlbScenePreparation::begin_original(decoder.document_slot(cx)?, bin, &mut self.preparing, cx)?;
            } else {
                match decoder.advance(cx)? {
                    HeaderProgress::Ready => self.decoder_ready = true,
                    HeaderProgress::Parked => return Ok(HeaderProgress::Parked),
                    HeaderProgress::Unsupported => return Err(invalid("stl-metadata-format-changed").into()),
                    HeaderProgress::Running => {}
                }
            }
        } else if self.metadata.is_some() {
            MountedGlbSceneDecode::begin_original(&mut self.metadata, &mut self.decoder, cx)?;
        } else {
            let headers = self.headers.as_mut().ok_or_else(|| invalid("stl-geometry-source-missing"))?;
            if !headers.ready() { return headers.advance(cx).map(|step| if step == HeaderProgress::Ready { HeaderProgress::Running } else { step }); }
            let demand = Self::header_move_demand();
            if cx.should_yield() || cx.is_cancelled() || !admits(cx, demand) { return Ok(HeaderProgress::Running); }
            paid(cx, demand)?;
            let headers = self.headers.take().ok_or_else(|| invalid("stl-geometry-source-missing"))?;
            match MountedGlbMetadata::from_headers(headers) {
                Ok(metadata) => self.metadata = Some(metadata),
                Err(headers) => {
                    self.headers = Some(headers);
                    return Err(invalid("stl-geometry-header-handoff-refused").into());
                }
            }
        }
        Ok(HeaderProgress::Running)
    }

    /// 📏️ Quotes transferring the prepared scene and the same original document range session.
    pub fn take_demand() -> RetirementDemand {
        RetirementDemand {
            copy_bytes: size_of::<Option<PreparedStlGeometry>>() + size_of::<Option<MountedGlbSceneDecode>>() + size_of::<Option<GlbTriangleScene>>(),
            depth: 1, ..Default::default()
        }
    }

    /// 📦️ Hands off both prepared metadata and authoritative BIN pages.
    pub fn take(&mut self, cx: &mut StepContext<'_>) -> Result<Option<PreparedStlGeometry>, OriginalTurnFailure> {
        if self.preparing.is_some() || self.scene.is_none() { return Ok(None); }
        let demand = Self::take_demand();
        if cx.should_yield() || cx.is_cancelled() || !admits(cx, demand) { return Ok(None); }
        paid(cx, demand)?;
        let decoder = self.decoder.take().ok_or_else(|| invalid("stl-geometry-decoder-missing"))?;
        match decoder.into_bin() {
            Ok(pages) => Ok(Some(PreparedStlGeometry { pages, scene: self.scene.take().ok_or_else(|| invalid("stl-geometry-scene-missing"))? })),
            Err(decoder) => {
                self.decoder = Some(decoder);
                Err(invalid("stl-geometry-bin-handoff-refused").into())
            }
        }
    }

    /// 📏️ Quotes cancellation or owner retirement without discarding partial decoder state.
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(preparing) = self.preparing.as_ref().filter(|owner| !owner.terminal_is_empty()) { return preparing.close_demand(body); }
        if let Some(decoder) = self.decoder.as_ref().filter(|owner| !owner.terminal_is_empty()) { return decoder.close_demand(body); }
        if let Some(metadata) = self.metadata.as_ref().filter(|owner| !owner.terminal_is_empty()) { return metadata.close_demand(body); }
        if let Some(headers) = self.headers.as_ref().filter(|owner| !owner.terminal_is_empty()) { return headers.close_demand(body); }
        if let Some(scene) = self.retiring_scene.as_ref().filter(|owner| !owner.terminal_is_empty()) { return scene.next_demand(body); }
        if self.scene.is_some() { return Ok(Self::take_demand()); }
        Ok(RetirementDemand::default())
    }

    /// ♻️ Partial geometry and every authenticated source have retired.
    pub fn terminal_is_empty(&self) -> bool {
        self.headers.as_ref().is_none_or(MountedGlbHeaders::terminal_is_empty)
            && self.metadata.as_ref().is_none_or(MountedGlbMetadata::terminal_is_empty)
            && self.decoder.as_ref().is_none_or(MountedGlbSceneDecode::terminal_is_empty)
            && self.preparing.as_ref().is_none_or(GlbScenePreparation::terminal_is_empty)
            && self.scene.is_none() && self.retiring_scene.as_ref().is_none_or(ControlledRetirement::terminal_is_empty)
    }

    /// 🛑️ Cancels the actual Source-owned stages in dependency order.
    pub fn close(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if let Some(preparing) = self.preparing.as_mut().filter(|owner| !owner.terminal_is_empty()) {
            preparing.close_step(cx)?;
            return Ok(false);
        }
        if let Some(decoder) = self.decoder.as_mut().filter(|owner| !owner.terminal_is_empty()) {
            decoder.close(cx)?;
            return Ok(false);
        }
        if let Some(metadata) = self.metadata.as_mut().filter(|owner| !owner.terminal_is_empty()) {
            metadata.close(cx)?;
            return Ok(false);
        }
        if let Some(headers) = self.headers.as_mut().filter(|owner| !owner.terminal_is_empty()) {
            headers.close(cx)?;
            return Ok(false);
        }
        if let Some(scene) = self.retiring_scene.as_mut().filter(|owner| !owner.terminal_is_empty()) {
            let body = cx.retained_grant().maximum_copy_bytes;
            let demand = scene.next_demand(body)?;
            if !cx.retirement_should_yield() && admits(cx, demand) {
                close_original_effect_step(cx, demand, |effect| scene.step(body, effect))?;
            }
            return Ok(false);
        }
        if self.scene.is_some() {
            let demand = Self::take_demand();
            if !cx.retirement_should_yield() && admits(cx, demand) {
                paid(cx, demand)?;
                self.retiring_scene = self.scene.take().map(ControlledRetirement::retain);
            }
            return Ok(false);
        }
        Ok(true)
    }
}
