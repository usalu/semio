//! 📋️ Self-contained Layout frame fragments and placement.
extern crate semio_os_kernel as store;
#[cfg(test)] extern crate semio_os_kernel as protocol;
use std::collections::{BTreeMap, BTreeSet};
use semio_framework_value::{FromValue, ToValue};
use semio_plugin::{AppOperationContext, MediaClass, MediaForm, MediaType};
use semio_plugin::kernel::{ClipboardError, ClipboardFragment, PasteAnchor, PastePlacement};
use semio_s_artifact_layout_layout_model::{CharacterStyle, Frame, ImageLink, ParagraphStyle, TextStory};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_mutations::LayoutMutation;
use semio_s_artifact_layout_layout_mutations_content::{create_character_style::CreateCharacterStyle, update_character_style::UpdateCharacterStyle, create_paragraph_style::CreateParagraphStyle, create_story::CreateStory, create_link::CreateLink};
use semio_s_artifact_layout_layout_mutations_frames::{create_frame::CreateFrame, group_frames::GroupFrames, add_group_frames::AddGroupFrames, update_text_frame::UpdateTextFrame};

use semio_s_artifact_layout_layout_clipboard_wire::row_wire;
mod packet_bytes {
    pub(super) type PacketBytes = semio_s_artifact_layout_layout_clipboard_wire::packet_bytes::PacketBytes<
        { semio_plugin::kernel::CLIPBOARD_TEXT_MAX_BYTES }
    >;
}

const SCHEMA: &str = "layout.clipboard.v1";

pub use semio_s_artifact_layout_layout_clipboard_core::packet::LayoutClipboard;

/// 🧾️ The markup of a fragment that carries a foreign SVG drawing as text.
pub fn external_svg(fragment: &ClipboardFragment) -> Option<&str> {
    let text = fragment.dsl_text.trim_start();
    (fragment.schema == "text.plain" && text.starts_with('<') && text.contains("<svg")).then_some(fragment.dsl_text.as_str())
}

/// 🪟️ The active page id of the command's exact typed window owner.
pub fn window_page_id(window: Option<&semio_plugin::WindowConfigSnapshot>) -> Result<&str, ClipboardError> {
    let window = window.ok_or_else(|| invalid("Clipboard requires the originating window"))?;
    semio_s_artifact_layout_layout_editor_commands::canvas::window_active_page_id(window).ok_or_else(|| invalid("Clipboard window configuration is unavailable"))
}

/// 🪟️ Resolves the page displayed by the command's exact typed window owner.
pub fn window_page<'a>(document: &'a LayoutSnapshot, window: Option<&semio_plugin::WindowConfigSnapshot>) -> Result<&'a semio_s_artifact_layout_layout_model::Page, ClipboardError> {
    semio_s_artifact_layout_layout_editor_commands::canvas::page_or_first(document, window_page_id(window)?).ok_or_else(|| invalid("Clipboard window has no visible page"))
}

/// 🎨️ Layout selection media accepted by this editor.
pub fn media_type() -> MediaType { MediaType { class: MediaClass::TwoD, form: MediaForm::Design } }
fn invalid(message: &str) -> ClipboardError { ClipboardError::ParseFailed(message.into()) }
fn bounded_unique<'a>(ids: impl Iterator<Item = &'a str>) -> bool {
    let mut seen = BTreeSet::new();
    ids.into_iter().all(|id| !id.is_empty() && id.len() <= 4096 && seen.insert(id)) && seen.len() <= MAX_ITEMS
}

use semio_s_artifact_layout_layout_clipboard_core::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
enum RowAddress { Frame(usize), Story(usize), Link(usize), Paragraph(usize), Character(usize), Group(usize) }

fn borrowed_row<'a>(source: semio_framework_value::retained_clone::RetainedCloneRef<'a, LayoutSnapshot>, page: usize, row: RowAddress) -> Result<semio_framework_value::retained_clone::RetainedCloneRef<'a, dyn semio_framework_pack_json::ArtifactCanonicalJsonTree>, semio_framework_value::ValueError> {
    use semio_framework_pack_json::ArtifactCanonicalJsonTree;
    use semio_framework_value::{ValueError, ValueRefusalKind};
    let (tag, index) = match row { RowAddress::Frame(index) => (0, index), RowAddress::Story(index) => (1, index), RowAddress::Link(index) => (2, index), RowAddress::Paragraph(index) => (3, index), RowAddress::Character(index) => (4, index), RowAddress::Group(index) => (5, index) };
    let discriminator = index.checked_mul(8).and_then(|value| value.checked_add(tag)).ok_or_else(|| ValueError::literal(ValueRefusalKind::WorkLimit, "Clipboard row identity exceeds capacity"))?;
    source.try_project(discriminator, move |document| -> Result<&dyn ArtifactCanonicalJsonTree, ValueError> {
        match row {
            RowAddress::Frame(index) => document.pages.get(page).and_then(|page| page.frames.get(index)).map(|row| row as &dyn ArtifactCanonicalJsonTree),
            RowAddress::Story(index) => document.stories.get(index).map(|row| row as &dyn ArtifactCanonicalJsonTree),
            RowAddress::Link(index) => document.links.get(index).map(|row| row as &dyn ArtifactCanonicalJsonTree),
            RowAddress::Paragraph(index) => document.paragraph_styles.get(index).map(|row| row as &dyn ArtifactCanonicalJsonTree),
            RowAddress::Character(index) => document.character_styles.get(index).map(|row| row as &dyn ArtifactCanonicalJsonTree),
            RowAddress::Group(index) => document.pages.get(page).and_then(|page| page.groups.get(index)).map(|row| row as &dyn ArtifactCanonicalJsonTree),
        }.ok_or_else(|| ValueError::invariant("Clipboard original row disappeared"))
    })
}

#[derive(Clone, Copy, semio_framework_value::RetireOwned)]
enum PacketDelimiter { Frames, Stories, Links, Paragraphs, Characters, Groups, End, Comma }

impl PacketDelimiter {
    fn bytes(self) -> &'static [u8] {
        match self {
            Self::Frames => br#"{"schema":"layout.clipboard.v1","frames":["#,
            Self::Stories => br#"],"stories":["#,
            Self::Links => br#"],"links":["#,
            Self::Paragraphs => br#"],"paragraphStyles":["#,
            Self::Characters => br#"],"characterStyles":["#,
            Self::Groups => br#"],"groups":["#,
            Self::End => b"]}",
            Self::Comma => b",",
        }
    }
}

#[derive(Clone, Copy, semio_framework_value::RetireOwned)]
enum CopyItem { Bytes(PacketDelimiter), Row(RowAddress), Complete }

#[derive(Default, semio_framework_value::RetireOwned)]
struct CopyTraversal {
    section: u8,
    prefix: bool,
    first: bool,
    comma: bool,
    finished: bool,
    frame_at: usize,
    group_at: usize,
    pending: Option<RowAddress>,
    content: ContentScan,
    styles: StyleScan,
}

impl CopyTraversal {
    fn step(&mut self, document: &LayoutSnapshot, page: &semio_s_artifact_layout_layout_model::Page, selected: &[usize], references: &ClipboardReferences, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<CopyItem>, semio_framework_value::ValueError> {
        use semio_framework_value::ValueError;
        if !references.complete { return Err(ValueError::invariant("Clipboard dependencies are not ready")); }
        if cx.should_yield() || cx.is_cancelled() { return Ok(None); }
        let bytes = std::mem::size_of::<Self>() + std::mem::size_of::<Option<CopyItem>>();
        if self.section == 7 {
            if !admit_scan_turn(cx, "clipboard-packet-complete", bytes)? { return Ok(None); }
            self.section = 8; return Ok(Some(CopyItem::Complete));
        }
        if self.section == 8 { return Err(ValueError::invariant("Clipboard packet traversal already completed")); }
        if !self.prefix {
            if !admit_scan_turn(cx, "clipboard-packet-section", bytes)? { return Ok(None); }
            let prefix = match self.section {
                0 => PacketDelimiter::Frames, 1 => PacketDelimiter::Stories, 2 => PacketDelimiter::Links,
                3 => PacketDelimiter::Paragraphs, 4 => PacketDelimiter::Characters, 5 => PacketDelimiter::Groups, 6 => PacketDelimiter::End,
                _ => return Err(ValueError::invariant("Clipboard packet section is invalid")),
            };
            self.prefix = true; self.first = true;
            if self.section == 6 { self.section = 7; }
            return Ok(Some(CopyItem::Bytes(prefix)));
        }
        if let Some(row) = self.pending {
            if !self.first && !self.comma {
                if !admit_scan_turn(cx, "clipboard-packet-comma", bytes)? { return Ok(None); }
                self.comma = true; return Ok(Some(CopyItem::Bytes(PacketDelimiter::Comma)));
            }
            if !admit_scan_turn(cx, "clipboard-packet-row", bytes)? { return Ok(None); }
            self.pending = None; self.first = false; self.comma = false; return Ok(Some(CopyItem::Row(row)));
        }
        if self.finished {
            if !admit_scan_turn(cx, "clipboard-packet-next", bytes)? { return Ok(None); }
            self.section += 1; self.prefix = false; self.finished = false; self.content = Default::default(); self.styles = Default::default(); return Ok(None);
        }
        match self.section {
            0 => {
                if !admit_scan_turn(cx, "clipboard-packet-frames", bytes)? { return Ok(None); }
                if let Some(index) = selected.get(self.frame_at) { self.pending = Some(RowAddress::Frame(*index)); self.frame_at += 1; } else { self.finished = true; }
            },
            1 | 2 => {
                let index = if self.section == 1 { &references.stories } else { &references.links };
                match self.content.step(document, page, selected, index, cx)? {
                    Some(ContentStep::Found(at)) => self.pending = Some(if self.section == 1 { RowAddress::Story(at) } else { RowAddress::Link(at) }),
                    Some(ContentStep::Complete) => self.finished = true,
                    _ => {},
                }
            },
            3 | 4 => {
                let index = if self.section == 3 { &references.paragraph } else { &references.character };
                match self.styles.step(document, index, cx)? {
                    Some(ContentStep::Found(at)) => self.pending = Some(if self.section == 3 { RowAddress::Paragraph(at) } else { RowAddress::Character(at) }),
                    Some(ContentStep::Complete) => self.finished = true,
                    _ => {},
                }
            },
            5 => {
                if !admit_scan_turn(cx, "clipboard-packet-groups", bytes)? { return Ok(None); }
                match page.groups.get(self.group_at) {
                    Some(group) => {
                        if page.frames.iter().enumerate().all(|(at, frame)| selected.contains(&at) || !semio_s_artifact_layout_layout_model::groups::holds_frame(&page.groups, &group.id, frame.id())) { self.pending = Some(RowAddress::Group(self.group_at)); }
                        self.group_at += 1;
                    },
                    None => self.finished = true,
                }
            },
            _ => return Err(ValueError::invariant("Clipboard packet traversal is invalid")),
        }
        Ok(None)
    }
}

#[derive(semio_framework_value::RetireOwned)]
struct CopyPacketState {
    traversal: CopyTraversal,
    bytes: packet_bytes::PacketBytes,
    pending: Option<CopyItem>,
    offset: usize,
    scratch: [u8; 256],
    scratch_len: usize,
    scratch_offset: usize,
    row_done: bool,
    row_credit: bool,
    finishing: bool,
    finish_credit: bool,
    finished: bool,
}

impl Default for CopyPacketState {
    fn default() -> Self { Self { traversal: Default::default(), bytes: Default::default(), pending: None, offset: 0, scratch: [0; 256], scratch_len: 0, scratch_offset: 0, row_done: false, row_credit: false, finishing: false, finish_credit: false, finished: false } }
}

struct CopyPacket {
    state: Option<CopyPacketState>,
    row: row_wire::BorrowedRowEncoder,
    retirement: semio_framework_value::retained_clone::RetainedCloneClose,
    closing: bool,
}

impl Default for CopyPacket {
    fn default() -> Self { Self { state: Some(Default::default()), row: Default::default(), retirement: Default::default(), closing: false } }
}

impl CopyPacket {
    fn step(&mut self, source: semio_framework_value::retained_clone::RetainedCloneRef<'_, LayoutSnapshot>, page_index: usize, selected: &[usize], references: &ClipboardReferences, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<String>, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::ValueError;
        if self.closing { return Err(ValueError::invariant("Clipboard packet is closing").into()); }
        if cx.should_yield() || cx.is_cancelled() { return Ok(None); }
        let state = self.state.as_mut().ok_or_else(|| ValueError::invariant("Clipboard packet state is absent"))?;
        if state.finished { return Err(ValueError::invariant("Clipboard packet was already transferred").into()); }
        if state.finishing {
            if !state.finish_credit {
                let bytes = 2 * std::mem::size_of::<bool>();
                if !admit_scan_turn(cx, "clipboard-packet-transfer", bytes)? { return Ok(None); }
                state.finish_credit = true; return Ok(None);
            }
            if let Some(text) = state.bytes.finish(cx)? { state.finished = true; state.finish_credit = false; return Ok(Some(text)); }
            return Ok(None);
        }
        if let Some(CopyItem::Bytes(delimiter)) = state.pending {
            let bytes = delimiter.bytes();
            if state.offset == bytes.len() {
                let extent = std::mem::size_of::<Option<CopyItem>>() + std::mem::size_of::<usize>();
                if !admit_scan_turn(cx, "clipboard-packet-delimiter", extent)? { return Ok(None); }
                state.pending = None; state.offset = 0; return Ok(None);
            }
            state.bytes.append(bytes, &mut state.offset, cx)?; return Ok(None);
        }
        if let Some(CopyItem::Row(address)) = state.pending {
            if state.scratch_offset < state.scratch_len {
                state.bytes.append(&state.scratch[..state.scratch_len], &mut state.scratch_offset, cx)?; return Ok(None);
            }
            if state.scratch_len != 0 {
                if !admit_scan_turn(cx, "clipboard-packet-scratch", 2 * std::mem::size_of::<usize>())? { return Ok(None); }
                state.scratch_len = 0; state.scratch_offset = 0; return Ok(None);
            }
            if state.row_done {
                if !self.row.is_empty() { return Err(ValueError::invariant("Clipboard row retained an alias after completion").into()); }
                let extent = std::mem::size_of::<Option<CopyItem>>() + std::mem::size_of::<bool>();
                if !admit_scan_turn(cx, "clipboard-packet-row-complete", extent)? { return Ok(None); }
                state.pending = None; state.row_done = false; return Ok(None);
            }
            if self.row.is_empty() {
                let row = borrowed_row(source, page_index, address)?;
                self.row.bind(row, cx)?; return Ok(None);
            }
            if !state.row_credit {
                let extent = 2 * std::mem::size_of::<usize>() + 2 * std::mem::size_of::<bool>();
                if !admit_scan_turn(cx, "clipboard-packet-row-credit", extent)? { return Ok(None); }
                state.row_credit = true; return Ok(None);
            }
            let result = self.row.advance(&mut state.scratch, cx)?;
            if result.written > state.scratch.len() { return Err(ValueError::invariant("Clipboard row wrote past its scratch buffer").into()); }
            if result.written != 0 || result.done {
                state.scratch_len = result.written; state.scratch_offset = 0; state.row_done = result.done; state.row_credit = false;
            }
            return Ok(None);
        }
        if state.pending.is_some() { return Err(ValueError::invariant("Clipboard packet retained an invalid item").into()); }
        let document = source.get();
        let page = document.pages.get(page_index).ok_or_else(|| ValueError::invariant("Clipboard original page disappeared"))?;
        match state.traversal.step(document, page, selected, references, cx)? {
            Some(CopyItem::Complete) => state.finishing = true,
            Some(item) => state.pending = Some(item),
            None => {},
        }
        Ok(None)
    }

    fn begin_close(&mut self) { self.closing = true; self.row.begin_close(); }

    fn close_demand(&self, body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        if !self.row.is_empty() { return self.row.close_demand(body); }
        self.retirement.next_owner_demands::<CopyPacketState>(self.state.is_some(), &None, body)
    }

    fn close_step(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll};
        if !self.closing { return Err(semio_framework_value::ValueError::invariant("Clipboard packet close was not started").into()); }
        if !self.row.is_empty() { self.row.close(cx)?; return Ok(false); }
        if self.state.is_some() || !self.retirement.is_empty() {
            let body = cx.retained_grant().maximum_copy_bytes;
            let demand = self.retirement.next_owner_demands::<CopyPacketState>(self.state.is_some(), &None, body)?;
            semio_framework_job::close_original_effect_step(cx, demand, |effect| {
                if !self.retirement.is_empty() { return self.retirement.step_granted(body, effect); }
                let turn = self.retirement.begin_granted(&mut self.state, effect);
                RetainedWorkPoll::Complete(RetainedWorkOutcome { work: turn.work, result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into) })
            })?;
        }
        Ok(self.terminal_is_empty())
    }

    fn terminal_is_empty(&self) -> bool { self.closing && self.row.is_empty() && self.state.is_none() && self.retirement.is_empty() }
}

#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
struct ClipboardSource {
    source: Option<semio_framework_value::retained_clone::RetainedCloneSource<LayoutSnapshot, crate::store::os_store::snapshot_read::SnapshotRead<LayoutSnapshot>>>,
    unsealed: Option<crate::store::os_store::snapshot_read::SnapshotRead<LayoutSnapshot>>,
    sealing: crate::store::os_store::snapshot_read::SnapshotReadSourceStaging<LayoutSnapshot>,
    input: Option<semio_plugin::ArtifactReservedToolInput>,
    captured: bool,
}

impl Default for ClipboardSource {
    fn default() -> Self { Self { source: None, unsealed: None, sealing: Default::default(), input: None, captured: false } }
}

impl ClipboardSource {
    fn capture<A: semio_plugin::ArtifactApp<Snapshot = LayoutSnapshot>>(&mut self, request: &mut semio_plugin::ArtifactReservedToolJobRequest<A>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::retained_clone::{retained_clone_grant_admits, RetainedCloneProgress, RetainedCloneStep};
        if cx.should_yield() || cx.is_cancelled() { return Ok(false); }
        if !self.captured {
            let bytes = 2 * std::mem::size_of::<Option<semio_plugin::ArtifactReservedToolInput>>();
            if cx.fuel_remaining() == 0 || cx.retained_grant().maximum_items == 0 || cx.retained_grant().maximum_copy_bytes < bytes { return Ok(false); }
            self.input = request.input.take();
            self.captured = true;
            cx.consume_fuel(1);
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
            return Ok(false);
        }
        if self.source.is_some() && self.sealing.terminal_is_empty() { return Ok(true); }
        if self.source.is_none() && self.unsealed.is_none() && self.sealing.terminal_is_empty() {
            let demand = crate::store::os_store::snapshot_read::SnapshotRead::<LayoutSnapshot>::duplicate_original_demands();
            if cx.fuel_remaining() == 0 || !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(false); }
            let turn = request.snapshot_read.duplicate_original(&mut self.unsealed, cx.retained_grant());
            semio_framework_job::receive_original_retained_work(cx, semio_framework_value::RetainedWorkOutcome { result: turn.result.map(RetainedCloneStep::Progress), work: turn.work })?;
            return Ok(false);
        }
        if let Some(read) = self.unsealed.take() {
            if let Err((error, read)) = self.sealing.begin(read) { self.unsealed = Some(read); return Err(error.into()); }
        }
        let grant = cx.retained_grant();
        if !retained_clone_grant_admits(grant, self.sealing.next_demand()?) { return Ok(false); }
        let mut turn = None;
        let settlement = cx.with_original_effect(grant, |_, effect| { turn = Some(self.sealing.step(&mut self.source, effect)); });
        let received = turn.map(|turn| semio_framework_job::receive_original_retained_work(cx, turn));
        match (received, settlement) {
            (Some(Err(mut failure)), Err(refusal)) => { if failure.context_refusal.is_none() { failure.context_refusal = Some(refusal); } Err(failure) },
            (Some(Err(failure)), _) => Err(failure),
            (_, Err(refusal)) => Err(refusal.into()),
            _ => Ok(false),
        }
    }
}

enum PreparationFailure { EmptySelection(semio_framework_job::OriginalTurnFailure), Other(semio_framework_job::OriginalTurnFailure) }

impl From<semio_framework_job::OriginalTurnFailure> for PreparationFailure { fn from(error: semio_framework_job::OriginalTurnFailure) -> Self { Self::Other(error) } }
impl From<semio_framework_value::ValueError> for PreparationFailure { fn from(error: semio_framework_value::ValueError) -> Self { Self::Other(error.into()) } }

#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
struct ClipboardPreparation {
    source: ClipboardSource,
    selection: SelectionPlan,
    references: ClipboardReferences,
}

impl ClipboardPreparation {
    fn new(cut: bool) -> Self { Self { source: Default::default(), selection: SelectionPlan::new(cut), references: ClipboardReferences::new() } }

    fn step<A: semio_plugin::ArtifactApp<Snapshot = LayoutSnapshot>>(&mut self, request: &mut semio_plugin::ArtifactReservedToolJobRequest<A>, selection: semio_framework_value::retained_clone::RetainedCloneRef<'_, [String]>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, PreparationFailure> {
        use semio_framework_value::{ValueError, ValueRefusalKind};
        if cx.should_yield() || cx.is_cancelled() { return Ok(false); }
        if !self.source.capture(request, cx)? { return Ok(false); }
        let window = request.window_config.as_ref().map(|authority| &authority.snapshot);
        let page_id = window_page_id(window).map_err(|_| ValueError::literal(ValueRefusalKind::InvalidValue, "Clipboard requires its original window page"))?;
        if selection.get().is_empty() { return Err(PreparationFailure::EmptySelection(ValueError::literal(ValueRefusalKind::InvalidValue, "Clipboard selection is empty").into())); }
        let source = self.source.source.as_ref().ok_or_else(|| ValueError::invariant("Clipboard original snapshot is absent"))?.try_borrow()?;
        if !self.selection.complete { self.selection.step(source.get(), page_id, selection.get(), cx)?; return Ok(false); }
        if self.selection.selected().is_empty() { return Err(PreparationFailure::EmptySelection(ValueError::literal(ValueRefusalKind::InvalidValue, "Clipboard selection is empty").into())); }
        let page = source.get().pages.get(self.selection.page.ok_or_else(|| ValueError::invariant("Clipboard original page is absent"))?).ok_or_else(|| ValueError::invariant("Clipboard original page disappeared"))?;
        self.references.step(source.get(), page, self.selection.selected(), cx).map_err(Into::into)
    }

    fn encode_step(&self, packet: &mut CopyPacket, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<String>, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::ValueError;
        if !self.selection.complete || !self.references.complete { return Err(ValueError::invariant("Clipboard preparation is incomplete").into()); }
        let page = self.selection.page.ok_or_else(|| ValueError::invariant("Clipboard source page is absent"))?;
        let source = self.source.source.as_ref().ok_or_else(|| ValueError::invariant("Clipboard original snapshot is absent"))?.try_borrow()?;
        packet.step(source, page, self.selection.selected(), &self.references, cx)
    }
}

struct PacketEncoder { cursor: semio_framework_pack_json::ArtifactCanonicalJsonTreeWireCursor<LayoutClipboard> }

impl PacketEncoder {
    fn new(packet: LayoutClipboard) -> Self { Self { cursor: semio_framework_pack_json::ArtifactCanonicalJsonTreeWireCursor::new(packet) } }

    fn step(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<Vec<u8>>, semio_framework_value::ValueError> {
        if cx.is_cancelled() { self.begin_close(); return Ok(None); }
        if cx.should_yield() { return Ok(None); }
        if self.cursor.phase() == "allocate" && self.cursor.measured_byte_length() > semio_plugin::kernel::CLIPBOARD_TEXT_MAX_BYTES {
            self.begin_close();
            return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit, "Clipboard fragment exceeds capacity"));
        }
        cx.set_stage("clipboard-encode");
        let grant = cx.retained_grant();
        let Some((result, work)) = cx.with_original_effect(grant, |_, effect| self.cursor.advance(effect))? else { return Ok(None) };
        let progress = result.as_ref().map_or_else(semio_framework_value::ValueError::retained_progress, |step| step.progress);
        let receipt = cx.consume_retained(progress);
        cx.consume_fuel(u64::try_from(work).map_err(|_| semio_framework_value::ValueError::invariant("Clipboard encoding work overflow"))?);
        let output = result?.output;
        receipt?;
        Ok(output)
    }

    fn begin_close(&mut self) { self.cursor.begin_close(); }

    fn close_step(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<(), semio_framework_value::ValueError> {
        if self.cursor.terminal_is_empty() || cx.retirement_should_yield() { return Ok(()); }
        let grant = cx.retained_grant();
        let Some((result, work)) = cx.with_original_effect(grant, |_, effect| self.cursor.close_step(effect))? else { return Ok(()) };
        let progress = result.as_ref().copied().unwrap_or_else(semio_framework_value::ValueError::retained_progress);
        let receipt = cx.consume_retained(progress);
        cx.consume_fuel(u64::try_from(work).map_err(|_| semio_framework_value::ValueError::invariant("Clipboard retirement work overflow"))?);
        result?;
        receipt?;
        Ok(())
    }

    fn terminal_is_empty(&self) -> bool { self.cursor.terminal_is_empty() }
}

/// ✂️ Resolves the exact editable subset for both halves of a Cut.
pub fn editable_selection(document: &LayoutSnapshot, page_id: &str, ids: &[String]) -> Result<Vec<String>, ClipboardError> {
    let page = document.pages.iter().find(|page| page.id == page_id).ok_or_else(|| invalid("Clipboard source page is missing"))?;
    if ids.len() > MAX_ITEMS || ids.iter().any(|id| id.is_empty() || id.len() > 4096) { return Err(invalid("Clipboard selection exceeds capacity")); }
    let mut requested: Vec<_> = ids.iter().map(String::as_str).collect();
    requested.sort_unstable();
    requested.dedup();
    let mut scan = SelectionScan::default();
    let mut selected = Vec::new();
    loop { match scan.step(page, &requested) {
        SelectionStep::Progress => {},
        SelectionStep::Selected(index) => { let frame = &page.frames[index]; if !semio_s_artifact_layout_layout_model::frame_edits_blocked(document, page, frame) { selected.push(frame.id().to_owned()); } },
        SelectionStep::Complete => break,
    } }
    if selected.is_empty() { return Err(ClipboardError::EmptySelection); }
    Ok(selected)
}

/// 📋️ Copies selected frames on one page together with their referenced content.
pub fn copy(document: &LayoutSnapshot, page_id: &str, ids: &[String]) -> Result<ClipboardFragment, ClipboardError> {
    if ids.is_empty() { return Err(ClipboardError::EmptySelection); }
    let page = document.pages.iter().find(|page| page.id == page_id).ok_or_else(|| invalid("Clipboard source page is missing"))?;
    if ids.len() > MAX_ITEMS || ids.iter().any(|id| id.is_empty() || id.len() > 4096) { return Err(invalid("Clipboard selection exceeds capacity")); }
    let mut requested: Vec<_> = ids.iter().map(String::as_str).collect();
    requested.sort_unstable();
    requested.dedup();
    let mut scan = SelectionScan::default();
    let mut frames = Vec::new();
    loop { match scan.step(page, &requested) { SelectionStep::Progress => {}, SelectionStep::Selected(index) => frames.push(page.frames[index].clone()), SelectionStep::Complete => break } }
    if frames.is_empty() { return Err(ClipboardError::EmptySelection); }
    if frames.len() != requested.len() || frames.len() > MAX_ITEMS { return Err(invalid("Clipboard selection is missing or exceeds capacity")); }
    let stories_needed: BTreeSet<_> = frames.iter().filter_map(|frame| match frame { Frame::Text { story_id, .. } => Some(story_id.as_str()), _ => None }).collect();
    let links_needed: BTreeSet<_> = frames.iter().filter_map(|frame| match frame { Frame::Image { link_id, .. } => Some(link_id.as_str()), Frame::Card { link_id, .. } => link_id.as_deref(), Frame::Rect { .. } | Frame::Text { .. } => None }).collect();
    let stories: Vec<_> = document.stories.iter().filter(|story| stories_needed.contains(story.id.as_str())).cloned().collect();
    let links: Vec<_> = document.links.iter().filter(|link| links_needed.contains(link.id.as_str())).cloned().collect();
    if stories.len() != stories_needed.len() || links.len() != links_needed.len() { return Err(invalid("Clipboard frame content is missing")); }
    let paragraphs: BTreeSet<_> = stories.iter().flat_map(|story| story.style_runs.iter().filter_map(|run| run.paragraph_style_id.as_deref())).collect();
    let characters: BTreeSet<_> = stories.iter().flat_map(|story| story.style_runs.iter().filter_map(|run| run.character_style_id.as_deref())).collect();
    let paragraph_styles: Vec<_> = document.paragraph_styles.iter().filter(|style| paragraphs.contains(style.id.as_str())).cloned().collect();
    let character_styles: Vec<_> = document.character_styles.iter().filter(|style| characters.contains(style.id.as_str())).cloned().collect();
    if paragraph_styles.len() != paragraphs.len() || character_styles.len() != characters.len() { return Err(invalid("Clipboard text styles are missing")); }
    let groups: Vec<_> = page.groups.iter().filter(|group| page.frames.iter().all(|frame| !semio_s_artifact_layout_layout_model::groups::holds_frame(&page.groups, &group.id, frame.id()) || frames.iter().any(|copied| copied.id() == frame.id()))).cloned().collect();
    let packet = LayoutClipboard { schema: SCHEMA.into(), frames, stories, links, paragraph_styles, character_styles, groups };
    validate(&packet)?;
    let text = semio_framework_pack_json::to_json_string(&packet.to_value());
    if text.len() > semio_plugin::kernel::CLIPBOARD_TEXT_MAX_BYTES { return Err(invalid("Clipboard fragment exceeds capacity")); }
    Ok(ClipboardFragment { schema: SCHEMA.into(), media_type: media_type(), dsl_text: text, pack_bytes: None, source_app: semio_s_artifact_layout_layout_editor_commands::LAYOUT_PLAY_APP_ID.into(), label: format!("{} frames / Rahmen", packet.frames.len()) })
}

fn validate(packet: &LayoutClipboard) -> Result<(), ClipboardError> {
    if packet.schema != SCHEMA || packet.frames.is_empty() || !bounded_unique(packet.frames.iter().map(Frame::id)) || !bounded_unique(packet.stories.iter().map(|row| row.id.as_str())) || !bounded_unique(packet.links.iter().map(|row| row.id.as_str())) || !bounded_unique(packet.paragraph_styles.iter().map(|row| row.id.as_str())) || !bounded_unique(packet.character_styles.iter().map(|row| row.id.as_str())) { return Err(invalid("Invalid Clipboard identities or capacity")); }
    if !bounded_unique(packet.groups.iter().map(|row| row.id.as_str())) || packet.groups.iter().any(|group| group.frame_ids.iter().any(|id| !packet.frames.iter().any(|frame| frame.id() == id))) { return Err(invalid("Clipboard group is invalid")); }
    let stories: BTreeSet<_> = packet.stories.iter().map(|row| row.id.as_str()).collect();
    let links: BTreeSet<_> = packet.links.iter().map(|row| row.id.as_str()).collect();
    let paragraphs: BTreeSet<_> = packet.paragraph_styles.iter().map(|row| row.id.as_str()).collect();
    let characters: BTreeSet<_> = packet.character_styles.iter().map(|row| row.id.as_str()).collect();
    if packet.stories.iter().any(|story| story.style_runs.len() > MAX_ITEMS || story.style_runs.iter().any(|run| run.paragraph_style_id.as_deref().is_some_and(|id| !paragraphs.contains(id)) || run.character_style_id.as_deref().is_some_and(|id| !characters.contains(id)))) { return Err(invalid("Clipboard text style reference is missing")); }
    for frame in &packet.frames {
        let bounds = frame.bounds();
        if ![bounds.x, bounds.y, bounds.width, bounds.height, bounds.rotation].iter().all(|value| value.is_finite()) { return Err(invalid("Clipboard bounds must be finite")); }
        match frame { Frame::Text { story_id, .. } if !stories.contains(story_id.as_str()) => return Err(invalid("Clipboard story is missing")), Frame::Image { link_id, .. } | Frame::Card { link_id: Some(link_id), .. } if !links.contains(link_id.as_str()) => return Err(invalid("Clipboard link is missing")), Frame::Card { card_kind, content, .. } if semio_s_artifact_layout_layout_model::validation::validate_card(card_kind, content).is_err() => return Err(invalid("Clipboard card is invalid")), _ => {} }
    }
    Ok(())
}

/// 📥️ Decodes and validates the owned Layout fragment.
pub fn decode(fragment: &ClipboardFragment) -> Result<LayoutClipboard, ClipboardError> {
    if fragment.media_type != media_type() { return Err(ClipboardError::IncompatibleMediaType(fragment.media_type.clone())); }
    if fragment.schema != SCHEMA || fragment.dsl_text.len() > semio_plugin::kernel::CLIPBOARD_TEXT_MAX_BYTES { return Err(invalid("Clipboard schema or capacity is invalid")); }
    let packet: LayoutClipboard = semio_framework_pack_json::from_json_str(&fragment.dsl_text, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| ClipboardError::ParseFailed(error.to_string()))?;
    validate(&packet)?;
    Ok(packet)
}

fn paste_ids<'a>(
    operation: &AppOperationContext,
    kind: &str,
    source_ids: impl Iterator<Item = &'a str>,
) -> Result<BTreeMap<String, String>, ClipboardError> {
    source_ids.enumerate().map(|(index, source_id)| {
        let id = operation.entity_id(kind, &format!("paste-{index}")).map_err(ClipboardError::Refused)?;
        Ok((source_id.to_owned(), id))
    }).collect()
}

/// 📍️ Places copied frames on a target page with operation-derived identities and independent content.
pub fn paste(
    document: &LayoutSnapshot,
    page_id: &str,
    fragment: &ClipboardFragment,
    placement: &PastePlacement,
    operation: &AppOperationContext,
    entered: Option<&str>,
) -> Result<Vec<LayoutMutation>, ClipboardError> {
    let mut packet = decode(fragment)?;
    let page = document.pages.iter().find(|page| page.id == page_id).ok_or_else(|| invalid("Clipboard target page is missing"))?;
    let mut operations = Vec::new();
    let layer = semio_s_artifact_layout_layout_editor_commands::canvas::owning_layer(page, &mut operations).ok_or_else(|| invalid("Clipboard target page has no unlocked layer"))?;
    let frame_ids = paste_ids(operation, "frame", packet.frames.iter().map(Frame::id))?;
    let story_ids = paste_ids(operation, "story", packet.stories.iter().map(|row| row.id.as_str()))?;
    let link_ids = paste_ids(operation, "link", packet.links.iter().map(|row| row.id.as_str()))?;
    let paragraph_ids = paste_ids(operation, "paragraph", packet.paragraph_styles.iter().map(|row| row.id.as_str()))?;
    let character_ids = paste_ids(operation, "character", packet.character_styles.iter().map(|row| row.id.as_str()))?;
    let bounds = packet.frames.iter().map(Frame::bounds).fold(None, |acc: Option<[f64; 4]>, bounds| Some(match acc { None => [bounds.x, bounds.y, bounds.x + bounds.width, bounds.y + bounds.height], Some([l,t,r,b]) => [l.min(bounds.x), t.min(bounds.y), r.max(bounds.x + bounds.width), b.max(bounds.y + bounds.height)] })).unwrap();
    let [l,t,r,b] = bounds;
    let anchor = match placement.anchor { PasteAnchor::Original => [0.0,0.0], PasteAnchor::Middle | PasteAnchor::Centroid => [(l+r)/2.0,(t+b)/2.0], PasteAnchor::TopLeft => [l,t], PasteAnchor::TopRight => [r,t], PasteAnchor::BottomLeft => [l,b], PasteAnchor::BottomRight => [r,b] };
    let offset = placement.position.map(|point| [point[0]-anchor[0],point[1]-anchor[1]]).unwrap_or([0.0,0.0]);
    if !offset.iter().all(|value| value.is_finite()) { return Err(invalid("Clipboard placement must be finite")); }
    for mut style in packet.paragraph_styles.drain(..) { style.id = paragraph_ids[&style.id].clone(); operations.push(LayoutMutation::CreateParagraphStyle(CreateParagraphStyle { style, index: None })); }
    for style in packet.character_styles.drain(..) { let id = character_ids[&style.id].clone(); operations.push(LayoutMutation::CreateCharacterStyle(CreateCharacterStyle { id: id.clone(), name: style.name.clone(), index: None })); operations.push(LayoutMutation::UpdateCharacterStyle(UpdateCharacterStyle { id, name: style.name, font_family: style.font_family, font_size: style.font_size, font_weight: style.font_weight, italic: style.italic, color: style.color, tracking: style.tracking })); }
    for mut story in packet.stories.drain(..) { story.id = story_ids[&story.id].clone(); for run in &mut story.style_runs { if let Some(id) = &mut run.paragraph_style_id { *id = paragraph_ids[id].clone(); } if let Some(id) = &mut run.character_style_id { *id = character_ids[id].clone(); } } operations.push(LayoutMutation::CreateStory(CreateStory { story, index: None })); }
    for mut link in packet.links.drain(..) { link.id = link_ids[&link.id].clone(); operations.push(LayoutMutation::CreateLink(CreateLink { link, index: None })); }
    let copies: Vec<(String, String)> = frame_ids.iter().map(|(source, copy)| (source.clone(), copy.clone())).collect();
    let mut grouped = Vec::new();
    if let Some(entered) = entered {
        grouped.push(LayoutMutation::AddGroupFrames(AddGroupFrames { page_id: page.id.clone(), id: entered.to_string(), targets: packet.frames.iter().map(|frame| frame_ids[frame.id()].clone()).collect() }));
    }
    for (index, (group, mut targets)) in semio_s_artifact_layout_layout_model::groups::copied_groups(&packet.groups, &packet.frames, &copies).into_iter().enumerate() {
        targets.sort();
        let id = operation.entity_id("group", &format!("paste-{index}")).map_err(ClipboardError::Refused)?;
        grouped.push(LayoutMutation::GroupFrames(GroupFrames { page_id: page.id.clone(), id, name: group.name.clone(), parent_id: entered.map(str::to_string), targets }));
    }
    let mut threads = Vec::new();
    for mut frame in packet.frames.drain(..) {
        match &mut frame {
            Frame::Rect { id, layer_id, bounds, .. } | Frame::Text { id, layer_id, bounds, .. } | Frame::Image { id, layer_id, bounds, .. } | Frame::Card { id, layer_id, bounds, .. } => { *id = frame_ids[id].clone(); *layer_id = layer.clone(); bounds.x += offset[0]; bounds.y += offset[1]; }
        }
        match &mut frame { Frame::Text { id, story_id, thread_next, inset, vertical_align, .. } => { *story_id = story_ids[story_id].clone(); if let Some(next) = thread_next.take().and_then(|id| frame_ids.get(&id).cloned()) { threads.push(LayoutMutation::UpdateTextFrame(UpdateTextFrame { page_id: page.id.clone(), frame_id: id.clone(), story_id: story_id.clone(), thread_next: Some(next), inset_x: inset.x, inset_y: inset.y, inset_width: inset.width, inset_height: inset.height, vertical_align: vertical_align.clone() })); } }, Frame::Image { link_id, .. } | Frame::Card { link_id: Some(link_id), .. } => *link_id = link_ids[link_id].clone(), _ => {} }
        operations.push(LayoutMutation::CreateFrame(CreateFrame { page_id: page.id.clone(), frame, index: None, layer_id: Some(layer.clone()) }));
    }
    operations.extend(threads);
    operations.extend(grouped);
    Ok(operations)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
