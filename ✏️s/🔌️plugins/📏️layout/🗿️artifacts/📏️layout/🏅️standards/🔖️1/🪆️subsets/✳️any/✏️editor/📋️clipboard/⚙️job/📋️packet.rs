//! 📋️ Bounded retained Layout clipboard packet encoding.
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_clipboard_core::*;
use semio_s_artifact_layout_layout_clipboard_wire::row_wire;
mod packet_bytes {
    pub(super) type PacketBytes = semio_s_artifact_layout_layout_clipboard_wire::packet_bytes::PacketBytes<{ semio_plugin::kernel::CLIPBOARD_TEXT_MAX_BYTES }>;
}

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

pub struct CopyPacket {
    state: Option<CopyPacketState>,
    row: row_wire::BorrowedRowEncoder,
    retirement: semio_framework_value::retained_clone::RetainedCloneClose,
    closing: bool,
}

impl Default for CopyPacket {
    fn default() -> Self { Self { state: Some(Default::default()), row: Default::default(), retirement: Default::default(), closing: false } }
}

impl CopyPacket {
    pub fn step(&mut self, source: semio_framework_value::retained_clone::RetainedCloneRef<'_, LayoutSnapshot>, page_index: usize, selected: &[usize], references: &ClipboardReferences, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<String>, semio_framework_job::OriginalTurnFailure> {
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

    pub fn begin_close(&mut self) { self.closing = true; self.row.begin_close(); }

    pub fn close_demand(&self, body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        if !self.row.is_empty() { return self.row.close_demand(body); }
        self.retirement.next_owner_demands::<CopyPacketState>(self.state.is_some(), &None, body)
    }

    pub fn close_step(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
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

    pub fn terminal_is_empty(&self) -> bool { self.closing && self.row.is_empty() && self.state.is_none() && self.retirement.is_empty() }
}


#[cfg(test)]
#[path = "🧪️packet.rs"]
mod tests;
