//! 📣️ Event kinds and payload builder of the board model: the event capacities, event kinds, pointer offsets, gesture motion, event faults, owned events, the payload builder and the event reservations. See [`super`].

use super::*;

pub const BOARD_EVENT_ITEM_CAPACITY: usize = 256;

pub const BOARD_EVENT_BYTE_CAPACITY: usize = 256 * 1024;

pub const BOARD_EVENT_PAYLOAD_BYTE_CAPACITY: usize = 16 * 1024;

pub const BOARD_EVENT_KEY_BYTE_CAPACITY: usize = 256;

const BOARD_RETAINED_SELECTION_WIRE_BYTE_CAPACITY: usize = 512 * 1024;

const BOARD_SELECT_EXTENDED_BYTE_CAPACITY: usize = 2 * (BOARD_DESCRIPTOR_BYTE_CAPACITY * 6 + BOARD_DESCRIPTOR_ITEM_CAPACITY * 3) + 1024;

/// 🏷️ Every row kind the board engine publishes. `NodeMove` and `TransformPreview` are live-preview
/// frames hosts mirror into sibling panes and never dispatch; a finished pointer gesture is ONE `Gesture`
/// record (drag, rotate), riding one batch with the `select` row its press staged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoardEventKind {
    Camera,
    NodeMove,
    TransformPreview,
    Gesture,
    Select,
    Preselect,
    PreselectCancel,
    Hover,
    BrushPreview,
    BrushCandidates,
    BrushPlace,
    LinkCompatibleNodes,
    LinkTargetRing,
    EdgeCreate,
    EdgeDelete,
    NodeDelete,
    IndirectConnect,
    ProximityConnect,
    RegionCreate,
    RegionResize,
}

impl BoardEventKind {
    pub const ALL: [Self; 20] = [
        Self::Camera,
        Self::NodeMove,
        Self::TransformPreview,
        Self::Gesture,
        Self::Select,
        Self::Preselect,
        Self::PreselectCancel,
        Self::Hover,
        Self::BrushPreview,
        Self::BrushCandidates,
        Self::BrushPlace,
        Self::LinkCompatibleNodes,
        Self::LinkTargetRing,
        Self::EdgeCreate,
        Self::EdgeDelete,
        Self::NodeDelete,
        Self::IndirectConnect,
        Self::ProximityConnect,
        Self::RegionCreate,
        Self::RegionResize,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Camera => "camera",
            Self::NodeMove => "nodeMove",
            Self::TransformPreview => "transformPreview",
            Self::Gesture => "gesture",
            Self::Select => "select",
            Self::Preselect => "preselect",
            Self::PreselectCancel => "preselectCancel",
            Self::Hover => "hover",
            Self::BrushPreview => "brushPreview",
            Self::BrushCandidates => "brushCandidates",
            Self::BrushPlace => "brushPlace",
            Self::LinkCompatibleNodes => "linkCompatibleNodes",
            Self::LinkTargetRing => "linkTargetRing",
            Self::EdgeCreate => "edgeCreate",
            Self::EdgeDelete => "edgeDelete",
            Self::NodeDelete => "nodeDelete",
            Self::IndirectConnect => "indirectConnect",
            Self::ProximityConnect => "proximityConnect",
            Self::RegionCreate => "regionCreate",
            Self::RegionResize => "regionResize",
        }
    }

    /// 🔎️ The kind a row `name` spells, `None` for a name the engine never publishes.
    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.name() == name)
    }
}

/// ✂️ A drag offset measured from pointer input, as the shortest decimal of its f32 value. Pointer coordinates
/// arrive with f32 precision, so every f64 digit below it is representation noise — an 80 px drag reading
/// `80.00003051757813` — that must never become a stored mutation input. A rotation keeps its f64 angle: a snapped
/// angle is an exact multiple whose narrowing would move every orbit off its exact pose.
pub fn board_pointer_offset(value: f64) -> f64 {
    let narrowed = value as f32;
    if !narrowed.is_finite() {
        return value;
    }
    narrowed.to_string().parse().unwrap_or(value)
}

/// 🎬️ What one released pointer gesture did, in its record's own terms: a drag by one offset, or a
/// rotation by `angle` radians (counter-clockwise) about `pivot`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BoardGestureMotion {
    Drag { dx: f64, dy: f64 },
    Rotate { pivot: Point, angle: f64 },
}

#[derive(Debug, PartialEq, Eq)]
pub enum BoardEventFault {
    ItemCredits,
    ByteCredits,
    KeyCredits,
    Schema,
}

#[derive(Debug)]
pub struct BoardOwnedEvent {
    pub kind: BoardEventKind,
    pub payload: Box<[u8; BOARD_EVENT_PAYLOAD_BYTE_CAPACITY]>,
    pub(super) payload_len: u16,
    pub(super) extended_payload: Option<String>,
    pub key: [u8; BOARD_EVENT_KEY_BYTE_CAPACITY],
    pub(super) key_len: u16,
}

pub struct BoardPayloadBuilder {
    pub bytes: Box<[u8; BOARD_EVENT_PAYLOAD_BYTE_CAPACITY]>,
    pub len: u16,
    extended: Option<String>,
    byte_limit: usize,
}

impl BoardPayloadBuilder {
    pub fn new() -> Self {
        Self { bytes: Box::new([0; BOARD_EVENT_PAYLOAD_BYTE_CAPACITY]), len: 0, extended: None, byte_limit: BOARD_EVENT_PAYLOAD_BYTE_CAPACITY }
    }

    pub(super) fn selection() -> Self {
        let mut builder = Self::new();
        builder.byte_limit = BOARD_SELECT_EXTENDED_BYTE_CAPACITY;
        builder
    }

    /// 📦️ Encodes one complete retained Board selection within the native input byte budget.
    pub fn retained_selection(ids: &BTreeSet<String>, anchor: &BTreeSet<String>, merge: bool) -> Result<String, BoardEventFault> {
        let removed = || merge.then(|| anchor.difference(ids)).into_iter().flatten();
        let count = ids.len().checked_add(removed().count()).ok_or(BoardEventFault::ItemCredits)?;
        if count > BOARD_DESCRIPTOR_ITEM_CAPACITY || anchor.len() > BOARD_DESCRIPTOR_ITEM_CAPACITY {
            return Err(BoardEventFault::ItemCredits);
        }
        let bytes = ids.iter().chain(removed()).try_fold(0usize, |total, id| total.checked_add(id.len())).ok_or(BoardEventFault::ByteCredits)?;
        if bytes > BOARD_DESCRIPTOR_BYTE_CAPACITY {
            return Err(BoardEventFault::ByteCredits);
        }
        if ids.contains("") || anchor.contains("") {
            return Err(BoardEventFault::Schema);
        }
        let mut payload = Self::new();
        payload.byte_limit = BOARD_RETAINED_SELECTION_WIRE_BYTE_CAPACITY;
        payload.raw(if merge { "{\"mode\":\"delta\",\"ids\":" } else { "{\"mode\":\"replace\",\"ids\":" })?;
        payload.string_array(ids.iter().map(String::as_str))?;
        if merge {
            payload.raw(",\"removedIds\":")?;
            payload.string_array(removed().map(String::as_str))?;
            payload.raw(",\"anchorOrdinals\":[")?;
            let mut first = true;
            for (index, _) in ids.iter().enumerate().filter(|(_, id)| anchor.contains(*id)) {
                if !first {
                    payload.raw(",")?;
                }
                first = false;
                payload.usize(index)?;
            }
            payload.raw("]")?;
        }
        payload.raw("}")?;
        if let Some(value) = payload.extended {
            return Ok(value);
        }
        std::str::from_utf8(&payload.bytes[..usize::from(payload.len)]).map(str::to_owned).map_err(|_| BoardEventFault::Schema)
    }

    pub fn raw(&mut self, value: &str) -> Result<(), BoardEventFault> {
        if let Some(extended) = self.extended.as_mut() {
            let end = extended.len().checked_add(value.len()).filter(|end| *end <= self.byte_limit).ok_or(BoardEventFault::ByteCredits)?;
            if end > extended.capacity() {
                let target = end.max(extended.capacity().saturating_mul(2)).min(self.byte_limit);
                extended.try_reserve_exact(target - extended.len()).map_err(|_| BoardEventFault::ByteCredits)?;
                if extended.capacity() > self.byte_limit { return Err(BoardEventFault::ByteCredits); }
            }
            extended.push_str(value);
            return Ok(());
        }
        let start = usize::from(self.len);
        let end = start.checked_add(value.len()).ok_or(BoardEventFault::ByteCredits)?;
        if end > BOARD_EVENT_PAYLOAD_BYTE_CAPACITY {
            if end > self.byte_limit { return Err(BoardEventFault::ByteCredits); }
            let prefix = std::str::from_utf8(&self.bytes[..start]).map_err(|_| BoardEventFault::Schema)?;
            let mut extended = String::new();
            extended.try_reserve_exact(end).map_err(|_| BoardEventFault::ByteCredits)?;
            if extended.capacity() > self.byte_limit { return Err(BoardEventFault::ByteCredits); }
            extended.push_str(prefix);
            extended.push_str(value);
            self.extended = Some(extended);
            return Ok(());
        }
        self.bytes[start..end].copy_from_slice(value.as_bytes());
        self.len = end as u16;
        Ok(())
    }

    pub fn string(&mut self, value: &str) -> Result<(), BoardEventFault> {
        self.raw("\"")?;
        let mut start = 0;
        for (index, byte) in value.bytes().enumerate().filter(|(_, byte)| *byte <= 0x1f || matches!(*byte, b'"' | b'\\')) {
            self.raw(&value[start..index])?;
            match byte {
                b'"' => self.raw("\\\"")?,
                b'\\' => self.raw("\\\\")?,
                b'\n' => self.raw("\\n")?,
                b'\r' => self.raw("\\r")?,
                b'\t' => self.raw("\\t")?,
                byte => self.raw(&format!("\\u{byte:04x}"))?,
            }
            start = index + 1;
        }
        self.raw(&value[start..])?;
        self.raw("\"")
    }

    pub(super) fn string_array<'a>(&mut self, values: impl IntoIterator<Item = &'a str>) -> Result<(), BoardEventFault> {
        self.raw("[")?;
        let mut first = true;
        for value in values {
            if !first {
                self.raw(",")?;
            }
            first = false;
            self.string(value)?;
        }
        self.raw("]")
    }

    pub fn number(&mut self, value: f64) -> Result<(), BoardEventFault> {
        if !value.is_finite() {
            return Err(BoardEventFault::Schema);
        }
        self.raw(&value.to_string())
    }

    pub fn usize(&mut self, value: usize) -> Result<(), BoardEventFault> {
        self.raw(&value.to_string())
    }

    pub(super) fn boolean(&mut self, value: bool) -> Result<(), BoardEventFault> {
        self.raw(if value { "true" } else { "false" })
    }

    pub fn finish(self, kind: BoardEventKind, key: Option<&str>) -> Result<BoardOwnedEvent, BoardEventFault> {
        if let Some(extended_payload) = self.extended {
            if kind != BoardEventKind::Select { return Err(BoardEventFault::Schema); }
            let key = key.unwrap_or_default();
            if key.len() > BOARD_EVENT_KEY_BYTE_CAPACITY { return Err(BoardEventFault::KeyCredits); }
            let mut event = BoardOwnedEvent { kind, payload: self.bytes, payload_len: self.len, extended_payload: Some(extended_payload), key: [0; BOARD_EVENT_KEY_BYTE_CAPACITY], key_len: key.len() as u16 };
            event.key[..key.len()].copy_from_slice(key.as_bytes());
            return Ok(event);
        }
        let payload = std::str::from_utf8(&self.bytes[..usize::from(self.len)]).map_err(|_| BoardEventFault::Schema)?;
        BoardOwnedEvent::from_payload(kind, payload, key)
    }

    pub fn finish_owned(self, kind: BoardEventKind) -> BoardOwnedEvent {
        BoardOwnedEvent { kind, payload: self.bytes, payload_len: self.len, extended_payload: self.extended, key: [0; BOARD_EVENT_KEY_BYTE_CAPACITY], key_len: 0 }
    }
}

pub struct BoardEventReservation {
    pub(super) expected_len: u16,
    pub(super) expected_bytes: usize,
    pub event: Option<BoardOwnedEvent>,
}

const BOARD_EVENT_BATCH_CAPACITY: usize = 4;

pub struct BoardEventBatchReservation {
    pub(super) expected_len: u16,
    pub(super) expected_bytes: usize,
    pub events: [Option<BoardOwnedEvent>; BOARD_EVENT_BATCH_CAPACITY],
    pub len: u8,
    pub cursor: u8,
}

impl BoardEventBatchReservation {
    pub fn one(event: BoardOwnedEvent) -> Self {
        let mut events = std::array::from_fn(|_| None);
        events[0] = Some(event);
        Self { expected_len: 0, expected_bytes: 0, events, len: 1, cursor: 0 }
    }

    #[expect(clippy::result_large_err, reason = "Refusal returns the exact event, reservation, placement or checkpoint without allocating outside the bounded operation.")]
    pub fn push(&mut self, event: BoardOwnedEvent) -> Result<(), BoardOwnedEvent> {
        let index = usize::from(self.len);
        if index == BOARD_EVENT_BATCH_CAPACITY {
            return Err(event);
        }
        self.events[index] = Some(event);
        self.len += 1;
        Ok(())
    }

    pub fn owned_bytes(&self) -> Option<usize> {
        self.events[usize::from(self.cursor)..usize::from(self.len)].iter().try_fold(0usize, |bytes, event| bytes.checked_add(event.as_ref()?.owned_bytes()))
    }

    pub fn peek(&self) -> Option<&BoardOwnedEvent> {
        self.events.get(usize::from(self.cursor))?.as_ref()
    }

    pub fn pop(&mut self) -> Option<BoardOwnedEvent> {
        if self.cursor == self.len {
            return None;
        }
        let event = self.events[usize::from(self.cursor)].take();
        self.cursor += 1;
        event
    }

    pub fn is_empty(&self) -> bool {
        self.cursor == self.len
    }
}
