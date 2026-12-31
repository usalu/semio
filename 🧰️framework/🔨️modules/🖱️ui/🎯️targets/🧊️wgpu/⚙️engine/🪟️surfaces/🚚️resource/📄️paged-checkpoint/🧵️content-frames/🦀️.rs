//! 🧵️ Bounded scanner for the framed content pages of one retained scene surface.

use super::*;
use ui_contract::window_resource::{WindowResource, WINDOW_RESOURCE_CONTENT_BODY_KEY, WINDOW_RESOURCE_PAGE_BYTES};

const HEADER_BYTES: usize = 128;

/// 📬️ One incrementally recognized frame boundary.
#[derive(Debug, PartialEq, Eq)]
pub enum ContentFrameStep { Pending, Page(WindowResourcePage), Gone(WindowResource), End, CarrierEnd }

/// 🪪️ A content-carrier scan bound to the exact retained document frontier and surface owner.
struct ContentFrameScanner {
    frontier: PageFrontier,
    source_document: Option<usize>,
    window: ui_contract::UiText,
    surface: ui_contract::UiText,
    owner: u64,
    header: [u8; HEADER_BYTES],
    header_len: usize,
    cursor_offset: usize,
    page: Option<WindowResourcePage>,
    remaining: usize,
    end: bool,
    failed: bool,
}

impl ContentFrameScanner {
    /// 🧱️ Binds the surface owner used by the producer's content-page requests.
    fn new(frontier: PageFrontier, window: &str, surface: &str, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Self, RetainedCloneProgress)>, ValueError> {
        if frontier.window_generation == 0 || window.is_empty() || surface.is_empty() || window.len() > ui_contract::UI_TEXT_MAX_BYTES || surface.len() > ui_contract::UI_TEXT_MAX_BYTES { return Err(invalid()); }
        let grant = effect.grant();
        let work = (window.len() + surface.len() + WINDOW_RESOURCE_CONTENT_BODY_KEY.len() + 2 * ui_contract::UI_TEXT_MAX_BYTES + 2) as u64;
        if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < size_of::<Self>() || !effect.performed(work)? { return Ok(None); }
        let mut owner = 0xcbf2_9ce4_8422_2325u64;
        for byte in window.bytes().chain([0]).chain(surface.bytes()).chain([b'/']).chain(WINDOW_RESOURCE_CONTENT_BODY_KEY.bytes()) { owner = (owner ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3); }
        let window = ui_contract::UiText::try_from_str(window).ok_or_else(invalid)?;
        let surface = ui_contract::UiText::try_from_str(surface).ok_or_else(invalid)?;
        let scanner = Self { frontier, source_document: None, window, surface, owner, header: [0; HEADER_BYTES], header_len: 0, cursor_offset: 0, page: None, remaining: 0, end: false, failed: false };
        Ok(Some((scanner, RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Self>(), ..Default::default() })))
    }

    /// 🪪️ Creates a scanner for the caller-owned window and exact World3d document carrier.
    fn new_retained(frontier: PageFrontier, cursor: &WorldResourceTextCursor, document: &UiDocumentTree, window: &str, surface: &str, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Self, RetainedCloneProgress)>, ValueError> {
        let owner = cursor.content_surface().ok_or_else(invalid)?;
        if cursor.page().is_some() || !cursor.matches_document(document) || owner.0 != frontier.surface || document.generation() != frontier.document_generation || document.revision().0 != frontier.document_revision { return Err(invalid()); }
        let work = ui_contract::UI_DOCUMENT_NODES as u64 + 2 * ui_contract::UI_TEXT_MAX_BYTES as u64 + 1;
        if !effect.performed(work)? { return Ok(None); }
        if document.record(owner).is_none_or(|record| record.key.as_str() != surface) { return Err(invalid()); }
        let Some((mut scanner, progress)) = Self::new(frontier, window, surface, effect)? else { return Ok(None) };
        scanner.source_document = Some(document as *const UiDocumentTree as usize);
        Ok(Some((scanner, progress)))
    }

    fn current(&self, frontier: PageFrontier) -> Result<(), ValueError> {
        if self.frontier != frontier || self.failed { Err(invalid()) } else { Ok(()) }
    }

    fn owns_source(&self, frontier: PageFrontier, window: &str, cursor: &WorldResourceTextCursor, document: &UiDocumentTree) -> bool {
        self.window.as_str() == window && self.source_document == Some(document as *const UiDocumentTree as usize) && cursor.page().is_none() && cursor.content_surface().map(|id| id.0) == Some(frontier.surface) && cursor.matches_document(document) && document.generation() == frontier.document_generation && document.revision().0 == frontier.document_revision
    }

    /// 📄️ Borrows the pending authenticated frame after a yielded publication.
    pub fn page(&self, frontier: PageFrontier) -> Result<Option<WindowResourcePage>, ValueError> { self.current(frontier)?; Ok(self.page) }

    /// 📏️ One header byte at most is consumed; a page body stays pending until its owner accepts it.
    pub fn step(&mut self, frontier: PageFrontier, input: &str, effect: &mut RetainedAllocationEffect<'_>) -> Result<(usize, ContentFrameStep, RetainedCloneProgress), ValueError> {
        self.current(frontier)?;
        if self.page.is_some() || input.is_empty() { return Ok((0, ContentFrameStep::Pending, RetainedCloneProgress::default())); }
        let grant = effect.grant();
        let work = if input.as_bytes().first() == Some(&b'\n') { (HEADER_BYTES as u64) * 8 + 1 } else { 1 };
        if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < size_of::<Self>() || !effect.performed(work)? { return Ok((0, ContentFrameStep::Pending, RetainedCloneProgress::default())); }
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Self>(), ..Default::default() };
        let byte = input.as_bytes()[0];
        if !byte.is_ascii() || self.header_len == HEADER_BYTES { self.failed = true; return Err(invalid().with_retained_progress(progress)); }
        if byte != b'\n' {
            self.header[self.header_len] = byte;
            self.header_len += 1;
            return Ok((1, ContentFrameStep::Pending, progress));
        }
        let parsed = self.parse_header();
        self.header_len = 0;
        match parsed {
            Some(ContentFrameStep::Page(page)) => { self.page = Some(page); Ok((1, ContentFrameStep::Page(page), progress)) }
            Some(event) => Ok((1, event, progress)),
            None => { self.failed = true; Err(invalid().with_retained_progress(progress)) }
        }
    }

    fn parse_header(&mut self) -> Option<ContentFrameStep> {
        let line = std::str::from_utf8(&self.header[..self.header_len]).ok()?;
        let (key, size) = line.split_once(' ')?;
        if size == "gone" {
            let resource = WindowResource::parse_request_key(key)?;
            return (resource.owner == self.owner).then_some(ContentFrameStep::Gone(resource));
        }
        if size.is_empty() || size.starts_with('0') || !size.bytes().all(|byte| byte.is_ascii_digit()) { return None; }
        let size = size.parse::<usize>().ok()?;
        let page = WindowResourcePage::parse(key)?;
        if page.resource.owner != self.owner || size > WINDOW_RESOURCE_PAGE_BYTES + 3 || size > page.resource.bytes as usize { return None; }
        self.remaining = size;
        Some(ContentFrameStep::Page(page))
    }

    /// 🫗️ Gives one bounded body prefix to its authenticated paged checkpoint and retains unaccepted bytes.
    pub fn append(&mut self, frontier: PageFrontier, input: &str, checkpoint: &mut PagedPageCheckpoint, effect: &mut RetainedAllocationEffect<'_>) -> Result<(usize, RetainedCloneProgress), ValueError> {
        self.current(frontier)?;
        let page = self.page.ok_or_else(invalid)?;
        if self.end || checkpoint.frontier != frontier || checkpoint.initial_witness.begin(page).is_err() { return Err(invalid()); }
        let count = input.floor_char_boundary(input.len().min(self.remaining));
        if count == 0 {
            if !input.is_empty() { return Err(invalid()); }
            return Ok((0, RetainedCloneProgress::default()));
        }
        let metadata = size_of::<usize>() + size_of::<bool>();
        let grant = effect.grant();
        let Some(copy) = grant.maximum_copy_bytes.checked_sub(metadata) else { return Ok((0, RetainedCloneProgress::default())) };
        if !effect.performed(1)? { return Ok((0, RetainedCloneProgress::default())); }
        let child = RetainedCloneGrant { maximum_copy_bytes: copy, ..grant };
        let (written, mut progress) = checkpoint.append(frontier, &input[..count], &mut effect.nested(child))?;
        if written != 0 {
            self.remaining -= written;
            self.end = self.remaining == 0;
            progress.copied_bytes += metadata;
        }
        Ok((written, progress))
    }

    /// ✅️ Publishes a page boundary only after the ordered witness verifies the page.
    pub fn finish_page(&mut self, frontier: PageFrontier, checkpoint: &mut PagedPageCheckpoint, effect: &mut RetainedAllocationEffect<'_>) -> Result<(ContentFrameStep, RetainedCloneProgress), ValueError> {
        self.current(frontier)?;
        let page = self.page.ok_or_else(invalid)?;
        if !self.end || checkpoint.frontier != frontier || checkpoint.initial_witness.begin(page).is_err() { return Err(invalid()); }
        if !checkpoint.ready() {
            let step = checkpoint.finish(frontier, effect)?;
            return Ok((ContentFrameStep::Pending, match step { RetainedCloneStep::Progress(progress) | RetainedCloneStep::Complete(progress) => progress }));
        }
        let grant = effect.grant();
        let copied = size_of::<Option<WindowResourcePage>>() + size_of::<bool>();
        if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copied || !effect.performed(1)? { return Ok((ContentFrameStep::Pending, RetainedCloneProgress::default())); }
        self.page = None;
        self.end = false;
        Ok((ContentFrameStep::End, RetainedCloneProgress { copied_items: 1, copied_bytes: copied, ..Default::default() }))
    }

    /// 🚚️ Advances retained carrier leaves directly into authenticated checkpoint custody.
    fn advance_cursor(&mut self, frontier: PageFrontier, window: &str, cursor: &mut WorldResourceTextCursor, document: &UiDocumentTree, checkpoint: Option<&mut PagedPageCheckpoint>, effect: &mut RetainedAllocationEffect<'_>) -> Result<(ContentFrameStep, RetainedCloneProgress), ValueError> {
        self.current(frontier)?;
        if window.len() > ui_contract::UI_TEXT_MAX_BYTES { return Err(invalid()); }
        if !effect.performed((window.len() as u64).saturating_mul(2).saturating_add(1))? { return Ok((ContentFrameStep::Pending, RetainedCloneProgress::default())); }
        if !self.owns_source(frontier, window, cursor, document) { return Err(invalid()); }
        if self.end {
            return match checkpoint { Some(checkpoint) => self.finish_page(frontier, checkpoint, effect), None => Ok((ContentFrameStep::Pending, RetainedCloneProgress::default())) };
        }
        let grant = effect.grant();
        let metadata = size_of::<usize>();
        let Some(copy) = grant.maximum_copy_bytes.checked_sub(metadata) else { return Ok((ContentFrameStep::Pending, RetainedCloneProgress::default())) };
        if grant.maximum_items == 0 || grant.maximum_depth == 0 || !effect.performed(cursor.next_work())? { return Ok((ContentFrameStep::Pending, RetainedCloneProgress::default())); }
        let child = RetainedCloneGrant { maximum_copy_bytes: copy, ..grant };
        match cursor.step(document, child).map_err(|_| invalid())? {
            WorldResourceText::Advanced(progress) => Ok((ContentFrameStep::Pending, progress)),
            WorldResourceText::Pending => Ok((ContentFrameStep::Pending, RetainedCloneProgress::default())),
            WorldResourceText::End => { self.finish(frontier)?; Ok((ContentFrameStep::CarrierEnd, RetainedCloneProgress::default())) },
            WorldResourceText::Chunk(chunk) => {
                let remaining = chunk.get(self.cursor_offset..).ok_or_else(invalid)?;
                if remaining.is_empty() {
                    let Some(mut progress) = cursor.commit_chunk(document, child).map_err(|_| invalid())? else { return Ok((ContentFrameStep::Pending, RetainedCloneProgress::default())) };
                    self.cursor_offset = 0;
                    progress.copied_bytes += metadata;
                    return Ok((ContentFrameStep::Pending, progress));
                }
                let (used, event, mut progress) = if self.page.is_some() {
                    let Some(checkpoint) = checkpoint else { return Ok((ContentFrameStep::Pending, RetainedCloneProgress::default())) };
                    let (used, progress) = self.append(frontier, remaining, checkpoint, &mut effect.nested(child))?;
                    (used, ContentFrameStep::Pending, progress)
                } else {
                    self.step(frontier, remaining, &mut effect.nested(child))?
                };
                if used != 0 { self.cursor_offset += used; progress.copied_bytes += metadata; }
                Ok((event, progress))
            }
        }
    }

    /// 🛑️ Cancels this scan and marks its original partial checkpoint for funded retirement.
    pub fn cancel(&mut self, frontier: PageFrontier, checkpoint: Option<&mut PagedPageCheckpoint>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if self.frontier != frontier { return Err(invalid()); }
        if let Some(owner) = checkpoint.as_ref() {
            if owner.frontier != frontier { return Err(invalid()); }
            if let Some(page) = self.page {
                if owner.initial_witness.begin(page).is_err() { return Err(invalid()); }
            } else if !owner.ready() && !owner.terminal_is_empty() { return Err(invalid()); }
        }
        let grant = effect.grant();
        let copied = 2 * size_of::<bool>();
        if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copied || !effect.performed(1)? { return Ok(None); }
        if let Some(owner) = checkpoint { owner.cancel(); }
        self.failed = true;
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: copied, ..Default::default() }))
    }

    /// 🏁️ Refuses a truncated frame or a changed document owner.
    pub fn finish(&self, frontier: PageFrontier) -> Result<(), ValueError> {
        self.current(frontier)?;
        if self.header_len == 0 && self.page.is_none() && !self.end { Ok(()) } else { Err(invalid()) }
    }
}

/// 🧳️ One window-owned carrier reader retains its exact cursor and original page checkpoint.
pub struct ContentCarrierReader {
    scanner: ContentFrameScanner,
    cursor: WorldResourceTextCursor,
    checkpoint: Option<PagedPageCheckpoint>,
    bank: Option<super::bank::CandidateBank>,
    closing: bool,
    terminal: bool,
}

impl ContentCarrierReader {
    /// 🌱️ Transfers the original cursor only when its scanner and enclosing owner are both funded.
    pub fn birth(frontier: PageFrontier, window: &str, surface: &str, document: &UiDocumentTree, cursor: &mut Option<WorldResourceTextCursor>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if output.is_some() { return Err(invalid()); }
        let source = cursor.as_ref().ok_or_else(invalid)?;
        let grant = effect.grant();
        let copied = size_of::<Option<Self>>() + size_of::<Option<WorldResourceTextCursor>>();
        let Some(copy) = grant.maximum_copy_bytes.checked_sub(copied) else { return Ok(None) };
        if grant.maximum_items < 2 || grant.maximum_depth == 0 || !effect.performed(1)? { return Ok(None); }
        let child = RetainedCloneGrant { maximum_items: grant.maximum_items - 1, maximum_copy_bytes: copy, ..grant };
        let Some((scanner, mut progress)) = ContentFrameScanner::new_retained(frontier, source, document, window, surface, &mut effect.nested(child))? else { return Ok(None) };
        let cursor = cursor.take().ok_or_else(invalid)?;
        *output = Some(Self { scanner, cursor, checkpoint: None, bank: None, closing: false, terminal: false });
        progress.copied_items += 1;
        progress.copied_bytes += copied;
        Ok(Some(progress))
    }

    /// 🎟️ Moves the caller-authorized original bank into the pending page owner.
    pub fn open_page(&mut self, frontier: PageFrontier, bank: &mut Option<super::bank::CandidateBank>, window: &str, owner: &str, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let source = bank.as_ref().ok_or_else(invalid)?;
        if self.closing || self.terminal || self.checkpoint.is_some() || self.bank.is_some() || source.frontier() != frontier { return Err(invalid()); }
        let page = self.scanner.page(frontier)?.ok_or_else(invalid)?;
        if window.len() > ui_contract::UI_TEXT_MAX_BYTES || owner.len() > 2 * ui_contract::UI_TEXT_MAX_BYTES { return Err(invalid()); }
        let grant = effect.grant();
        let copied = size_of::<Option<PagedPageCheckpoint>>() + 2 * size_of::<Option<super::bank::CandidateBank>>();
        let work = (window.len() + owner.len() + self.scanner.surface.len()).saturating_mul(4).saturating_add(1) as u64;
        if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copied || !effect.performed(work)? { return Ok(None); }
        if self.scanner.window.as_str() != window || owner.strip_prefix(self.scanner.surface.as_str()).and_then(|suffix| suffix.strip_prefix('/')) != Some(WINDOW_RESOURCE_CONTENT_BODY_KEY) { return Err(invalid()); }
        let checkpoint = source.open_page(page, window, owner)?;
        self.bank = bank.take();
        self.checkpoint = Some(checkpoint);
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: copied, ..Default::default() }))
    }

    /// 🚚️ Advances only the owned cursor and page checkpoint.
    pub fn advance(&mut self, frontier: PageFrontier, window: &str, document: &UiDocumentTree, effect: &mut RetainedAllocationEffect<'_>) -> Result<(ContentFrameStep, RetainedCloneProgress), ValueError> {
        if self.closing || self.terminal { return Err(invalid()); }
        if self.checkpoint.is_some() && self.scanner.page(frontier)?.is_none() {
            if window.len() > ui_contract::UI_TEXT_MAX_BYTES { return Err(invalid()); }
            if !effect.performed((window.len() as u64).saturating_mul(2).saturating_add(1))? { return Ok((ContentFrameStep::Pending, RetainedCloneProgress::default())); }
            if !self.scanner.owns_source(frontier, window, &self.cursor, document) { return Err(invalid()); }
            return Ok((ContentFrameStep::Pending, RetainedCloneProgress::default()));
        }
        let grant = effect.grant();
        let Some(copy) = grant.maximum_copy_bytes.checked_sub(size_of::<bool>()) else { return Ok((ContentFrameStep::Pending, RetainedCloneProgress::default())) };
        if grant.maximum_items < 2 || grant.maximum_depth == 0 || !effect.performed(1)? { return Ok((ContentFrameStep::Pending, RetainedCloneProgress::default())); }
        let child = RetainedCloneGrant { maximum_items: grant.maximum_items - 1, maximum_copy_bytes: copy, ..grant };
        let (step, mut progress) = self.scanner.advance_cursor(frontier, window, &mut self.cursor, document, self.checkpoint.as_mut(), &mut effect.nested(child))?;
        if step == ContentFrameStep::CarrierEnd { self.terminal = true; progress.copied_items += 1; progress.copied_bytes += size_of::<bool>(); }
        Ok((step, progress))
    }

    /// 📥️ Deposits one witnessed page and returns the exact original bank owner.
    pub fn deposit(&mut self, frontier: PageFrontier, output: &mut Option<super::bank::CandidateBank>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if self.closing || self.terminal || output.is_some() || self.scanner.page(frontier)?.is_some() { return Err(invalid()); }
        let bank = self.bank.as_mut().ok_or_else(invalid)?;
        if bank.frontier() != frontier { return Err(invalid()); }
        let checkpoint = self.checkpoint.as_mut().ok_or_else(invalid)?;
        if checkpoint.terminal_is_empty() {
            let grant = effect.grant();
            let copied = size_of::<Option<PagedPageCheckpoint>>() + 2 * size_of::<Option<super::bank::CandidateBank>>();
            if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copied || !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            self.checkpoint = None;
            *output = self.bank.take();
            return Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: copied, ..Default::default() }));
        }
        match bank.append(frontier, checkpoint, effect)? {
            RetainedCloneStep::Progress(progress) | RetainedCloneStep::Complete(progress) => Ok(RetainedCloneStep::Progress(progress)),
        }
    }

    /// 🛑️ Cancels this reader and its original page checkpoint under one grant.
    pub fn cancel(&mut self, frontier: PageFrontier, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if self.scanner.frontier != frontier { return Err(invalid()); }
        if self.closing { return Ok(Some(RetainedCloneProgress::default())); }
        let grant = effect.grant();
        let copied = 2 * size_of::<bool>();
        let Some(copy) = grant.maximum_copy_bytes.checked_sub(copied) else { return Ok(None) };
        if grant.maximum_items < 2 || grant.maximum_depth == 0 || !effect.performed(1)? { return Ok(None); }
        let child = RetainedCloneGrant { maximum_items: grant.maximum_items - 1, maximum_copy_bytes: copy, ..grant };
        let Some(mut progress) = self.scanner.cancel(frontier, self.checkpoint.as_mut(), &mut effect.nested(child))? else { return Ok(None) };
        if let Some(bank) = self.bank.as_mut() { bank.cancel(); }
        self.closing = true;
        progress.copied_items += 1;
        progress.copied_bytes += copied;
        Ok(Some(progress))
    }

    /// ♻️ Returns one bounded turn of the original checkpoint's controlled retirement.
    pub fn close_page_step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<semio_framework_value::OriginalRetirementPoll>, ValueError> {
        if !self.closing { return Err(invalid()); }
        Ok(self.checkpoint.as_mut().map(|page| page.close_step(body, effect)))
    }

    /// ♻️ Returns one bounded turn of the original bank retirement.
    pub fn close_bank_step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<semio_framework_value::OriginalRetirementPoll>, ValueError> {
        if !self.closing { return Err(invalid()); }
        Ok(self.bank.as_mut().map(|bank| bank.close_step(body, effect)))
    }

    /// 🧹️ Drops the fixed owner only after its original checkpoint and bank are terminal-empty.
    pub fn close(owner: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let Some(reader) = owner.as_ref() else { return Ok(Some(RetainedCloneProgress::default())) };
        if !reader.closing && !reader.terminal { return Err(invalid()); }
        if reader.checkpoint.as_ref().is_some_and(|page| !page.terminal_is_empty()) || reader.bank.as_ref().is_some_and(|bank| !bank.terminal_is_empty()) { return Ok(None); }
        let grant = effect.grant();
        let copied = size_of::<Option<Self>>();
        if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copied || !effect.performed(1)? { return Ok(None); }
        *owner = None;
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: copied, ..Default::default() }))
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
