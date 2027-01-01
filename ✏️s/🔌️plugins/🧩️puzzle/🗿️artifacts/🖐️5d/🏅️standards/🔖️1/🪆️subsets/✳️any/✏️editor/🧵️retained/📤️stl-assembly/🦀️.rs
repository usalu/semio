//! 🏗️ Coordinates the authenticated piece readers and the retained STL sink.
use super::stl_output_sink::{SinkStep, StlByteProducer, StlOutputSink};
use super::stl_source::{BinProgress, MountedStlPages};
use semio_framework_job::{close_original_effect_step, InteractiveJobCloseStep, OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_framework_value::{retirement::controlled::ControlledRetirement, RetainedCloneProgress, RetirementDemand, ValueError};
use semio_plugin::app::ArtifactOutputChunks;
use semio_s_plugin_puzzle_assembly::glb_stl_pump::StreamingStlPump;
use semio_s_plugin_puzzle_assembly::glb_triangles::scene::{OwnedSceneTriangles, SceneTriangleStep};

#[path = "🧩️piece.rs"]
pub mod piece;


fn invalid(message: &'static str) -> ValueError { ValueError::invariant(message) }

fn fixed(copy_bytes: usize) -> RetirementDemand {
    RetirementDemand { copy_bytes, depth: 1, ..Default::default() }
}

fn admits(cx: &StepContext<'_>, demand: RetirementDemand) -> bool {
    cx.retained_grant().maximum_items != 0 && cx.retained_work_can_enter(demand)
}

fn paid(cx: &mut StepContext<'_>, demand: RetirementDemand) -> Result<(), OriginalTurnFailure> {
    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
    cx.consume_fuel(1);
    Ok(())
}

struct GatedPump {
    pump: StreamingStlPump,
    source_complete: bool,
}

impl StlByteProducer for GatedPump {
    fn total_bytes(&self) -> u64 { self.pump.total_bytes() }
    fn has_output(&self) -> bool { self.pump.has_output() }
    fn is_complete(&self) -> bool { self.source_complete && self.pump.finish().is_ok() }
    fn drain(&mut self, output: &mut [u8]) -> usize { self.pump.drain(output) }
}

/// 🧩️ One posed and preflighted assembly piece with its original document read custody.
pub struct PreparedStlPiece {
    triangles: ControlledRetirement<OwnedSceneTriangles>,
    pages: MountedStlPages,
    exhausted: bool,
}

impl PreparedStlPiece {
    /// 📦️ Moves a funded traversal and authenticated page reader into a piece slot.
    pub fn new(triangles: OwnedSceneTriangles, pages: MountedStlPages) -> Self {
        Self { triangles: ControlledRetirement::retain(triangles), pages, exhausted: false }
    }

    fn demand(&self, pump: &StreamingStlPump, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.exhausted {
            return self.close_demand(body);
        }
        if pump.next_range().is_some() { return self.pages.demand(pump, body); }
        let mut demand = OwnedSceneTriangles::advance_demand();
        demand.copy_bytes += size_of::<StreamingStlPump>() + size_of::<bool>();
        Ok(demand)
    }

    fn advance(&mut self, pump: &mut StreamingStlPump, cx: &mut StepContext<'_>) -> Result<AssemblyStep, OriginalTurnFailure> {
        if self.exhausted {
            self.close(cx)?;
            return Ok(AssemblyStep::Progress);
        }
        self.pages.validate_source(cx)?;
        if pump.next_range().is_some() {
            return Ok(match self.pages.advance(pump, cx)? {
                BinProgress::Parked => AssemblyStep::Parked,
                BinProgress::Running | BinProgress::OutputReady => AssemblyStep::Progress,
                BinProgress::NeedPrimitive => return Err(invalid("stl-stream-input-lost-active-primitive").into()),
            });
        }
        let demand = self.demand(pump, cx.retained_grant().maximum_copy_bytes)?;
        if cx.is_cancelled() || cx.should_yield() || !admits(cx, demand) {
            return Ok(AssemblyStep::Progress);
        }
        paid(cx, demand)?;
        let triangles = self.triangles.original_mut().ok_or_else(|| invalid("stl-stream-traversal-retired"))?;
        match triangles.advance().map_err(invalid)? {
            SceneTriangleStep::Progress => {}
            SceneTriangleStep::Primitive(cursor) => pump.begin_primitive(cursor).map_err(invalid)?,
            SceneTriangleStep::Complete => self.exhausted = true,
        }
        Ok(AssemblyStep::Progress)
    }

    pub(super) fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.pages.terminal_is_empty() { return self.pages.close_demand(body); }
        if !self.triangles.terminal_is_empty() { return self.triangles.next_demand(body); }
        Ok(RetirementDemand::default())
    }

    pub(super) fn close(&mut self, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if !self.pages.terminal_is_empty() {
            self.pages.close(cx)?;
        } else if !self.triangles.terminal_is_empty() {
            let body = cx.retained_grant().maximum_copy_bytes;
            let demand = self.triangles.next_demand(body)?;
            if !cx.retirement_should_yield() && admits(cx, demand) {
                close_original_effect_step(cx, demand, |effect| self.triangles.step(body, effect))?;
            }
        }
        Ok(())
    }

    pub(super) fn terminal_is_empty(&self) -> bool { self.pages.terminal_is_empty() && self.triangles.terminal_is_empty() }
}

/// 🚦️ Reports a piece boundary, an exact host wait, or a sealed artifact.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssemblyStep { NeedPiece, Progress, Parked, PieceFinished, Ready }

/// 🛠️ Streams multiple preflighted pieces into one exact binary STL.
pub struct StlAssemblyDriver {
    binding: OriginalSourceBinding,
    producer: GatedPump,
    limit: usize,
    sink: Option<StlOutputSink>,
    piece: Option<PreparedStlPiece>,
}

impl StlAssemblyDriver {
    /// 📏️ Quotes the inline driver frame and its original Source binding.
    pub fn begin_demand() -> RetirementDemand { fixed(size_of::<Option<Self>>()) }

    /// 🎟️ Starts from the assembly's exact checked face count and output ceiling.
    pub fn begin_original(faces: u32, limit: usize, slot: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if let Some(driver) = slot {
            driver.validate(cx)?;
            if driver.limit != limit || driver.producer.total_bytes() != 84 + 50 * u64::from(faces) {
                return Err(invalid("stl-stream-birth-changed").into());
            }
            return Ok(true);
        }
        let demand = Self::begin_demand();
        if cx.should_yield() || cx.is_cancelled() || !admits(cx, demand) { return Ok(false); }
        let pump = StreamingStlPump::new(faces, 1000.0).map_err(invalid)?;
        if pump.total_bytes() > limit as u64 { return Err(invalid("stl-stream-output-exceeds-budget").into()); }
        paid(cx, demand)?;
        *slot = Some(Self {
            binding: OriginalSourceBinding::borrow(cx),
            producer: GatedPump { pump, source_complete: false },
            limit, sink: None, piece: None,
        });
        Ok(true)
    }

    fn validate(&self, cx: &StepContext<'_>) -> Result<(), ValueError> {
        if !self.binding.matches(cx) { return Err(invalid("stl-stream-original-source-changed")); }
        Ok(())
    }

    /// 📏️ Quotes moving the next preflighted piece into the current slot.
    pub fn piece_demand() -> RetirementDemand { fixed(2 * size_of::<Option<PreparedStlPiece>>()) }

    /// 📨️ Admits one piece in the original assembly order.
    pub fn admit_piece(&mut self, piece: &mut Option<PreparedStlPiece>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if self.piece.is_some() || self.producer.source_complete {
            return Err(invalid("stl-stream-piece-out-of-order").into());
        }
        let source = piece.as_ref().ok_or_else(|| invalid("stl-stream-piece-missing"))?;
        source.pages.validate_source(cx)?;
        let demand = Self::piece_demand();
        if cx.should_yield() || cx.is_cancelled() || !admits(cx, demand) { return Ok(false); }
        paid(cx, demand)?;
        self.piece = piece.take();
        Ok(true)
    }

    /// 📏️ Quotes the final input witness after all planned pieces have retired.
    pub fn finish_input_demand() -> RetirementDemand { fixed(size_of::<bool>()) }

    /// 🧾️ Closes the input lane only when the exact declared triangle count has arrived.
    pub fn finish_input(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if self.producer.source_complete { return Ok(true); }
        if self.piece.is_some() { return Err(invalid("stl-stream-piece-still-active").into()); }
        self.producer.pump.finish().map_err(invalid)?;
        let demand = Self::finish_input_demand();
        if cx.should_yield() || cx.is_cancelled() || !admits(cx, demand) { return Ok(false); }
        paid(cx, demand)?;
        self.producer.source_complete = true;
        Ok(true)
    }

    /// 🔎️ Whether the next useful action is to supply another planned piece or the end witness.
    pub fn needs_piece(&self) -> Result<bool, ValueError> {
        if self.piece.is_some() || self.producer.source_complete { return Ok(false); }
        match &self.sink {
            Some(sink) => sink.needs_input(&self.producer),
            None => Ok(false),
        }
    }

    /// 📐️ Quotes the next input, output or piece-retirement step.
    pub fn demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        let Some(sink) = self.sink.as_ref() else { return Ok(StlOutputSink::birth_demand()); };
        if !sink.needs_input(&self.producer)? { return sink.next_demand(&self.producer); }
        let Some(piece) = &self.piece else { return Ok(RetirementDemand::default()); };
        if piece.terminal_is_empty() { return Ok(Self::piece_demand()); }
        piece.demand(&self.producer.pump, body)
    }

    /// ⏩️ Advances one original input or output action.
    pub fn advance(&mut self, cx: &mut StepContext<'_>) -> Result<AssemblyStep, OriginalTurnFailure> {
        self.validate(cx)?;
        if self.sink.is_none() {
            StlOutputSink::begin_original(self.producer.total_bytes(), self.limit, &mut self.sink, cx)?;
            return Ok(AssemblyStep::Progress);
        }
        let sink = self.sink.as_mut().ok_or_else(|| invalid("stl-stream-sink-missing"))?;
        if !sink.needs_input(&self.producer)? {
            return Ok(match sink.advance(&mut self.producer, cx)? {
                SinkStep::Ready => AssemblyStep::Ready,
                SinkStep::Progress | SinkStep::Pending => AssemblyStep::Progress,
                SinkStep::NeedInput => return Err(invalid("stl-stream-sink-action-changed").into()),
            });
        }
        let Some(piece) = self.piece.as_mut() else { return Ok(AssemblyStep::NeedPiece); };
        if piece.terminal_is_empty() {
            let demand = Self::piece_demand();
            if cx.should_yield() || !admits(cx, demand) { return Ok(AssemblyStep::Progress); }
            paid(cx, demand)?;
            self.piece = None;
            return Ok(AssemblyStep::PieceFinished);
        }
        piece.advance(&mut self.producer.pump, cx)
    }

    /// 📦️ Transfers the one sealed artifact without copying its payload.
    pub fn take(&mut self, cx: &mut StepContext<'_>) -> Result<Option<ArtifactOutputChunks>, OriginalTurnFailure> {
        self.validate(cx)?;
        if !self.producer.source_complete { return Err(invalid("stl-stream-input-still-active").into()); }
        self.sink.as_mut().ok_or_else(|| invalid("stl-stream-sink-missing"))?.take(cx)
    }

    /// 📏️ Quotes the next cancellation or retirement of a piece or a funded output owner.
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(piece) = &self.piece {
            if piece.terminal_is_empty() { return Ok(Self::piece_demand()); }
            return piece.close_demand(body);
        }
        if let Some(sink) = &self.sink {
            if sink.terminal_is_empty() { return Ok(fixed(size_of::<Option<StlOutputSink>>())); }
            return sink.close_demand(body);
        }
        Ok(RetirementDemand::default())
    }

    /// 🧹️ Retires the active piece and its partial output using the same operation Source.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        self.validate(cx)?;
        let before = cx.retained_progress();
        if let Some(piece) = self.piece.as_mut() {
            if !piece.terminal_is_empty() {
                piece.close(cx)?;
            } else {
                let demand = Self::piece_demand();
                if !cx.retirement_should_yield() && admits(cx, demand) {
                    paid(cx, demand)?;
                    self.piece = None;
                }
            }
        } else if let Some(sink) = self.sink.as_mut() {
            if !sink.terminal_is_empty() {
                sink.close_step(cx)?;
            } else {
                let demand = fixed(size_of::<Option<StlOutputSink>>());
                if !cx.retirement_should_yield() && admits(cx, demand) {
                    paid(cx, demand)?;
                    self.sink = None;
                }
            }
        }
        let after = cx.retained_progress();
        let progress = RetainedCloneProgress {
            copied_items: after.copied_items - before.copied_items,
            copied_bytes: after.copied_bytes - before.copied_bytes,
            retained_capacity_bytes: after.retained_capacity_bytes - before.retained_capacity_bytes,
            released_bytes: after.released_bytes - before.released_bytes,
        };
        Ok(if self.terminal_is_empty() { InteractiveJobCloseStep::Complete { progress } } else { InteractiveJobCloseStep::Pending { progress } })
    }

    /// ♻️ The producer owns no remaining piece, receipt or output queue.
    pub fn terminal_is_empty(&self) -> bool { self.piece.is_none() && self.sink.is_none() }
}
