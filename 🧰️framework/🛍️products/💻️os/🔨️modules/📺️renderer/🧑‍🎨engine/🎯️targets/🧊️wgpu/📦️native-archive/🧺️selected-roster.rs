//! 🧺️ Paid native selected-file roster capture and bounded descriptor reads.
use std::{fs::{File, Metadata}, io::Read, path::{Component, Path, PathBuf}};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand};

const MAX_FILES: usize = 64;
const MAX_BYTES: u64 = 8 * 1024 * 1024;
const MAX_TURN: usize = 64 * 1024;

/// 🪪️ Exact binding and operation identity supplied by the admitting native host.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NativeSelectionOwner {
    pub plugin: String, pub app: String, pub instance: u32, pub window: String, pub window_generation: u64,
    pub controller: String, pub action: String, pub actor_uri: String, pub document_key: String,
    pub binding_generation: u64, pub actor_generation: u64, pub document: String,
    pub operation: u64, pub operation_generation: u64, pub pick_sequence: String,
}

/// 🔐️ Host-owned liveness for the captured binding, operation, window and pick.
pub trait NativeSelectionWitness {
    fn is_current(&self, owner: &NativeSelectionOwner) -> bool;
}

/// 📄️ One explicitly chosen path and its literal relative graph name.
pub struct NativeSelectedMember { pub path: PathBuf, pub name: String }

/// 📥️ A caller-owned donor; no path is opened while admission is refused.
pub struct NativeSelectionInput<W> {
    pub owner: NativeSelectionOwner, pub witness: W, pub root: PathBuf,
    pub members: Vec<NativeSelectedMember>, pub maximum_bytes: u64,
}

/// 🚫️ Refusal never establishes source custody or a committed import.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NativeSelectionError { Invalid, TooLarge, Cancelled, Changed, Io, Funding }

/// 🧾️ One funded turn; bytes returned by a read must be staged by the caller before reuse.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NativeSelectionStep {
    Opened { member: usize },
    Read { member: usize, offset: u64, length: usize, member_complete: bool },
}

/// 🧮️ The physical receipt and exact roster step of one funded turn.
pub struct NativeSelectionTurn { pub step: NativeSelectionStep, pub progress: RetainedCloneProgress }

/// 🗂️ Holds the exact selected descriptor set until the host stages or abandons it.
pub struct NativeSelectedRoster<W> {
    input: NativeSelectionInput<W>, files: [Option<File>; MAX_FILES], metadata: [Option<Metadata>; MAX_FILES],
    opening: usize, reading: usize, offset: u64, total: u64, terminal: bool, last_progress: RetainedCloneProgress,
}

fn path_name_valid(name: &str) -> bool {
    if name.is_empty() || name.len() > 1024 || name.encode_utf16().count() > 256 || name.starts_with('/') || name.chars().any(|c| c.is_control() || "\\:*?\"<>|".contains(c)) { return false; }
    name.split('/').all(|part| {
        let stem = part.split('.').next().unwrap_or_default();
        let bytes = stem.as_bytes();
        let reserved = ["con", "prn", "aux", "nul"].iter().any(|name| stem.eq_ignore_ascii_case(name)) || (bytes.len() == 4 && (bytes[..3].eq_ignore_ascii_case(b"com") || bytes[..3].eq_ignore_ascii_case(b"lpt")) && matches!(bytes[3], b'1'..=b'9'));
        !part.is_empty() && part != "." && part != ".." && !part.ends_with('.') && !part.ends_with(' ') && !reserved
    })
}
fn selected_under(root: &Path, path: &Path, name: &str) -> bool {
    let Ok(relative) = path.strip_prefix(root) else { return false };
    let mut names = name.split('/');
    for component in relative.components() {
        let Component::Normal(value) = component else { return false };
        if value.to_str() != names.next() { return false; }
    }
    names.next().is_none()
}
fn valid_input<W: NativeSelectionWitness>(input: &NativeSelectionInput<W>) -> bool {
    let owner = &input.owner;
    if !input.root.is_absolute() || input.root.as_os_str().len() > 1024 || input.members.is_empty() || input.members.len() > MAX_FILES || input.maximum_bytes == 0 || input.maximum_bytes > MAX_BYTES
        || [&owner.plugin, &owner.app, &owner.window, &owner.controller, &owner.action, &owner.actor_uri, &owner.document_key, &owner.document, &owner.pick_sequence].iter().any(|text| text.is_empty() || text.len() > 256)
        || !input.witness.is_current(owner) { return false; }
    for (index, member) in input.members.iter().enumerate() {
        if member.path.as_os_str().len() > 1024 || !path_name_valid(&member.name) || !selected_under(&input.root, &member.path, &member.name)
            || input.members[..index].iter().any(|prior| prior.name == member.name) { return false; }
    }
    true
}
fn paid(effect: &mut RetainedAllocationEffect<'_>, demand: RetirementDemand, work: u64) -> Result<bool, NativeSelectionError> {
    effect.funds(demand, work).map_err(|_| NativeSelectionError::Funding)
}
fn performed(effect: &mut RetainedAllocationEffect<'_>, work: u64) -> Result<(), NativeSelectionError> {
    if effect.performed(work).map_err(|_| NativeSelectionError::Funding)? { Ok(()) } else { Err(NativeSelectionError::Funding) }
}
fn scrub(output: &mut [u8], count: usize, effect: &mut RetainedAllocationEffect<'_>, progress: &mut RetainedCloneProgress) -> Result<(), NativeSelectionError> {
    output[..count].fill(0); progress.copied_items = 1; progress.copied_bytes = progress.copied_bytes.saturating_add(count);
    performed(effect, count as u64)
}
fn unchanged(before: &Metadata, after: &Metadata) -> bool {
    before.is_file() && after.is_file() && before.len() == after.len() && before.modified().ok() == after.modified().ok()
}

impl<W: NativeSelectionWitness> NativeSelectedRoster<W> {
    /// 📥️ Moves the original donor only after its full admission quote is funded and its exact witness is current.
    pub fn admit(input: &mut Option<NativeSelectionInput<W>>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Self, RetainedCloneProgress)>, NativeSelectionError> {
        let donor = input.as_ref().ok_or(NativeSelectionError::Invalid)?;
        let count = donor.members.len();
        if count == 0 || count > MAX_FILES { return Err(NativeSelectionError::Invalid); }
        let work = 1;
        let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Self>(), depth: 1, ..Default::default() };
        if !paid(effect, demand, work)? { return Ok(None); }
        performed(effect, work)?;
        if !valid_input(donor) { return Err(NativeSelectionError::Invalid); }
        let input = input.take().ok_or(NativeSelectionError::Invalid)?;
        Ok(Some((Self { input, files: std::array::from_fn(|_| None), metadata: std::array::from_fn(|_| None), opening: 0, reading: 0, offset: 0, total: 0, terminal: false, last_progress: RetainedCloneProgress::default() }, RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<Self>(), ..Default::default() })))
    }

    /// 🪪️ Borrows the immutable owner captured with the selected descriptors.
    pub fn owner(&self) -> &NativeSelectionOwner { &self.input.owner }
    /// 🏷️ Borrows a selected literal graph name by its roster position.
    pub fn name(&self, index: usize) -> Option<&str> { self.input.members.get(index).map(|member| member.name.as_str()) }
    /// 🧾️ Reports the physical receipt even if the latest turn failed.
    pub fn last_progress(&self) -> RetainedCloneProgress { self.last_progress }
    /// ✅️ All selected descriptors reached EOF under the current witness.
    pub fn is_complete(&self) -> bool { !self.terminal && self.reading == self.input.members.len() && self.input.witness.is_current(&self.input.owner) }

    /// 🪜️ Opens one selected handle or reads at most 64 KiB into caller-owned space under one real effect.
    pub fn advance(&mut self, output: &mut [u8], effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<NativeSelectionTurn>, NativeSelectionError> {
        self.last_progress = RetainedCloneProgress::default();
        if self.terminal { return Err(NativeSelectionError::Cancelled); }
        if !self.input.witness.is_current(&self.input.owner) { self.terminal = true; return Err(NativeSelectionError::Cancelled); }
        if self.opening < self.input.members.len() {
            let index = self.opening;
            let demand = RetirementDemand { copy_bytes: std::mem::size_of::<File>() + std::mem::size_of::<Metadata>(), depth: 1, ..Default::default() };
            if !paid(effect, demand, 1)? { return Ok(None); }
            performed(effect, 1)?;
            let file = match super::native_regular_file::open_regular_read(&self.input.members[index].path) { Ok(file) => file, Err(_) => { self.terminal = true; return Err(NativeSelectionError::Io); } };
            let metadata = match file.metadata() { Ok(metadata) => metadata, Err(_) => { self.terminal = true; return Err(NativeSelectionError::Io); } };
            let Some(total) = self.total.checked_add(metadata.len()).and_then(|n| n.checked_add(self.input.members[index].name.len() as u64)) else { self.terminal = true; return Err(NativeSelectionError::TooLarge); };
            if total > self.input.maximum_bytes { self.terminal = true; return Err(NativeSelectionError::TooLarge); }
            if !self.input.witness.is_current(&self.input.owner) { self.terminal = true; return Err(NativeSelectionError::Cancelled); }
            self.files[index] = Some(file); self.metadata[index] = Some(metadata); self.total = total; self.opening += 1;
            self.last_progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
            return Ok(Some(NativeSelectionTurn { step: NativeSelectionStep::Opened { member: index }, progress: self.last_progress }));
        }
        if self.reading == self.input.members.len() { return Ok(None); }
        let index = self.reading;
        let before = self.metadata[index].as_ref().ok_or(NativeSelectionError::Invalid)?;
        let remaining = before.len().checked_sub(self.offset).ok_or(NativeSelectionError::Changed)?;
        let limit = output.len().min(MAX_TURN).min(remaining as usize);
        if remaining > 0 && limit == 0 { return Err(NativeSelectionError::Invalid); }
        let demand = RetirementDemand { copy_bytes: limit * 2, depth: 1, ..Default::default() };
        if !paid(effect, demand, limit as u64 * 2 + 1)? { return Ok(None); }
        let file = self.files[index].as_mut().ok_or(NativeSelectionError::Invalid)?;
        let read = if remaining == 0 { Ok(0) } else { file.read(&mut output[..limit]) };
        let count = read.as_ref().copied().unwrap_or(0);
        self.last_progress = RetainedCloneProgress { copied_items: 1, copied_bytes: count, ..Default::default() };
        if let Err(error) = performed(effect, count as u64 + 1) { output[..count].fill(0); self.last_progress.copied_bytes += count; self.terminal = true; return Err(error); }
        if !self.input.witness.is_current(&self.input.owner) { self.terminal = true; scrub(output, count, effect, &mut self.last_progress)?; return Err(NativeSelectionError::Cancelled); }
        let count = match read { Ok(count) => count, Err(_) => { self.terminal = true; scrub(output, limit, effect, &mut self.last_progress)?; return Err(NativeSelectionError::Io); } };
        if remaining > 0 && count == 0 { self.terminal = true; return Err(NativeSelectionError::Changed); }
        let after = match file.metadata() { Ok(after) => after, Err(_) => { self.terminal = true; scrub(output, count, effect, &mut self.last_progress)?; return Err(NativeSelectionError::Io); } };
        if !unchanged(before, &after) { self.terminal = true; scrub(output, count, effect, &mut self.last_progress)?; return Err(NativeSelectionError::Changed); }
        if !self.input.witness.is_current(&self.input.owner) { output[..count].fill(0); self.terminal = true; return Err(NativeSelectionError::Cancelled); }
        let offset = self.offset;
        self.offset += count as u64;
        let member_complete = self.offset == before.len();
        if member_complete { self.reading += 1; self.offset = 0; }
        Ok(Some(NativeSelectionTurn { step: NativeSelectionStep::Read { member: index, offset, length: count, member_complete }, progress: self.last_progress }))
    }
}

#[cfg(test)]
#[path = "🧪️selected-roster/🦀️.rs"]
mod tests;
