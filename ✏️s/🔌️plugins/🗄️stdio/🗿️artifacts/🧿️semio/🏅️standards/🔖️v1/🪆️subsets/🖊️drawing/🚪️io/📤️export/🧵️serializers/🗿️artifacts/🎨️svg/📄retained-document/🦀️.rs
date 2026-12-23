//! 📄 Incremental retained SVG document construction and XML emission.

use std::{marker::PhantomPinned, pin::Pin};
use semio_framework_value::{ErasedSnapshotRetirement, OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, paged::PagedUtf8AppendCursor, retained_clone::RetainedCloneClose};
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawCanvas, PathSegment, SemioPoint2};
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioRgba;
use semio_s_artifact_stdio_xml::schema::snapshot::retained::{RetainedXmlAttribute, RetainedXmlDocument, RetainedXmlNode, RetainedXmlNodeKind, RetainedXmlText};
use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::XmlWriteCursor;
use super::SvgPagedPath;
const INPUT_WORK: u64 = 32;

/// 🖊️ A stroke-only drawing style with normalized RGBA and a finite nonnegative width.
#[derive(Clone, Copy)]
pub struct RetainedSvgStroke<'a> { pub color: &'a SemioRgba, pub width: f64 }

/// 📐 One actual canvas, layer identity, translation, optional stroke and path from the owning drawing producer.
pub struct RetainedSvgInput<'a> { pub canvas: &'a DrawCanvas, pub layer_id: &'a str, pub group_translation: &'a SemioPoint2, pub stroke: Option<RetainedSvgStroke<'a>>, pub segments: &'a [PathSegment] }

#[derive(Clone, Copy)]
enum NumberKind { Transform, ViewBox, Width, Height, StrokeColor, StrokeWidth, StrokeOpacity }
#[derive(Clone, Copy, PartialEq, Eq)]
enum AttributeKind { Path, Fill, Stroke, StrokeWidth, StrokeOpacity, Id, Transform, ViewBox, Width, Height, Xmlns }
struct NumberBuffer { bytes: [u8; 720], length: usize }
impl Default for NumberBuffer { fn default() -> Self { Self { bytes: [0; 720], length: 0 } } }
impl NumberBuffer {
    fn format(&mut self, canvas: &DrawCanvas, translation: &SemioPoint2, stroke: Option<RetainedSvgStroke<'_>>, kind: NumberKind) -> Result<(), std::fmt::Error> {
        use std::fmt::Write;
        self.length = 0;
        match kind {
            NumberKind::Transform => semio_s_artifact_stdio_svg::standards::v1_1::subsets::base::io::text::snapshot::attributes::write_transform_op(self, &semio_s_artifact_stdio_svg::schema::snapshot::TransformOp::Matrix { a: 1.0, b: 0.0, c: 0.0, d: 1.0, e: translation.x, f: translation.y }),
            NumberKind::ViewBox => write!(self, "0 0 {} {}", canvas.width, canvas.height), NumberKind::Width => write!(self, "{}", canvas.width), NumberKind::Height => write!(self, "{}", canvas.height),
            NumberKind::StrokeColor => super::v1_1::write_draw_color(self, stroke.ok_or(std::fmt::Error)?.color),
            NumberKind::StrokeWidth => write!(self, "{}", stroke.ok_or(std::fmt::Error)?.width),
            NumberKind::StrokeOpacity => write!(self, "{}", stroke.ok_or(std::fmt::Error)?.color.a),
        }
    }
    fn source(&self) -> &str { std::str::from_utf8(&self.bytes[..self.length]).expect("format writes UTF-8") }
}
impl std::fmt::Write for NumberBuffer {
    fn write_str(&mut self, text: &str) -> std::fmt::Result {
        let end = self.length.checked_add(text.len()).ok_or(std::fmt::Error)?;
        self.bytes.get_mut(self.length..end).ok_or(std::fmt::Error)?.copy_from_slice(text.as_bytes());
        self.length = end;
        Ok(())
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { Bind, LayerCheck, AttributeBirth, NameWrite, NameBeginClose, NameClose, NameReset, ValueFormat, ValueWrite, ValueBeginClose, ValueClose, ValueReset, SegmentCheck, SegmentStart, SegmentWrite, AttributeDonate, NodeBirth, NodeNameWrite, NodeNameBeginClose, NodeNameClose, NodeNameReset, NodeDonate, Root, Emit, Done }

#[derive(Clone, Copy, PartialEq, Eq)]
struct InputIdentity { layer: (usize, usize), segments: (usize, usize), canvas: (u64, u64), translation: (u64, u64), stroke: Option<(u32, u32, u32, u32, u64)> }

/// 🧵️ Owns one pinned XML document, its partial rows and the canonical bounded writer.
pub struct RetainedSvgWriter {
    phase: Phase, identity: Option<InputIdentity>, layer_offset: usize, attribute_index: usize, node_index: usize, segment_index: usize, value_part: u8,
    document: Option<RetainedXmlDocument>, attribute: Option<RetainedXmlAttribute>, node: Option<RetainedXmlNode>,
    append: PagedUtf8AppendCursor, path: SvgPagedPath, number: NumberBuffer, xml: XmlWriteCursor,
    retirement: RetainedCloneClose, closing: bool, _pin: PhantomPinned,
}

impl RetainedSvgWriter {
    /// 🌱️ Starts an empty, allocation-free owner; pin it before the first turn and keep the input revision immutable until close.
    pub fn new() -> Self {
        Self { phase: Phase::Bind, identity: None, layer_offset: 0, attribute_index: 0, node_index: 0, segment_index: 0, value_part: 0, document: Some(RetainedXmlDocument::default()), attribute: None, node: None, append: PagedUtf8AppendCursor::default(), path: SvgPagedPath::default(), number: NumberBuffer::default(), xml: XmlWriteCursor::new(), retirement: RetainedCloneClose::default(), closing: false, _pin: PhantomPinned }
    }
    /// ✅️ Whether canonical bytes have all been emitted.
    pub fn is_done(&self) -> bool { self.phase == Phase::Done }
    /// 🪹️ Whether every owned row, reader and document allocation has retired.
    pub fn terminal_is_empty(&self) -> bool { self.document.is_none() && self.attribute.is_none() && self.node.is_none() && self.append_idle() && self.path.terminal_is_empty() && self.xml.terminal_is_empty() && self.retirement.is_empty() }

    fn input_identity(input: &RetainedSvgInput<'_>) -> InputIdentity {
        InputIdentity { layer: (input.layer_id.as_ptr() as usize, input.layer_id.len()), segments: (input.segments.as_ptr() as usize, input.segments.len()), canvas: (input.canvas.width.to_bits(), input.canvas.height.to_bits()), translation: (input.group_translation.x.to_bits(), input.group_translation.y.to_bits()), stroke: input.stroke.map(|stroke| (stroke.color.r.to_bits(), stroke.color.g.to_bits(), stroke.color.b.to_bits(), stroke.color.a.to_bits(), stroke.width.to_bits())) }
    }
    fn validate(&self, input: &RetainedSvgInput<'_>) -> Result<(), ValueError> {
        if self.closing { return Err(ValueError::invariant("retained SVG writer is closing")); }
        if !input.canvas.width.is_finite() || !input.canvas.height.is_finite() || !input.group_translation.x.is_finite() || !input.group_translation.y.is_finite() || input.canvas.width <= 0.0 || input.canvas.height <= 0.0 || input.canvas.background.is_some() || input.segments.is_empty() { return Err(ValueError::invariant("retained SVG input is outside the unstyled single-path scope")); }
        if input.stroke.is_some_and(|stroke| !stroke.width.is_finite() || stroke.width < 0.0 || [stroke.color.r, stroke.color.g, stroke.color.b, stroke.color.a].into_iter().any(|channel| !channel.is_finite() || !(0.0..=1.0).contains(&channel))) { return Err(ValueError::invariant("SVG stroke requires finite normalized RGBA and nonnegative width")); }
        if self.identity.is_some_and(|identity| identity != Self::input_identity(input)) { return Err(ValueError::invariant("retained SVG input revision changed")); }
        Ok(())
    }
    fn translated(input: &RetainedSvgInput<'_>) -> bool { input.group_translation.x != 0.0 || input.group_translation.y != 0.0 }
    fn stroke_attributes(input: &RetainedSvgInput<'_>) -> usize { input.stroke.map_or(0, |stroke| 3 + usize::from(stroke.color.a < 1.0)) }
    fn attribute_kind(&self, input: &RetainedSvgInput<'_>) -> Option<AttributeKind> {
        let stroke = Self::stroke_attributes(input);
        let translated = usize::from(Self::translated(input));
        match self.attribute_index {
            0 => Some(AttributeKind::Path), 1 if stroke != 0 => Some(AttributeKind::Fill), 2 if stroke != 0 => Some(AttributeKind::Stroke), 3 if stroke != 0 => Some(AttributeKind::StrokeWidth), 4 if stroke == 4 => Some(AttributeKind::StrokeOpacity),
            index if index == 1 + stroke => Some(AttributeKind::Id), index if translated != 0 && index == 2 + stroke => Some(AttributeKind::Transform),
            index if index == 2 + stroke + translated => Some(AttributeKind::ViewBox), index if index == 3 + stroke + translated => Some(AttributeKind::Width),
            index if index == 4 + stroke + translated => Some(AttributeKind::Height), index if index == 5 + stroke + translated => Some(AttributeKind::Xmlns), _ => None,
        }
    }
    fn attribute_name(&self, input: &RetainedSvgInput<'_>) -> &'static str { match self.attribute_kind(input) { Some(AttributeKind::Path) => "d", Some(AttributeKind::Fill) => "fill", Some(AttributeKind::Stroke) => "stroke", Some(AttributeKind::StrokeWidth) => "stroke-width", Some(AttributeKind::StrokeOpacity) => "stroke-opacity", Some(AttributeKind::Id) => "id", Some(AttributeKind::Transform) => "transform", Some(AttributeKind::ViewBox) => "viewBox", Some(AttributeKind::Width) => "width", Some(AttributeKind::Height) => "height", Some(AttributeKind::Xmlns) => "xmlns", None => "" } }
    fn node_name(&self) -> &'static str { match self.node_index { 0 => "path", 1 => "g", 2 => "svg", _ => "" } }
    fn value<'a>(&'a self, input: &'a RetainedSvgInput<'_>) -> &'a str {
        match self.attribute_kind(input) { Some(AttributeKind::Fill) => "none", Some(AttributeKind::Id) if self.value_part == 0 => "layer-", Some(AttributeKind::Id) => input.layer_id, Some(AttributeKind::Stroke | AttributeKind::StrokeWidth | AttributeKind::StrokeOpacity | AttributeKind::Transform | AttributeKind::ViewBox | AttributeKind::Width | AttributeKind::Height) => self.number.source(), Some(AttributeKind::Xmlns) => "http://www.w3.org/2000/svg", _ => "" }
    }
    fn attribute_text(&self, name: bool) -> Result<&RetainedXmlText, ValueError> { let attribute = self.attribute.as_ref().ok_or_else(|| ValueError::invariant("SVG attribute disappeared"))?; Ok(if name { &attribute.name } else { &attribute.value }) }
    fn node_text(&self) -> Result<&RetainedXmlText, ValueError> { match &self.node.as_ref().ok_or_else(|| ValueError::invariant("SVG node disappeared"))?.value { RetainedXmlNodeKind::Element { name, .. } => Ok(name), _ => Err(ValueError::invariant("SVG node changed")) } }
    fn append_idle(&self) -> bool { self.append.source.is_none() && !self.append.close_started() }

    /// 📏️ Quotes the next bounded construction or emission turn.
    pub fn next_demand(self: Pin<&Self>, input: &RetainedSvgInput<'_>, body: usize) -> Result<(RetirementDemand, u64), ValueError> {
        let this = self.get_ref();
        if body == 0 { return Err(ValueError::invariant("SVG construction body must be nonzero")); }
        if this.phase == Phase::Done { return Ok((RetirementDemand::default(), 0)); }
        this.validate(input)?;
        let header = |bytes| (RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }, 1);
        let (demand, work) = match this.phase {
            Phase::Bind => header(std::mem::size_of::<Option<InputIdentity>>() + std::mem::size_of::<Phase>()),
            Phase::LayerCheck => (RetirementDemand { copy_bytes: std::mem::size_of::<usize>() + std::mem::size_of::<Phase>(), depth: 1, ..Default::default() }, 2),
            Phase::AttributeBirth if this.attribute_kind(input).is_some() => header(std::mem::size_of::<Option<RetainedXmlAttribute>>() + std::mem::size_of::<Phase>()),
            Phase::AttributeBirth => header(std::mem::size_of::<Phase>()),
            Phase::NameWrite | Phase::ValueWrite | Phase::NodeNameWrite if this.append.complete => header(std::mem::size_of::<Phase>()),
            Phase::NameWrite => (this.append.next_advance_demand(this.attribute_name(input), this.attribute_text(true)?, body)?, this.append.next_advance_work_demand(this.attribute_name(input), this.attribute_text(true)?)?),
            Phase::ValueWrite => (this.append.next_advance_demand(this.value(input), this.attribute_text(false)?, body)?, this.append.next_advance_work_demand(this.value(input), this.attribute_text(false)?)?),
            Phase::NodeNameWrite => (this.append.next_advance_demand(this.node_name(), this.node_text()?, body)?, this.append.next_advance_work_demand(this.node_name(), this.node_text()?)?),
            Phase::NameBeginClose | Phase::ValueBeginClose | Phase::NodeNameBeginClose => header(std::mem::size_of::<bool>() + std::mem::size_of::<Phase>()),
            Phase::NameClose | Phase::ValueClose | Phase::NodeNameClose if this.append.terminal_is_empty() => header(std::mem::size_of::<Phase>()),
            Phase::NameClose | Phase::ValueClose | Phase::NodeNameClose => (ErasedSnapshotRetirement::next_demand(&this.append, body)?, this.append.next_computational_work(body)?),
            Phase::NameReset | Phase::ValueReset | Phase::NodeNameReset => header(std::mem::size_of::<PagedUtf8AppendCursor>() + std::mem::size_of::<Phase>() + std::mem::size_of::<u8>()),
            Phase::ValueFormat if matches!(this.attribute_kind(input), Some(AttributeKind::Stroke | AttributeKind::StrokeWidth | AttributeKind::StrokeOpacity | AttributeKind::Transform | AttributeKind::ViewBox | AttributeKind::Width | AttributeKind::Height)) => (RetirementDemand { copy_bytes: 720 + std::mem::size_of::<usize>() + std::mem::size_of::<Phase>(), depth: 1, ..Default::default() }, 7),
            Phase::ValueFormat => header(std::mem::size_of::<Phase>()),
            Phase::SegmentCheck => (RetirementDemand { copy_bytes: std::mem::size_of::<Phase>(), depth: 1, ..Default::default() }, 8),
            Phase::SegmentStart if this.path.terminal_is_empty() && this.segment_index < input.segments.len() => (this.path.next_demand(this.attribute_text(false)?, body)?, this.path.next_work_demand(this.attribute_text(false)?, body)?),
            Phase::SegmentStart => header(std::mem::size_of::<Phase>()),
            Phase::SegmentWrite if !this.path.terminal_is_empty() => (this.path.next_demand(this.attribute_text(false)?, body)?, this.path.next_work_demand(this.attribute_text(false)?, body)?),
            Phase::SegmentWrite => header(std::mem::size_of::<usize>() + std::mem::size_of::<Phase>()),
            Phase::AttributeDonate if this.attribute.is_some() => this.document.as_ref().ok_or_else(|| ValueError::invariant("SVG document disappeared"))?.attribute_append_demand()?,
            Phase::AttributeDonate => header(std::mem::size_of::<usize>() + std::mem::size_of::<Phase>()),
            Phase::NodeBirth if this.node_index < 3 => header(std::mem::size_of::<Option<RetainedXmlNode>>() + std::mem::size_of::<Phase>()),
            Phase::NodeBirth => header(std::mem::size_of::<Phase>()),
            Phase::NodeDonate if this.node.is_some() => this.document.as_ref().ok_or_else(|| ValueError::invariant("SVG document disappeared"))?.node_append_demand()?,
            Phase::NodeDonate => header(std::mem::size_of::<usize>() + std::mem::size_of::<Phase>()),
            Phase::Root if this.document.as_ref().is_some_and(|document| document.root.is_some()) => header(std::mem::size_of::<Phase>()),
            Phase::Root => (RetirementDemand { copy_bytes: std::mem::size_of::<Option<usize>>(), depth: 1, ..Default::default() }, 1),
            Phase::Emit if !this.xml.is_done() => this.xml.next_demand(this.document.as_ref().ok_or_else(|| ValueError::invariant("SVG document disappeared"))?)?,
            Phase::Emit => header(std::mem::size_of::<Phase>()),
            Phase::Done => (RetirementDemand::default(), 0),
            _ => header(std::mem::size_of::<Phase>()),
        };
        Ok((demand, work.checked_add(INPUT_WORK).ok_or_else(|| ValueError::invariant("SVG construction Work overflow"))?))
    }

    /// 🎟️ Advances one original funded step; the output page may be empty between construction steps.
    pub fn advance(self: Pin<&mut Self>, input: &RetainedSvgInput<'_>, output: &mut Vec<u8>, maximum_output_bytes: usize, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        let this = unsafe { self.get_unchecked_mut() };
        let before = effect.performed_work();
        let result = (|| -> Result<Option<OriginalRetirementPoll>, ValueError> {
            if this.phase == Phase::Done { return Ok(Some(complete(RetainedCloneStep::Complete(Default::default()), 0))); }
            let (demand, work) = unsafe { Pin::new_unchecked(&*this) }.next_demand(input, body)?;
            if effect.grant().maximum_items == 0 || !effect.funds(demand, work)? { return Ok(Some(complete(RetainedCloneStep::Progress(Default::default()), 0))); }
            if !effect.performed(INPUT_WORK)? { return Err(ValueError::invariant("SVG input validation exceeded Work")); }
            if this.phase == Phase::LayerCheck {
                let mut offset = this.layer_offset;
                let mut count = 0usize;
                let limit = body.max(1);
                while offset < input.layer_id.len() && count < limit && effect.remaining_work_units()? > 1 {
                    if !effect.performed(1)? { return Err(ValueError::invariant("SVG layer validation exceeded Work")); }
                    let ch = input.layer_id[offset..].chars().next().ok_or_else(|| ValueError::invariant("SVG layer text changed"))?;
                    if !xml_character(ch) { return Err(ValueError::invariant("SVG layer id contains an invalid XML character")); }
                    offset += ch.len_utf8();
                    count += 1;
                }
                if !effect.performed(1)? { return Err(ValueError::invariant("SVG layer validation state exceeded Work")); }
                this.layer_offset = offset;
                let finished = offset == input.layer_id.len();
                if finished { this.phase = Phase::AttributeBirth; }
                let copied_bytes = std::mem::size_of::<usize>() + if finished { std::mem::size_of::<Phase>() } else { 0 };
                return Ok(Some(complete(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes, ..Default::default() }), effect.performed_work() - before)));
            }
            match this.phase {
                Phase::NameWrite | Phase::ValueWrite | Phase::NodeNameWrite if !this.append.complete => {
                    let source = match this.phase { Phase::NameWrite => this.attribute_name(input), Phase::NodeNameWrite => this.node_name(), _ => match this.attribute_kind(input) { Some(AttributeKind::Fill) => "none", Some(AttributeKind::Id) if this.value_part == 0 => "layer-", Some(AttributeKind::Id) => input.layer_id, Some(AttributeKind::Stroke | AttributeKind::StrokeWidth | AttributeKind::StrokeOpacity | AttributeKind::Transform | AttributeKind::ViewBox | AttributeKind::Width | AttributeKind::Height) => this.number.source(), Some(AttributeKind::Xmlns) => "http://www.w3.org/2000/svg", _ => "" } };
                    let destination = match this.phase {
                        Phase::NameWrite => &mut this.attribute.as_mut().ok_or_else(|| ValueError::invariant("SVG attribute disappeared"))?.name,
                        Phase::ValueWrite => &mut this.attribute.as_mut().ok_or_else(|| ValueError::invariant("SVG attribute disappeared"))?.value,
                        _ => match &mut this.node.as_mut().ok_or_else(|| ValueError::invariant("SVG node disappeared"))?.value { RetainedXmlNodeKind::Element { name, .. } => name, _ => return Err(ValueError::invariant("SVG node changed")) },
                    };
                    let turn = this.append.advance_funded(source, destination, body, effect);
                    return Ok(Some(RetainedWorkPoll::Complete(RetainedWorkOutcome { work: turn.work, result: turn.result.map(|step| RetainedCloneStep::Progress(step.progress())).map_err(Into::into) })));
                }
                Phase::NameClose | Phase::ValueClose | Phase::NodeNameClose if !this.append.terminal_is_empty() => return Ok(Some(this.append.close_step(body, effect).map(|step| RetainedCloneStep::Progress(step.progress())))),
                Phase::SegmentStart if this.path.terminal_is_empty() && this.segment_index < input.segments.len() => {
                    let attribute = this.attribute.as_mut().ok_or_else(|| ValueError::invariant("SVG attribute disappeared"))?;
                    return Ok(Some(this.path.advance(&input.segments[this.segment_index], this.segment_index != 0, &mut attribute.value, body, effect).map(|step| RetainedCloneStep::Progress(step.progress()))));
                }
                Phase::SegmentWrite if !this.path.terminal_is_empty() => {
                    let attribute = this.attribute.as_mut().ok_or_else(|| ValueError::invariant("SVG attribute disappeared"))?;
                    return Ok(Some(this.path.advance(&input.segments[this.segment_index], this.segment_index != 0, &mut attribute.value, body, effect).map(|step| RetainedCloneStep::Progress(step.progress()))));
                }
                Phase::AttributeDonate if this.attribute.is_some() => {
                    let turn = this.document.as_mut().ok_or_else(|| ValueError::invariant("SVG document disappeared"))?.append_attribute_original(&mut this.attribute, effect);
                    return Ok(Some(RetainedWorkPoll::Complete(RetainedWorkOutcome { work: turn.work, result: turn.result.map(|step| RetainedCloneStep::Progress(step.progress())).map_err(Into::into) })));
                }
                Phase::NodeDonate if this.node.is_some() => {
                    let turn = this.document.as_mut().ok_or_else(|| ValueError::invariant("SVG document disappeared"))?.append_node_original(&mut this.node, effect);
                    return Ok(Some(RetainedWorkPoll::Complete(RetainedWorkOutcome { work: turn.work, result: turn.result.map(|step| RetainedCloneStep::Progress(step.progress())).map_err(Into::into) })));
                }
                Phase::Root if this.document.as_ref().is_some_and(|document| document.root.is_none()) => {
                    let turn = this.document.as_mut().unwrap().select_root_original(2, effect);
                    return Ok(Some(RetainedWorkPoll::Complete(RetainedWorkOutcome { work: turn.work, result: turn.result.map(|step| RetainedCloneStep::Progress(step.progress())).map_err(Into::into) })));
                }
                Phase::Emit if !this.xml.is_done() => {
                    let turn = this.xml.advance_vec(this.document.as_ref().ok_or_else(|| ValueError::invariant("SVG document disappeared"))?, output, maximum_output_bytes, effect)?;
                    return Ok(Some(complete(RetainedCloneStep::Progress(turn.map_or(Default::default(), |turn| turn.progress)), effect.performed_work() - before)));
                }
                _ => {}
            }
            if !effect.performed(work - INPUT_WORK)? { return Err(ValueError::invariant("SVG construction Work was refused")); }
            let copied = match this.phase {
                Phase::ValueFormat if matches!(this.attribute_kind(input), Some(AttributeKind::Stroke | AttributeKind::StrokeWidth | AttributeKind::StrokeOpacity | AttributeKind::Transform | AttributeKind::ViewBox | AttributeKind::Width | AttributeKind::Height)) => {
                    let kind = match this.attribute_kind(input) { Some(AttributeKind::Stroke) => NumberKind::StrokeColor, Some(AttributeKind::StrokeWidth) => NumberKind::StrokeWidth, Some(AttributeKind::StrokeOpacity) => NumberKind::StrokeOpacity, Some(AttributeKind::Transform) => NumberKind::Transform, Some(AttributeKind::ViewBox) => NumberKind::ViewBox, Some(AttributeKind::Width) => NumberKind::Width, _ => NumberKind::Height };
                    this.number.format(input.canvas, input.group_translation, input.stroke, kind).map_err(|_| ValueError::invariant("SVG numeric metadata exceeded its bounded buffer").with_retained_progress(RetainedCloneProgress { copied_items: 1, copied_bytes: this.number.length + std::mem::size_of::<usize>(), ..Default::default() }))?;
                    this.number.length + std::mem::size_of::<usize>() + std::mem::size_of::<Phase>()
                }
                Phase::NameReset | Phase::NodeNameReset => std::mem::size_of::<PagedUtf8AppendCursor>() + std::mem::size_of::<Phase>(),
                _ => demand.copy_bytes,
            };
            this.phase = match this.phase {
                Phase::Bind => { this.identity = Some(Self::input_identity(input)); Phase::LayerCheck },
                Phase::LayerCheck => unreachable!(),
                Phase::AttributeBirth if this.attribute_kind(input).is_some() => { this.attribute = Some(RetainedXmlAttribute { name: RetainedXmlText::default(), value: RetainedXmlText::default() }); Phase::NameWrite },
                Phase::AttributeBirth => Phase::NodeBirth,
                Phase::NameWrite => Phase::NameBeginClose,
                Phase::NameBeginClose => { this.append.begin_close(); Phase::NameClose },
                Phase::NameClose => Phase::NameReset,
                Phase::NameReset => { this.append = PagedUtf8AppendCursor::default(); Phase::ValueFormat },
                Phase::ValueFormat if this.attribute_kind(input) == Some(AttributeKind::Path) => Phase::SegmentCheck,
                Phase::ValueFormat => Phase::ValueWrite,
                Phase::ValueWrite => Phase::ValueBeginClose,
                Phase::ValueBeginClose => { this.append.begin_close(); Phase::ValueClose },
                Phase::ValueClose => Phase::ValueReset,
                Phase::ValueReset => { this.append = PagedUtf8AppendCursor::default(); if this.attribute_kind(input) == Some(AttributeKind::Id) && this.value_part == 0 { this.value_part = 1; Phase::ValueWrite } else { this.value_part = 0; Phase::AttributeDonate } },
                Phase::SegmentCheck => { if !finite_segment(&input.segments[this.segment_index]) { return Err(ValueError::invariant("SVG path contains a non-finite or invalid segment")); } Phase::SegmentStart },
                Phase::SegmentStart if !this.path.terminal_is_empty() => Phase::SegmentWrite,
                Phase::SegmentStart => Phase::AttributeDonate,
                Phase::SegmentWrite => { this.segment_index += 1; if this.segment_index < input.segments.len() { Phase::SegmentCheck } else { Phase::AttributeDonate } },
                Phase::AttributeDonate => { this.attribute_index += 1; Phase::AttributeBirth },
                Phase::NodeBirth if this.node_index < 3 => {
                    let translated = usize::from(Self::translated(input));
                    let stroke = Self::stroke_attributes(input);
                    let (first_attribute, attribute_count, first_child) = match this.node_index { 0 => (0, 1 + stroke, None), 1 => (1 + stroke, 1 + translated, Some(0)), _ => (2 + stroke + translated, 4, Some(1)) };
                    this.node = Some(RetainedXmlNode { next_sibling: None, value: RetainedXmlNodeKind::Element { name: RetainedXmlText::default(), first_attribute, attribute_count, first_child } });
                    Phase::NodeNameWrite
                }
                Phase::NodeBirth => Phase::Root,
                Phase::NodeNameWrite => Phase::NodeNameBeginClose,
                Phase::NodeNameBeginClose => { this.append.begin_close(); Phase::NodeNameClose },
                Phase::NodeNameClose => Phase::NodeNameReset,
                Phase::NodeNameReset => { this.append = PagedUtf8AppendCursor::default(); Phase::NodeDonate },
                Phase::NodeDonate => { this.node_index += 1; Phase::NodeBirth },
                Phase::Root => Phase::Emit,
                Phase::Emit => Phase::Done,
                Phase::Done => Phase::Done,
            };
            Ok(Some(complete(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: usize::from(copied != 0), copied_bytes: copied, ..Default::default() }), effect.performed_work() - before)))
        })();
        match result { Ok(Some(turn)) => with_work(turn, effect.performed_work() - before), Ok(None) => complete(RetainedCloneStep::Progress(Default::default()), effect.performed_work() - before), Err(error) => RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(error.into()), work: effect.performed_work() - before }) }
    }

    /// 📏️ Quotes the next cancellation or completion retirement action.
    pub fn close_demand(self: Pin<&Self>, body: usize) -> Result<(RetirementDemand, u64), ValueError> {
        let this = self.get_ref();
        if body == 0 { return Err(ValueError::invariant("SVG retirement body must be nonzero")); }
        if this.closing && this.terminal_is_empty() { return Ok((RetirementDemand::default(), 0)); }
        let (demand, work) = this.close_core_demand(body)?;
        Ok((demand, work.checked_add(16).ok_or_else(|| ValueError::invariant("SVG close Work overflow"))?))
    }

    fn close_core_demand(&self, body: usize) -> Result<(RetirementDemand, u64), ValueError> {
        let this = self;
        let header = |bytes| (RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }, 1);
        if !this.closing { return Ok(header(std::mem::size_of::<bool>())); }
        if !this.xml.terminal_is_empty() { return this.xml.close_demand(); }
        if !this.append_idle() {
            if !this.append.close_started() { return Ok(header(std::mem::size_of::<bool>())); }
            if !this.append.terminal_is_empty() { return Ok((ErasedSnapshotRetirement::next_demand(&this.append, body)?, this.append.next_computational_work(body)?)); }
            return Ok(header(std::mem::size_of::<PagedUtf8AppendCursor>()));
        }
        if !this.path.terminal_is_empty() { return Ok((this.path.close_demand(body)?, this.path.close_work_demand(body)?)); }
        if !this.retirement.is_empty() { return Ok((this.retirement.demands(body)?, this.retirement.next_owner_work::<RetainedXmlDocument>(false, &None, body)?)); }
        if this.attribute.is_some() { return Ok((this.retirement.next_owner_demands::<RetainedXmlAttribute>(true, &None, body)?, this.retirement.next_owner_work::<RetainedXmlAttribute>(true, &None, body)?)); }
        if this.node.is_some() { return Ok((this.retirement.next_owner_demands::<RetainedXmlNode>(true, &None, body)?, this.retirement.next_owner_work::<RetainedXmlNode>(true, &None, body)?)); }
        if this.document.is_some() { return Ok((this.retirement.next_owner_demands::<RetainedXmlDocument>(true, &None, body)?, this.retirement.next_owner_work::<RetainedXmlDocument>(true, &None, body)?)); }
        Ok((RetirementDemand::default(), 0))
    }

    /// ♻️ Retires the pinned readers, pending rows and original XML document on every exit.
    pub fn close_step(self: Pin<&mut Self>, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        let this = unsafe { self.get_unchecked_mut() };
        let before = effect.performed_work();
        let result = (|| -> Result<Option<OriginalRetirementPoll>, ValueError> {
            let (demand, work) = unsafe { Pin::new_unchecked(&*this) }.close_demand(body)?;
            if this.terminal_is_empty() && this.closing { return Ok(Some(complete(RetainedCloneStep::Complete(Default::default()), 0))); }
            if effect.grant().maximum_items == 0 || !effect.funds(demand, work)? { return Ok(Some(complete(RetainedCloneStep::Progress(Default::default()), 0))); }
            if !effect.performed(16)? { return Err(ValueError::invariant("SVG close dispatch exceeded Work")); }
            if !this.closing {
                if !effect.performed(1)? { return Err(ValueError::invariant("SVG close state exceeded Work")); }
                this.closing = true;
                return Ok(Some(complete(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }), effect.performed_work() - before)));
            }
            if !this.xml.terminal_is_empty() {
                let progress = this.xml.close_step(effect)?;
                return Ok(Some(complete(RetainedCloneStep::Progress(progress.unwrap_or_default()), effect.performed_work() - before)));
            }
            if !this.append_idle() {
                if !this.append.close_started() {
                    if !effect.performed(1)? { return Err(ValueError::invariant("SVG text close state exceeded Work")); }
                    this.append.begin_close();
                    return Ok(Some(complete(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }), effect.performed_work() - before)));
                }
                if !this.append.terminal_is_empty() { return Ok(Some(this.append.close_step(body, effect).map(|step| RetainedCloneStep::Progress(step.progress())))); }
                if !effect.performed(1)? { return Err(ValueError::invariant("SVG text reset exceeded Work")); }
                this.append = PagedUtf8AppendCursor::default();
                return Ok(Some(complete(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }), effect.performed_work() - before)));
            }
            if !this.path.terminal_is_empty() { return Ok(Some(this.path.close_step(body, effect).map(|step| RetainedCloneStep::Progress(step.progress())))); }
            if !this.retirement.is_empty() { return Ok(Some(this.retirement.step_granted(body, effect).map(|step| RetainedCloneStep::Progress(step.progress())))); }
            let turn = if this.attribute.is_some() { this.retirement.begin_granted(&mut this.attribute, effect) } else if this.node.is_some() { this.retirement.begin_granted(&mut this.node, effect) } else { this.retirement.begin_granted(&mut this.document, effect) };
            Ok(Some(RetainedWorkPoll::Complete(RetainedWorkOutcome { work: turn.work, result: turn.result.map(|step| RetainedCloneStep::Progress(step.unwrap_or(RetainedCloneStep::Progress(Default::default())).progress())).map_err(Into::into) })))
        })();
        match result { Ok(Some(turn)) => with_work(turn, effect.performed_work() - before), Ok(None) => complete(RetainedCloneStep::Progress(Default::default()), effect.performed_work() - before), Err(error) => RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(error.into()), work: effect.performed_work() - before }) }
    }
}

fn complete(step: RetainedCloneStep, work: u128) -> OriginalRetirementPoll { RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Ok(step), work }) }
fn with_work(turn: OriginalRetirementPoll, work: u128) -> OriginalRetirementPoll { match turn { RetainedWorkPoll::Pending { .. } => RetainedWorkPoll::Pending { work }, RetainedWorkPoll::Complete(mut outcome) => { outcome.work = work; RetainedWorkPoll::Complete(outcome) } } }
fn xml_character(ch: char) -> bool { matches!(ch as u32, 9 | 10 | 13 | 0x20..=0xd7ff | 0xe000..=0xfffd | 0x10000..=0x10ffff) }

fn finite_segment(segment: &PathSegment) -> bool {
    let point = |point: &SemioPoint2| point.x.is_finite() && point.y.is_finite();
    match segment {
        PathSegment::MoveTo { to } | PathSegment::LineTo { to } => point(to),
        PathSegment::CubicTo { c1, c2, to } => point(c1) && point(c2) && point(to),
        PathSegment::QuadTo { c, to } => point(c) && point(to),
        PathSegment::ArcTo { rx, ry, x_rotation, to, .. } => rx.is_finite() && *rx >= 0.0 && ry.is_finite() && *ry >= 0.0 && x_rotation.is_finite() && point(to),
        PathSegment::Close => true,
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔢numbers.rs"]
mod number_tests;

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
