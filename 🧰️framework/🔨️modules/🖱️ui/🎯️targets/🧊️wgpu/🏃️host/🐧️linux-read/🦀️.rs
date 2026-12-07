//! 🐧️ Bounded X11 selection receiver protocol, independent of the platform connection.

#[path = "🪟️focus.rs"]
pub mod focus;

#[cfg(unix)]
#[path = "🖥️display.rs"]
pub mod display;

#[path = "🎯️focused.rs"]
pub mod focused;

#[cfg(unix)]
#[path = "🧮️x11-wire.rs"]
pub mod wire;

#[path = "🔌️adapter.rs"]
pub mod adapter;

/// 🪪️ Identifies the source operation and generation that owns one requestor.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RequestId { pub operation: u64, pub generation: u64 }

/// 🧭️ A platform adapter executes one action before supplying the corresponding event.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
    ConvertUtf8Selection,
    ReadProperty { offset_32: u32, length_32: u32 },
    DeleteProperty,
    Wait,
    Complete,
    Close,
}

/// ⚠️ Protocol, authority, resource or data failure; empty text is a successful completion.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Failure { Stale, Cancelled, Deadline, Unavailable, OwnerChanged, Protocol, Oversize, InvalidUtf8, Closed }

/// 📨️ Bounded, normalized X11 responses from the requestor's own connection.
/// The adapter must reject unmatched requestor/selection/property atoms, non-UTF8_STRING
/// text or non-8-bit text format, and malformed INCR headers before emitting these events.
/// Only matching `PropertyNewValue` notifications may become `PropertyNotify`.
pub enum Event<'a> {
    SelectionNotify { available: bool },
    Incremental { minimum_bytes: u32 },
    Text { bytes: &'a [u8], bytes_after: u32 },
    PropertyNotify,
    PropertyDeleted,
    Tick,
    OwnerChanged,
    Cancel,
}

/// 📤️ The caller must stage emitted bytes privately until `Complete` and discard them on failure.
pub struct Turn<'a> { pub bytes: &'a [u8], pub action: Action }

#[derive(Clone, Copy, Eq, PartialEq)]
enum Phase { Selection, InitialProperty, NormalProperty, IncrementalWait, IncrementalProperty, Finishing, Complete, Failed, Closed }

/// 🧵️ Holds only fixed metadata; the adapter owns the window, connection and temporary property.
pub struct X11Transfer {
    id: RequestId,
    deadline: u64,
    limit: usize,
    received: usize,
    offset_32: u32,
    remaining_utf8: u8,
    next_min: u8,
    next_max: u8,
    phase: Phase,
}

impl X11Transfer {
    pub(crate) fn awaiting_final_deletion(&self) -> bool { self.phase == Phase::Finishing }
    pub(crate) fn awaiting_property_notify(&self) -> bool { self.phase == Phase::IncrementalWait }
    /// 🌱️ The adapter must request `CLIPBOARD` using exactly the `UTF8_STRING` target.
    pub fn new(id: RequestId, deadline: u64, limit: usize) -> (Self, Action) {
        (Self { id, deadline, limit, received: 0, offset_32: 0, remaining_utf8: 0, next_min: 0x80, next_max: 0xbf, phase: Phase::Selection }, Action::ConvertUtf8Selection)
    }
    fn fail<T>(&mut self, failure: Failure) -> Result<T, Failure> { self.phase = Phase::Failed; Err(failure) }
    fn utf8(&mut self, bytes: &[u8]) -> bool {
        for &byte in bytes {
            if self.remaining_utf8 > 0 {
                if byte < self.next_min || byte > self.next_max { return false; }
                self.remaining_utf8 -= 1;
                self.next_min = 0x80;
                self.next_max = 0xbf;
            } else {
                match byte {
                    0..=0x7f => {},
                    0xc2..=0xdf => self.remaining_utf8 = 1,
                    0xe0 => { self.remaining_utf8 = 2; self.next_min = 0xa0; },
                    0xe1..=0xec | 0xee..=0xef => self.remaining_utf8 = 2,
                    0xed => { self.remaining_utf8 = 2; self.next_max = 0x9f; },
                    0xf0 => { self.remaining_utf8 = 3; self.next_min = 0x90; },
                    0xf1..=0xf3 => self.remaining_utf8 = 3,
                    0xf4 => { self.remaining_utf8 = 3; self.next_max = 0x8f; },
                    _ => return false,
                }
            }
        }
        true
    }
    fn read(&self) -> Action { Action::ReadProperty { offset_32: self.offset_32, length_32: 1024 } }
    /// ⏩️ Processes one matching selection or property event; data slices are borrowed only for this turn.
    pub fn advance<'a>(&mut self, id: RequestId, now: u64, event: Event<'a>) -> Result<Turn<'a>, Failure> {
        if id != self.id { return Err(Failure::Stale); }
        if self.phase == Phase::Closed { return Err(Failure::Closed); }
        if self.phase == Phase::Failed || self.phase == Phase::Complete { return Err(Failure::Protocol); }
        if matches!(event, Event::Cancel) { return self.fail(Failure::Cancelled); }
        if now >= self.deadline { return self.fail(Failure::Deadline); }
        if matches!(event, Event::OwnerChanged) { return self.fail(Failure::OwnerChanged); }
        if matches!(event, Event::Tick) { return Ok(Turn { bytes: &[], action: Action::Wait }); }
        let empty = &[];
        match (self.phase, event) {
            (Phase::Selection, Event::SelectionNotify { available: false }) => self.fail(Failure::Unavailable),
            (Phase::Selection, Event::SelectionNotify { available: true }) => { self.phase = Phase::InitialProperty; Ok(Turn { bytes: empty, action: self.read() }) },
            (Phase::InitialProperty, Event::Incremental { minimum_bytes }) => {
                if minimum_bytes as usize > self.limit { return self.fail(Failure::Oversize); }
                self.phase = Phase::IncrementalWait;
                Ok(Turn { bytes: empty, action: Action::DeleteProperty })
            },
            (Phase::IncrementalWait, Event::PropertyNotify) => { self.phase = Phase::IncrementalProperty; self.offset_32 = 0; Ok(Turn { bytes: empty, action: self.read() }) },
            (Phase::Finishing, Event::PropertyDeleted) => { self.phase = Phase::Complete; Ok(Turn { bytes: empty, action: Action::Complete }) },
            (phase @ (Phase::InitialProperty | Phase::NormalProperty | Phase::IncrementalProperty), Event::Text { bytes, bytes_after }) => {
                if bytes.len() > 4096 || (bytes_after != 0 && (bytes.is_empty() || bytes.len() % 4 != 0)) { return self.fail(Failure::Protocol); }
                let Some(total) = self.received.checked_add(bytes.len()) else { return self.fail(Failure::Oversize); };
                if total > self.limit || bytes_after as usize > self.limit - total { return self.fail(Failure::Oversize); }
                if !self.utf8(bytes) { return self.fail(Failure::InvalidUtf8); }
                self.received = total;
                let action = if bytes_after != 0 {
                    let Some(offset) = self.offset_32.checked_add((bytes.len() / 4) as u32) else { return self.fail(Failure::Protocol); };
                    self.offset_32 = offset;
                    self.phase = if phase == Phase::IncrementalProperty { Phase::IncrementalProperty } else { Phase::NormalProperty };
                    self.read()
                } else if phase == Phase::IncrementalProperty && !bytes.is_empty() {
                    self.phase = Phase::IncrementalWait;
                    Action::DeleteProperty
                } else {
                    if self.remaining_utf8 != 0 { return self.fail(Failure::InvalidUtf8); }
                    self.phase = Phase::Finishing;
                    Action::DeleteProperty
                };
                Ok(Turn { bytes, action })
            },
            _ => self.fail(Failure::Protocol),
        }
    }
    /// 🧹️ Requests exactly one adapter-owned property/window/connection teardown.
    pub fn close(&mut self, id: RequestId) -> Result<Option<Action>, Failure> {
        if id != self.id { return Err(Failure::Stale); }
        if self.phase == Phase::Closed { return Ok(None); }
        self.phase = Phase::Closed;
        Ok(Some(Action::Close))
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
