//! 🎛️ Platform event normalization — the layer that stops native and browser SDK types from
//! leaking upward. A caller in `🦀️window.rs` (same crate) feeds this module the raw pieces of a
//! platform event; this module hands back `ui_render`'s own multi-pointer, physical/logical-key
//! vocabulary (`ui_render::dispatch::DispatchEvent` and friends). Nothing above `ui_host` ever names
//! a platform SDK type — a product/runtime crate consuming [`crate::window::WindowDelegate`]
//! only ever sees the types re-exported from here.
//!
//! Every function below takes primitives or `winit`/web values *by value or reference* and returns a
//! plain-data normalized type — deliberately not a whole `winit::event::KeyEvent`/`WindowEvent`,
//! several of whose fields are `pub(crate)` in `winit` 0.30 and cannot be constructed outside it. That
//! split is also what keeps every mapping in this file unit-testable without a real window: construct
//! a `winit::keyboard::PhysicalKey`, a `winit::event::Touch`, a `ModifiersState` bitflag directly, and
//! call the pure function.
//!
//! Ported mappings (`modifiers_from_winit`, mouse-button and wheel-delta handling) come from
//! `wgpu-old`'s `🎯️targets/🧊️wgpu/🦀️host.rs::modifiers_from_winit`/`dispatch_window_event` — real
//! mappings carried over verbatim, not reinvented — generalized to multi-pointer and to the browser's
//! own delta-mode/pointerType vocabulary alongside winit's.
//!
//! 🚫️async: every fn below is plain sync per ruling U1 — normalization never suspends. See ticket
//! 26/08/20 📌️important.md.

#[cfg(not(target_arch = "wasm32"))]
use std::collections::HashMap;

use semio_framework_abi::{AbiErrorCode, AbiEvent, AbiHandle};
#[cfg(not(target_arch = "wasm32"))]
use ui_render::ImeEvent;
use ui_render::{DispatchEvent, EventModifiers, PointerButton, PointerId, PointerInfo, PointerKind};

//#region 🔖️Host

//#region 🌐️BrowserHostEvent

pub const BROWSER_EVENT_METRICS: u16 = 1_801;
pub const BROWSER_EVENT_VISIBILITY: u16 = 1_802;
pub const BROWSER_EVENT_FRAME: u16 = 1_803;
pub const BROWSER_EVENT_POINTER_MOVE: u16 = 1_804;
pub const BROWSER_EVENT_POINTER_DOWN: u16 = 1_805;
pub const BROWSER_EVENT_POINTER_UP: u16 = 1_806;
pub const BROWSER_EVENT_WHEEL: u16 = 1_807;
pub const BROWSER_EVENT_KEY_DOWN: u16 = 1_808;
pub const BROWSER_EVENT_KEY_UP: u16 = 1_809;
pub const BROWSER_EVENT_TEXT: u16 = 1_810;
pub const BROWSER_EVENT_CLOSE: u16 = 1_811;
pub const BROWSER_HOST_CONTRACT_JSON: &str = include_str!("../🤝️contract.json");

/// 🖼️ Stable browser-canvas identity; zero never aliases a missing canvas.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CanvasId(u32);

impl CanvasId {
    pub fn try_new(value: u32) -> Result<Self, AbiErrorCode> {
        (value != 0).then_some(Self(value)).ok_or(AbiErrorCode::UnknownHandle)
    }

    pub const fn get(self) -> u32 {
        self.0
    }
}

/// 🎫️ Generation-bearing listener identity protecting callback reuse from ABA.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ListenerId(AbiHandle);

impl ListenerId {
    pub fn try_new(slot: u32, generation: u32) -> Result<Self, AbiErrorCode> {
        AbiHandle::try_new(slot, generation).map(Self)
    }

    pub const fn handle(self) -> AbiHandle {
        self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BrowserCanvasMetrics {
    pub width: u32,
    pub height: u32,
    pub scale_factor: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub enum BrowserHostEvent {
    Metrics(BrowserCanvasMetrics),
    Visibility { visible: bool },
    Frame { timestamp_ms: f64 },
    Dispatch(DispatchEvent),
    Closed,
}

/// 🧱️ Decodes one canonical primitive-only event and rejects a different canvas/listener generation.
pub fn decode_browser_host_event(event: &AbiEvent, canvas: CanvasId, listener: ListenerId) -> Result<BrowserHostEvent, AbiErrorCode> {
    let mut decoder = BrowserEventDecoder::new(event.bytes.as_slice());
    if decoder.u8()? != 1 || decoder.u32()? != canvas.get() {
        return Err(AbiErrorCode::UnknownHandle);
    }
    let actual = ListenerId::try_new(decoder.u32()?, decoder.u32()?)?;
    if actual != listener {
        return Err(if actual.handle().generation() < listener.handle().generation() { AbiErrorCode::AbaHandle } else { AbiErrorCode::StaleGeneration });
    }
    let decoded = match event.event.get() {
        BROWSER_EVENT_METRICS => BrowserHostEvent::Metrics(BrowserCanvasMetrics { width: decoder.u32()?, height: decoder.u32()?, scale_factor: decoder.f32()? }),
        BROWSER_EVENT_VISIBILITY => BrowserHostEvent::Visibility { visible: decoder.boolean()? },
        BROWSER_EVENT_FRAME => BrowserHostEvent::Frame { timestamp_ms: decoder.f64()? },
        BROWSER_EVENT_POINTER_MOVE | BROWSER_EVENT_POINTER_DOWN | BROWSER_EVENT_POINTER_UP => {
            let pointer = pointer_info_from_browser_tag(decoder.i32()?, decoder.u8()?, decoder.f32()?, decoder.f32()?, decoder.f32()?);
            let x = decoder.f32()?;
            let y = decoder.f32()?;
            let button = pointer_button_from_web(decoder.i16()?).ok_or(AbiErrorCode::MalformedTag)?;
            let modifiers = modifiers_from_bits(decoder.u8()?);
            BrowserHostEvent::Dispatch(match event.event.get() {
                BROWSER_EVENT_POINTER_MOVE => DispatchEvent::PointerMove { pointer, x, y, modifiers },
                BROWSER_EVENT_POINTER_DOWN => DispatchEvent::PointerDown { pointer, x, y, button, modifiers },
                _ => DispatchEvent::PointerUp { pointer, x, y, button, modifiers },
            })
        }
        BROWSER_EVENT_WHEEL => BrowserHostEvent::Dispatch(DispatchEvent::Scroll {
            x: decoder.f32()?,
            y: decoder.f32()?,
            delta_x: decoder.f32()?,
            delta_y: decoder.f32()?,
            modifiers: modifiers_from_bits(decoder.u8()?),
        }),
        BROWSER_EVENT_KEY_DOWN | BROWSER_EVENT_KEY_UP => {
            let bits = decoder.u8()?;
            let key = decoder.string()?;
            BrowserHostEvent::Dispatch(key_dispatch_event(key, modifiers_from_bits(bits), event.event.get() == BROWSER_EVENT_KEY_DOWN, bits & KEY_REPEAT_BIT != 0, None))
        }
        BROWSER_EVENT_TEXT => BrowserHostEvent::Dispatch(DispatchEvent::TextInput { text: decoder.string()? }),
        BROWSER_EVENT_CLOSE => BrowserHostEvent::Closed,
        _ => return Err(AbiErrorCode::MalformedTag),
    };
    decoder.finish()?;
    Ok(decoded)
}

fn pointer_info_from_browser_tag(pointer_id: i32, kind: u8, pressure: f32, tilt_x: f32, tilt_y: f32) -> PointerInfo {
    let kind = match kind {
        1 => PointerKind::Touch,
        2 => PointerKind::Pen,
        3 => PointerKind::Eraser,
        _ => PointerKind::Mouse,
    };
    let pressure = pressure.is_finite().then_some(pressure);
    let tilt = (tilt_x.is_finite() && tilt_y.is_finite()).then_some((tilt_x, tilt_y));
    PointerInfo { id: pointer_id_from_web(pointer_id), kind, pressure, tilt }
}

/// ⌨️ The bit a browser key event adds to its modifier byte when the key auto-repeats (`KeyboardEvent.repeat`).
const KEY_REPEAT_BIT: u8 = 16;

fn modifiers_from_bits(bits: u8) -> EventModifiers {
    EventModifiers { shift: bits & 1 != 0, ctrl: bits & 2 != 0, alt: bits & 4 != 0, meta: bits & 8 != 0 }
}

struct BrowserEventDecoder<'a> {
    bytes: &'a [u8],
    cursor: usize,
}

impl<'a> BrowserEventDecoder<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, cursor: 0 }
    }

    fn take(&mut self, length: usize) -> Result<&'a [u8], AbiErrorCode> {
        let end = self.cursor.checked_add(length).ok_or(AbiErrorCode::MalformedLength)?;
        let bytes = self.bytes.get(self.cursor..end).ok_or(AbiErrorCode::MissingField)?;
        self.cursor = end;
        Ok(bytes)
    }

    fn u8(&mut self) -> Result<u8, AbiErrorCode> {
        Ok(self.take(1)?[0])
    }

    fn boolean(&mut self) -> Result<bool, AbiErrorCode> {
        match self.u8()? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(AbiErrorCode::MalformedTag),
        }
    }

    fn i16(&mut self) -> Result<i16, AbiErrorCode> {
        Ok(i16::from_le_bytes(self.take(2)?.try_into().expect("fixed")))
    }

    fn u16(&mut self) -> Result<u16, AbiErrorCode> {
        Ok(u16::from_le_bytes(self.take(2)?.try_into().expect("fixed")))
    }

    fn i32(&mut self) -> Result<i32, AbiErrorCode> {
        Ok(i32::from_le_bytes(self.take(4)?.try_into().expect("fixed")))
    }

    fn u32(&mut self) -> Result<u32, AbiErrorCode> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().expect("fixed")))
    }

    fn f32(&mut self) -> Result<f32, AbiErrorCode> {
        Ok(f32::from_le_bytes(self.take(4)?.try_into().expect("fixed")))
    }

    fn f64(&mut self) -> Result<f64, AbiErrorCode> {
        Ok(f64::from_le_bytes(self.take(8)?.try_into().expect("fixed")))
    }

    fn string(&mut self) -> Result<String, AbiErrorCode> {
        let length = self.u16()? as usize;
        let text = std::str::from_utf8(self.take(length)?).map_err(|_| AbiErrorCode::InvalidUtf8)?;
        Ok(text.to_owned())
    }

    fn finish(self) -> Result<(), AbiErrorCode> {
        (self.cursor == self.bytes.len()).then_some(()).ok_or(AbiErrorCode::MalformedLength)
    }
}

//#endregion 🌐️BrowserHostEvent

//#region 🆔️PointerRegistry

/// 🆔️ Assigns each distinct native `winit::event::DeviceId` a small stable slot, so a mouse pointer
/// and every simultaneous touch/pen contact resolve to a distinct, session-stable [`PointerId`] —
/// U3's "multi-pointer from the start" rule. Browser pointers need no such registry: the Pointer
/// Events spec's own `pointerId` is already globally unique per active contact (see
/// [`pointer_id_from_web`]), so this type exists only on native targets.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Default)]
pub struct PointerRegistry {
    slots: HashMap<winit::event::DeviceId, u32>,
    next_slot: u32,
}

// 🐛️ P3a (INTERACTIVE-JOB-RUNTIME-REFACTOR, ui-thread-isolation): found while building this packet's
// own wasm32 verification — a real, pre-existing defect this packet's boundary covers (`event.rs` is
// inside `🖱️ui/🖥️host/**`), unrelated to any P3a edit. Only `MOUSE_TAG` (immediately below) carried the
// `#[cfg(not(target_arch = "wasm32"))]` gate; `TOUCH_TAG`/`FINGER_MASK`/`impl PointerRegistry` did not,
// even though the `struct PointerRegistry` they all depend on IS gated (line ~39) and `winit` is a
// native-only dependency (absent on wasm32 per this crate's own `Cargo.toml`). `cargo check -p
// semio-ui-host --target wasm32-unknown-unknown` failed with 5 errors (`E0433`/`E0425`, "cannot
// find crate winit"/"item was configured out") before this fix — confirmed clean after. Each item below
// now carries its own explicit gate rather than relying on one attribute silently applying to only the
// single item immediately following it (the exact mistake that produced this defect).
#[cfg(not(target_arch = "wasm32"))]
/// 🏷️ Native pointer ids are `[tag: 2 bits][device slot: 30 bits][finger id: 32 bits]`. The tag is
/// what keeps a device's mouse and its fingers in disjoint id spaces — without it, finger id 0 lands
/// on exactly the same value as that device's mouse, and the two contacts silently become one.
const MOUSE_TAG: u64 = 0b01 << 62;
#[cfg(not(target_arch = "wasm32"))]
const TOUCH_TAG: u64 = 0b10 << 62;
/// 🎚️ Finger ids occupy the low 32 bits; wider platform ids fold in rather than overrun the slot.
#[cfg(not(target_arch = "wasm32"))]
const FINGER_MASK: u64 = u32::MAX as u64;

#[cfg(not(target_arch = "wasm32"))]
impl PointerRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    fn slot(&mut self, device: winit::event::DeviceId) -> u32 {
        if let Some(&slot) = self.slots.get(&device) {
            return slot;
        }
        let slot = self.next_slot;
        self.next_slot += 1;
        self.slots.insert(device, slot);
        slot
    }

    /// 🖱️ A native platform exposes exactly one logical mouse pointer per device, so the device's own
    /// slot plus the mouse tag is the whole identity.
    pub fn pointer_id_for_mouse(&mut self, device: winit::event::DeviceId) -> PointerId {
        PointerId(MOUSE_TAG | ((self.slot(device) as u64) << 32))
    }

    /// 👆️ The touch tag, a device slot in the middle bits, and the OS-assigned finger id in the low
    /// bits. Two fingers on the *same* device still differ by finger id, and a finger can never
    /// collide with that device's mouse because the tags differ — a real defect this replaced, where
    /// finger id 0 XORed into a slot produced exactly the mouse's id.
    pub fn pointer_id_for_touch(&mut self, touch: &winit::event::Touch) -> PointerId {
        PointerId(TOUCH_TAG | ((self.slot(touch.device_id) as u64) << 32) | (touch.id & FINGER_MASK))
    }
}

/// 🌐️ The browser's own `PointerEvent.pointerId` is already a globally unique per-contact identity
/// (mouse, each finger, each pen/eraser contact) — no registry needed, unlike native's `DeviceId` +
/// finger-id pair.
// 🚫️async: U1 run-to-completion frame transaction — see ticket 26/08/20 📌️important.md
pub fn pointer_id_from_web(pointer_id: i32) -> PointerId {
    PointerId(pointer_id as u64)
}

/// 🕷️ Maps the DOM `PointerEvent.pointerType` string onto [`PointerKind`]. The Pointer Events spec
/// has no `"eraser"` type of its own (an eraser contact is reported as `"pen"` with a side-button
/// flag) — a caller with access to that flag should override the result rather than this fn guessing.
// 🚫️async: U1 run-to-completion frame transaction — see ticket 26/08/20 📌️important.md
pub fn pointer_kind_from_web_type(pointer_type: &str) -> PointerKind {
    match pointer_type {
        "pen" => PointerKind::Pen,
        "touch" => PointerKind::Touch,
        _ => PointerKind::Mouse,
    }
}

//#endregion 🆔️PointerRegistry

//#region 🖲️Pointer construction

/// 🖊️ Native mouse pointer — no pressure/tilt on any platform winit reports mouse input from.
#[cfg(not(target_arch = "wasm32"))]
// 🚫️async: U1 run-to-completion frame transaction — see ticket 26/08/20 📌️important.md
pub fn pointer_info_for_mouse(registry: &mut PointerRegistry, device: winit::event::DeviceId) -> PointerInfo {
    PointerInfo { id: registry.pointer_id_for_mouse(device), kind: PointerKind::Mouse, pressure: None, tilt: None }
}

/// 📱️ Native touch pointer — `force` is normalized to `0.0..=1.0` by winit's own
/// [`winit::event::Force::normalized`] before it reaches us.
#[cfg(not(target_arch = "wasm32"))]
// 🚫️async: U1 run-to-completion frame transaction — see ticket 26/08/20 📌️important.md
pub fn pointer_info_for_touch(registry: &mut PointerRegistry, touch: &winit::event::Touch) -> PointerInfo {
    PointerInfo { id: registry.pointer_id_for_touch(touch), kind: PointerKind::Touch, pressure: touch.force.map(|f| f.normalized() as f32), tilt: None }
}

/// ℹ️ Browser pointer — `pressure`/tilt-x/tilt-y come straight off `PointerEvent`'s own fields; a
/// caller passes `0.0` pressure through as `None` since the DOM reports `0` for devices that don't
/// support it at all (same convention winit uses for a mouse).
// 🚫️async: U1 run-to-completion frame transaction — see ticket 26/08/20 📌️important.md
pub fn pointer_info_from_web(pointer_id: i32, pointer_type: &str, pressure: f32, tilt_x: f32, tilt_y: f32) -> PointerInfo {
    let kind = pointer_kind_from_web_type(pointer_type);
    let pressure = if kind == PointerKind::Mouse && pressure == 0.0 { None } else { Some(pressure) };
    let tilt = if tilt_x == 0.0 && tilt_y == 0.0 { None } else { Some((tilt_x, tilt_y)) };
    PointerInfo { id: pointer_id_from_web(pointer_id), kind, pressure, tilt }
}

//#endregion 🖲️Pointer construction

//#region 🖱️Buttons and modifiers

/// 🐭️ Ported from `host.rs`'s old `mouse_button_to_i16` — [`PointerButton`] only distinguishes
/// primary/secondary/middle (`events.rs`'s own closed set), so `Back`/`Forward`/`Other` map to
/// `None`: a caller drops those rather than inventing a fourth variant `ui_render` doesn't have.
#[cfg(not(target_arch = "wasm32"))]
// 🚫️async: U1 run-to-completion frame transaction — see ticket 26/08/20 📌️important.md
pub fn pointer_button_from_winit(button: winit::event::MouseButton) -> Option<PointerButton> {
    match button {
        winit::event::MouseButton::Left => Some(PointerButton::Primary),
        winit::event::MouseButton::Right => Some(PointerButton::Secondary),
        winit::event::MouseButton::Middle => Some(PointerButton::Middle),
        _ => None,
    }
}

/// 🔘️ The DOM's `MouseEvent.button` values (0/1/2 = primary/middle/secondary — note the DOM orders
/// middle before secondary, unlike winit's enum).
// 🚫️async: U1 run-to-completion frame transaction — see ticket 26/08/20 📌️important.md
pub fn pointer_button_from_web(button: i16) -> Option<PointerButton> {
    match button {
        0 => Some(PointerButton::Primary),
        1 => Some(PointerButton::Middle),
        2 => Some(PointerButton::Secondary),
        _ => None,
    }
}

/// 🔄️ Ported from `host.rs::modifiers_from_winit` verbatim, made sync (ruling U1 — the old fn was
/// `async` for no reason, since nothing in it ever suspended).
#[cfg(not(target_arch = "wasm32"))]
// 🚫️async: U1 run-to-completion frame transaction — see ticket 26/08/20 📌️important.md
pub fn modifiers_from_winit(state: winit::keyboard::ModifiersState) -> EventModifiers {
    EventModifiers { shift: state.shift_key(), ctrl: state.control_key(), alt: state.alt_key(), meta: state.super_key() }
}

/// 🔣️ The DOM reports each modifier as its own boolean on every keyboard/mouse/pointer event — no
/// combined bitflag to unpack, so this is a plain field-for-field copy.
// 🚫️async: U1 run-to-completion frame transaction — see ticket 26/08/20 📌️important.md
pub fn modifiers_from_web(shift: bool, ctrl: bool, alt: bool, meta: bool) -> EventModifiers {
    EventModifiers { shift, ctrl, alt, meta }
}

//#endregion 🖱️Buttons and modifiers

//#region 🎡️Wheel

/// 🎡️ A line's worth of pixels for `LineDelta`/`DOM_DELTA_LINE` normalization — matches `host.rs`'s
/// old `* 40.0` constant verbatim so wheel feel doesn't shift under the port.
pub const WHEEL_LINE_HEIGHT_PX: f32 = 40.0;

/// 📖️ [`WheelEvent.deltaMode`](https://developer.mozilla.org/en-US/docs/Web/API/WheelEvent/deltaMode)
/// values the browser disagrees with itself about depending on device and OS wheel settings.
pub const DOM_DELTA_PIXEL: u32 = 0;
pub const DOM_DELTA_LINE: u32 = 1;
pub const DOM_DELTA_PAGE: u32 = 2;

/// 🧲️ Ported from `host.rs::dispatch_window_event`'s `MouseWheel` arm, generalized to both axes
/// (the old port only normalized `delta_y`).
#[cfg(not(target_arch = "wasm32"))]
// 🚫️async: U1 run-to-completion frame transaction — see ticket 26/08/20 📌️important.md
pub fn normalize_wheel_delta_native(delta: winit::event::MouseScrollDelta) -> (f32, f32) {
    match delta {
        winit::event::MouseScrollDelta::LineDelta(x, y) => (x * WHEEL_LINE_HEIGHT_PX, y * WHEEL_LINE_HEIGHT_PX),
        winit::event::MouseScrollDelta::PixelDelta(pos) => (pos.x as f32, pos.y as f32),
    }
}

/// 🧹️ Normalizes a `WheelEvent`'s delta to pixels across all three `deltaMode`s browsers disagree
/// about: `DOM_DELTA_PIXEL` passes through, `DOM_DELTA_LINE` scales by [`WHEEL_LINE_HEIGHT_PX`], and
/// `DOM_DELTA_PAGE` scales by the caller's own `viewport` size (a "page" of scroll is one viewport).
/// An unrecognized mode degrades to pixel passthrough rather than panicking.
// 🚫️async: U1 run-to-completion frame transaction — see ticket 26/08/20 📌️important.md
pub fn normalize_wheel_delta_web(delta_x: f64, delta_y: f64, delta_mode: u32, viewport: (f32, f32)) -> (f32, f32) {
    match delta_mode {
        DOM_DELTA_LINE => (delta_x as f32 * WHEEL_LINE_HEIGHT_PX, delta_y as f32 * WHEEL_LINE_HEIGHT_PX),
        DOM_DELTA_PAGE => (delta_x as f32 * viewport.0, delta_y as f32 * viewport.1),
        _ => (delta_x as f32, delta_y as f32),
    }
}

//#endregion 🎡️Wheel

//#region ⌨️Keys

/// ⌨️ A hand-rolled, deliberately partial mirror of `winit::keyboard::KeyCode` — every key a product
/// keybinding realistically needs (letters, digits, the common editing/navigation keys, both-hand
/// modifiers, F1–F12) plus `Unidentified` for the ~180 remaining niche `KeyCode` variants (numpad,
/// media keys, IME composition keys, browser keys). Extending this is additive and never a breaking
/// rename, so starting partial is the honest choice over guessing at completeness up front.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PhysicalKeyCode {
    KeyA,
    KeyB,
    KeyC,
    KeyD,
    KeyE,
    KeyF,
    KeyG,
    KeyH,
    KeyI,
    KeyJ,
    KeyK,
    KeyL,
    KeyM,
    KeyN,
    KeyO,
    KeyP,
    KeyQ,
    KeyR,
    KeyS,
    KeyT,
    KeyU,
    KeyV,
    KeyW,
    KeyX,
    KeyY,
    KeyZ,
    Digit0,
    Digit1,
    Digit2,
    Digit3,
    Digit4,
    Digit5,
    Digit6,
    Digit7,
    Digit8,
    Digit9,
    Space,
    Enter,
    Backspace,
    Delete,
    Escape,
    Tab,
    ArrowLeft,
    ArrowRight,
    ArrowUp,
    ArrowDown,
    Home,
    End,
    PageUp,
    PageDown,
    ShiftLeft,
    ShiftRight,
    ControlLeft,
    ControlRight,
    AltLeft,
    AltRight,
    SuperLeft,
    SuperRight,
    /// 🔢️ `Function(11)` for F11, etc. — one variant instead of twelve near-identical ones.
    Function(u8),
    Unidentified,
}

/// 🗝️ Physical-key mapping — independent of active keyboard layout (ruling: "physical vs logical
/// distinction preserved"). `winit::keyboard::PhysicalKey::Unidentified` (a key winit couldn't
/// translate to any `KeyCode` at all) degrades to [`PhysicalKeyCode::Unidentified`] the same as any
/// `KeyCode` variant not yet listed above.
#[cfg(not(target_arch = "wasm32"))]
// 🚫️async: U1 run-to-completion frame transaction — see ticket 26/08/20 📌️important.md
pub fn physical_key_from_winit(key: winit::keyboard::PhysicalKey) -> PhysicalKeyCode {
    use winit::keyboard::{KeyCode as K, PhysicalKey};
    let PhysicalKey::Code(code) = key else {
        return PhysicalKeyCode::Unidentified;
    };
    match code {
        K::KeyA => PhysicalKeyCode::KeyA,
        K::KeyB => PhysicalKeyCode::KeyB,
        K::KeyC => PhysicalKeyCode::KeyC,
        K::KeyD => PhysicalKeyCode::KeyD,
        K::KeyE => PhysicalKeyCode::KeyE,
        K::KeyF => PhysicalKeyCode::KeyF,
        K::KeyG => PhysicalKeyCode::KeyG,
        K::KeyH => PhysicalKeyCode::KeyH,
        K::KeyI => PhysicalKeyCode::KeyI,
        K::KeyJ => PhysicalKeyCode::KeyJ,
        K::KeyK => PhysicalKeyCode::KeyK,
        K::KeyL => PhysicalKeyCode::KeyL,
        K::KeyM => PhysicalKeyCode::KeyM,
        K::KeyN => PhysicalKeyCode::KeyN,
        K::KeyO => PhysicalKeyCode::KeyO,
        K::KeyP => PhysicalKeyCode::KeyP,
        K::KeyQ => PhysicalKeyCode::KeyQ,
        K::KeyR => PhysicalKeyCode::KeyR,
        K::KeyS => PhysicalKeyCode::KeyS,
        K::KeyT => PhysicalKeyCode::KeyT,
        K::KeyU => PhysicalKeyCode::KeyU,
        K::KeyV => PhysicalKeyCode::KeyV,
        K::KeyW => PhysicalKeyCode::KeyW,
        K::KeyX => PhysicalKeyCode::KeyX,
        K::KeyY => PhysicalKeyCode::KeyY,
        K::KeyZ => PhysicalKeyCode::KeyZ,
        K::Digit0 => PhysicalKeyCode::Digit0,
        K::Digit1 => PhysicalKeyCode::Digit1,
        K::Digit2 => PhysicalKeyCode::Digit2,
        K::Digit3 => PhysicalKeyCode::Digit3,
        K::Digit4 => PhysicalKeyCode::Digit4,
        K::Digit5 => PhysicalKeyCode::Digit5,
        K::Digit6 => PhysicalKeyCode::Digit6,
        K::Digit7 => PhysicalKeyCode::Digit7,
        K::Digit8 => PhysicalKeyCode::Digit8,
        K::Digit9 => PhysicalKeyCode::Digit9,
        K::Space => PhysicalKeyCode::Space,
        K::Enter | K::NumpadEnter => PhysicalKeyCode::Enter,
        K::Backspace => PhysicalKeyCode::Backspace,
        K::Delete => PhysicalKeyCode::Delete,
        K::Escape => PhysicalKeyCode::Escape,
        K::Tab => PhysicalKeyCode::Tab,
        K::ArrowLeft => PhysicalKeyCode::ArrowLeft,
        K::ArrowRight => PhysicalKeyCode::ArrowRight,
        K::ArrowUp => PhysicalKeyCode::ArrowUp,
        K::ArrowDown => PhysicalKeyCode::ArrowDown,
        K::Home => PhysicalKeyCode::Home,
        K::End => PhysicalKeyCode::End,
        K::PageUp => PhysicalKeyCode::PageUp,
        K::PageDown => PhysicalKeyCode::PageDown,
        K::ShiftLeft => PhysicalKeyCode::ShiftLeft,
        K::ShiftRight => PhysicalKeyCode::ShiftRight,
        K::ControlLeft => PhysicalKeyCode::ControlLeft,
        K::ControlRight => PhysicalKeyCode::ControlRight,
        K::AltLeft => PhysicalKeyCode::AltLeft,
        K::AltRight => PhysicalKeyCode::AltRight,
        K::SuperLeft => PhysicalKeyCode::SuperLeft,
        K::SuperRight => PhysicalKeyCode::SuperRight,
        K::F1 => PhysicalKeyCode::Function(1),
        K::F2 => PhysicalKeyCode::Function(2),
        K::F3 => PhysicalKeyCode::Function(3),
        K::F4 => PhysicalKeyCode::Function(4),
        K::F5 => PhysicalKeyCode::Function(5),
        K::F6 => PhysicalKeyCode::Function(6),
        K::F7 => PhysicalKeyCode::Function(7),
        K::F8 => PhysicalKeyCode::Function(8),
        K::F9 => PhysicalKeyCode::Function(9),
        K::F10 => PhysicalKeyCode::Function(10),
        K::F11 => PhysicalKeyCode::Function(11),
        K::F12 => PhysicalKeyCode::Function(12),
        _ => PhysicalKeyCode::Unidentified,
    }
}

/// 🔑️ The DOM `KeyboardEvent.code` string is already a stable physical identifier (`"KeyW"`,
/// `"ArrowLeft"`, `"F11"`, …) — this parses that same vocabulary winit's `KeyCode` variant names
/// mirror, so native and web share one [`PhysicalKeyCode`] result for the same physical key.
// 🚫️async: U1 run-to-completion frame transaction — see ticket 26/08/20 📌️important.md
pub fn physical_key_from_web_code(code: &str) -> PhysicalKeyCode {
    match code {
        "KeyA" => PhysicalKeyCode::KeyA,
        "KeyB" => PhysicalKeyCode::KeyB,
        "KeyC" => PhysicalKeyCode::KeyC,
        "KeyD" => PhysicalKeyCode::KeyD,
        "KeyE" => PhysicalKeyCode::KeyE,
        "KeyF" => PhysicalKeyCode::KeyF,
        "KeyG" => PhysicalKeyCode::KeyG,
        "KeyH" => PhysicalKeyCode::KeyH,
        "KeyI" => PhysicalKeyCode::KeyI,
        "KeyJ" => PhysicalKeyCode::KeyJ,
        "KeyK" => PhysicalKeyCode::KeyK,
        "KeyL" => PhysicalKeyCode::KeyL,
        "KeyM" => PhysicalKeyCode::KeyM,
        "KeyN" => PhysicalKeyCode::KeyN,
        "KeyO" => PhysicalKeyCode::KeyO,
        "KeyP" => PhysicalKeyCode::KeyP,
        "KeyQ" => PhysicalKeyCode::KeyQ,
        "KeyR" => PhysicalKeyCode::KeyR,
        "KeyS" => PhysicalKeyCode::KeyS,
        "KeyT" => PhysicalKeyCode::KeyT,
        "KeyU" => PhysicalKeyCode::KeyU,
        "KeyV" => PhysicalKeyCode::KeyV,
        "KeyW" => PhysicalKeyCode::KeyW,
        "KeyX" => PhysicalKeyCode::KeyX,
        "KeyY" => PhysicalKeyCode::KeyY,
        "KeyZ" => PhysicalKeyCode::KeyZ,
        "Digit0" => PhysicalKeyCode::Digit0,
        "Digit1" => PhysicalKeyCode::Digit1,
        "Digit2" => PhysicalKeyCode::Digit2,
        "Digit3" => PhysicalKeyCode::Digit3,
        "Digit4" => PhysicalKeyCode::Digit4,
        "Digit5" => PhysicalKeyCode::Digit5,
        "Digit6" => PhysicalKeyCode::Digit6,
        "Digit7" => PhysicalKeyCode::Digit7,
        "Digit8" => PhysicalKeyCode::Digit8,
        "Digit9" => PhysicalKeyCode::Digit9,
        "Space" => PhysicalKeyCode::Space,
        "Enter" | "NumpadEnter" => PhysicalKeyCode::Enter,
        "Backspace" => PhysicalKeyCode::Backspace,
        "Delete" => PhysicalKeyCode::Delete,
        "Escape" => PhysicalKeyCode::Escape,
        "Tab" => PhysicalKeyCode::Tab,
        "ArrowLeft" => PhysicalKeyCode::ArrowLeft,
        "ArrowRight" => PhysicalKeyCode::ArrowRight,
        "ArrowUp" => PhysicalKeyCode::ArrowUp,
        "ArrowDown" => PhysicalKeyCode::ArrowDown,
        "Home" => PhysicalKeyCode::Home,
        "End" => PhysicalKeyCode::End,
        "PageUp" => PhysicalKeyCode::PageUp,
        "PageDown" => PhysicalKeyCode::PageDown,
        "ShiftLeft" => PhysicalKeyCode::ShiftLeft,
        "ShiftRight" => PhysicalKeyCode::ShiftRight,
        "ControlLeft" => PhysicalKeyCode::ControlLeft,
        "ControlRight" => PhysicalKeyCode::ControlRight,
        "AltLeft" => PhysicalKeyCode::AltLeft,
        "AltRight" => PhysicalKeyCode::AltRight,
        "MetaLeft" => PhysicalKeyCode::SuperLeft,
        "MetaRight" => PhysicalKeyCode::SuperRight,
        "F1" => PhysicalKeyCode::Function(1),
        "F2" => PhysicalKeyCode::Function(2),
        "F3" => PhysicalKeyCode::Function(3),
        "F4" => PhysicalKeyCode::Function(4),
        "F5" => PhysicalKeyCode::Function(5),
        "F6" => PhysicalKeyCode::Function(6),
        "F7" => PhysicalKeyCode::Function(7),
        "F8" => PhysicalKeyCode::Function(8),
        "F9" => PhysicalKeyCode::Function(9),
        "F10" => PhysicalKeyCode::Function(10),
        "F11" => PhysicalKeyCode::Function(11),
        "F12" => PhysicalKeyCode::Function(12),
        _ => PhysicalKeyCode::Unidentified,
    }
}

/// 🔤️ Logical-key mapping (layout- and modifier-affected, except Ctrl) into the plain `String`
/// [`DispatchEvent::KeyDown`]/`KeyUp` carry — normalized to match the W3C `KeyboardEvent.key` string
/// vocabulary both winit's `NamedKey` docs and the DOM itself already follow, so native and web
/// produce identical strings for identical logical keys.
#[cfg(not(target_arch = "wasm32"))]
// 🚫️async: U1 run-to-completion frame transaction — see ticket 26/08/20 📌️important.md
pub fn logical_key_to_dispatch_string(key: &winit::keyboard::Key) -> String {
    use winit::keyboard::Key;
    match key {
        Key::Character(s) => s.to_string(),
        Key::Named(named) => named_key_label(*named).to_string(),
        Key::Dead(Some(c)) => c.to_string(),
        _ => "Unidentified".to_string(),
    }
}

/// 🔤️ The key a chord is matched against: with Alt held, alone or with Command (meta), a composed symbol (Option on macOS)
/// gives way to the letter, digit or bracket of the unmodified layout key, else of the physical key `code`
/// (W3C `KeyboardEvent.code`). With Command or Ctrl and no Alt, a bracket key that types no ASCII character
/// (`ü`, `¨`, a dead key) gives its bracket. Every other key stays what the layout typed, so AltGr text is never rewritten.
/// Twin of `chordKeyV1`; fixture: `🏛️ShellHost/🧪️tests/🧫️fixtures/⌨️chord-key/🔣️.json`.
// 🚫️async: U1 run-to-completion frame transaction — see ticket 26/08/20 📌️important.md
pub fn chord_key_v1(key: &str, unmodified: Option<&str>, code: &str, meta: bool, ctrl: bool, alt: bool) -> String {
    let bracket = ui_render::chord_physical_v1(code).filter(|physical| matches!(physical, '[' | ']'));
    if let Some(bracket) = bracket.filter(|_| (meta || ctrl) && !alt && !(key.len() == 1 && key.is_ascii())) {
        return bracket.to_string();
    }
    if key == "+" && (meta || ctrl) && !alt {
        return "=".to_string();
    }
    let spellable = |text: &str| text.len() == 1 && text.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'[' || byte == b']');
    if !(alt && (meta || !ctrl)) || spellable(key) {
        return key.to_string();
    }
    if let Some(layout) = unmodified.filter(|text| spellable(text)) {
        return layout.to_string();
    }
    match code {
        "BracketLeft" => "[".to_string(),
        "BracketRight" => "]".to_string(),
        _ => code.strip_prefix("Key").or_else(|| code.strip_prefix("Digit")).filter(|rest| spellable(rest)).map_or_else(|| key.to_string(), str::to_ascii_lowercase),
    }
}

/// 🍎️ The dispatch string of one native key event, through [`chord_key_v1`].
#[cfg(not(target_arch = "wasm32"))]
// 🚫️async: U1 run-to-completion frame transaction — see ticket 26/08/20 📌️important.md
pub fn key_event_dispatch_string(event: &winit::event::KeyEvent, modifiers: EventModifiers) -> String {
    use winit::platform::modifier_supplement::KeyEventExtModifierSupplement;
    let logical = logical_key_to_dispatch_string(&event.logical_key);
    chord_key_v1(&logical, Some(&logical_key_to_dispatch_string(&event.key_without_modifiers())), &web_code_from_winit(event.physical_key), modifiers.meta, modifiers.ctrl, modifiers.alt)
}

/// ⌨️ The W3C `KeyboardEvent.code` of a winit physical key; empty when winit names none.
// 🚫️async: U1 run-to-completion frame transaction — see ticket 26/08/20 📌️important.md
pub fn web_code_from_winit(key: winit::keyboard::PhysicalKey) -> String {
    match key {
        winit::keyboard::PhysicalKey::Code(code) => format!("{code:?}"),
        winit::keyboard::PhysicalKey::Unidentified(_) => String::new(),
    }
}

#[cfg(not(target_arch = "wasm32"))]
// 🚫️async: U1 run-to-completion frame transaction — see ticket 26/08/20 📌️important.md
fn named_key_label(named: winit::keyboard::NamedKey) -> &'static str {
    use winit::keyboard::NamedKey as N;
    match named {
        N::Enter => "Enter",
        N::Tab => "Tab",
        N::Space => " ",
        N::ArrowDown => "ArrowDown",
        N::ArrowLeft => "ArrowLeft",
        N::ArrowRight => "ArrowRight",
        N::ArrowUp => "ArrowUp",
        N::End => "End",
        N::Home => "Home",
        N::PageDown => "PageDown",
        N::PageUp => "PageUp",
        N::Backspace => "Backspace",
        N::Delete => "Delete",
        N::Escape => "Escape",
        N::Shift => "Shift",
        N::Control => "Control",
        N::Alt => "Alt",
        N::Meta | N::Super => "Meta",
        N::CapsLock => "CapsLock",
        N::ContextMenu => "ContextMenu",
        N::F1 => "F1",
        N::F2 => "F2",
        N::F3 => "F3",
        N::F4 => "F4",
        N::F5 => "F5",
        N::F6 => "F6",
        N::F7 => "F7",
        N::F8 => "F8",
        N::F9 => "F9",
        N::F10 => "F10",
        N::F11 => "F11",
        N::F12 => "F12",
        _ => "Unidentified",
    }
}

//#endregion ⌨️Keys

//#region 🈶️IME

/// 🈶️ Ported to `ui_render::ImeEvent`'s four-variant lifecycle. `Ime::Disabled` has no exact
/// counterpart — `ImeEvent` has no "disabled" state of its own, only `Start`/`Update`/`Commit`/
/// `Cancel` — so it maps to `Cancel`: the safest reading, since any in-flight composition must be
/// treated as abandoned the moment the platform IME turns itself off.
#[cfg(not(target_arch = "wasm32"))]
// 🚫️async: U1 run-to-completion frame transaction — see ticket 26/08/20 📌️important.md
pub fn ime_event_from_winit(event: winit::event::Ime) -> ImeEvent {
    match event {
        winit::event::Ime::Enabled => ImeEvent::Start,
        winit::event::Ime::Preedit(text, cursor) => {
            let cursor = cursor.map_or(text.len(), |(start, _end)| start);
            ImeEvent::Update { text, cursor }
        }
        winit::event::Ime::Commit(text) => ImeEvent::Commit { text },
        winit::event::Ime::Disabled => ImeEvent::Cancel,
    }
}

//#endregion 🈶️IME

//#region 📥️DispatchEvent assembly

/// 📥️ The small final step every normalized piece above feeds into — kept separate from the
/// per-platform extraction so both native and web share this one assembly point.
// 🚫️async: U1 run-to-completion frame transaction — see ticket 26/08/20 📌️important.md
pub fn key_dispatch_event(logical: String, modifiers: EventModifiers, pressed: bool, repeat: bool, physical: Option<char>) -> DispatchEvent {
    if pressed {
        DispatchEvent::KeyDown { key: logical, modifiers, repeat, physical }
    } else {
        DispatchEvent::KeyUp { key: logical, modifiers }
    }
}

//#endregion 📥️DispatchEvent assembly

//#endregion 🔖️Host
