//! 🔤️ The canvas text field of hosts without a native one: the published overlay, the framework's editing state, its keys, pointer and input method, and the quads it paints.
use semio_ui_declaration::layout::ActionDescriptor;
use semio_ui_scene_plane::{text_overlay_caret_segment, text_overlay_distance, text_overlay_offset_at, text_overlay_selection_pieces, TextOverlay, TextOverlayEvent, TextOverlayField, TextOverlayLine, TextOverlayMotion, TextOverlaySession};
use semio_ui_wgpu_input::{InputState, KeyAction, PointerModifiers};
use ui_render::{ImeDirective, ImeEvent};

const CLICK_MS: f64 = 400.0;
const CLICK_DISTANCE: f32 = 4.0;
const HIT_ROOM_EM: f64 = 0.5;
const BLINK_MS: f64 = 530.0;
const STREAM_BYTES: usize = 64 * 1024;

/// 📮️ What the field did with a key, and what the host must still do for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CanvasTextKey {
    Ignored,
    Consumed,
    Copy(String),
    Paste,
}

#[derive(Default)]
pub struct CanvasTextHost {
    surface_id: String,
    controller_id: String,
    session: TextOverlaySession,
    field: TextOverlayField,
    open_id: String,
    revision: u32,
    matrix: [f64; 6],
    dragging: bool,
    click: (f64, u32, f32, f32),
    stream: Option<(u64, String, bool)>,
    blink: (u32, f64),
    still: bool,
    unfocused: bool,
    draft: Vec<TextOverlayLine>,
}

#[cfg(target_arch = "wasm32")]
thread_local! {
    static CANVAS_TEXT: std::cell::RefCell<Option<CanvasTextHost>> = const { std::cell::RefCell::new(None) };
    static CANVAS_TEXT_IME: std::cell::RefCell<bool> = const { std::cell::RefCell::new(false) };
}
#[cfg(not(target_arch = "wasm32"))]
static CANVAS_TEXT: crate::SceneCell<Option<CanvasTextHost>> = crate::SceneCell::new();
#[cfg(not(target_arch = "wasm32"))]
static CANVAS_TEXT_IME: crate::SceneCell<bool> = crate::SceneCell::new();

fn with_open<R>(run: impl FnOnce(&mut CanvasTextHost) -> R) -> Option<R> {
    CANVAS_TEXT.with(|cell| cell.borrow_mut().as_mut().filter(|host| host.session.overlay().is_some()).map(run))
}

fn publish(controller_id: &str, surface_id: &str, events: Vec<TextOverlayEvent>, input: &mut InputState<ActionDescriptor>) {
    for event in events.into_iter().filter(|event| !event.action.is_empty()) {
        let fields = [("surfaceId", Some(surface_id)), ("id", Some(event.id.as_str())), ("value", event.value.as_deref()), ("typing", event.typing.as_deref())];
        let bytes = controller_id.len() + event.action.len() + "refused".len() + "selection".len() + "revision".len() + 3 * std::mem::size_of::<f64>() + fields.iter().filter_map(|(name, value)| value.map(|value| name.len() + value.len())).sum::<usize>();
        let published = input.publish_action(controller_id, &event.action, bytes, |builder, _| {
            builder.begin_object(None)?;
            for (name, value) in fields {
                if let Some(value) = value {
                    builder.string(Some(name), value)?;
                }
            }
            if event.refused {
                builder.boolean(Some("refused"), true)?;
            }
            if let Some(selection) = event.selection {
                builder.begin_array(Some("selection"))?;
                for offset in selection {
                    builder.integer(None, i64::from(offset))?;
                }
                builder.end_container()?;
            }
            if event.revision != 0 {
                builder.integer(Some("revision"), i64::from(event.revision))?;
            }
            builder.end_container()
        });
        if let Err(fault) = published {
            input.record_action_fault(fault);
        }
    }
}

impl CanvasTextHost {
    fn lines(&self) -> &[TextOverlayLine] {
        self.session.overlay().map_or(&[], |overlay| if overlay.lines.is_empty() { &self.draft } else { &overlay.lines })
    }

    /// 📨️ Reports the field's value; a preedit beyond the limit is not reported until the input method ends it.
    fn report(&mut self, input: &mut InputState<ActionDescriptor>) {
        if self.field.composition().is_some() && !self.session.overlay().is_some_and(|overlay| overlay.admits(self.field.value())) {
            return;
        }
        self.track();
        let events = self.session.input(self.field.value()).into_iter().collect();
        publish(&self.controller_id, &self.surface_id, events, input);
    }

    /// 🚫️ Reports the value after an edit, and first that text did not fit when `fitted` is false.
    fn settle(&mut self, fitted: bool, input: &mut InputState<ActionDescriptor>) {
        if !fitted {
            let events = self.session.refuse().into_iter().collect();
            publish(&self.controller_id, &self.surface_id, events, input);
        }
        self.report(input);
    }

    fn track(&mut self) {
        let (anchor, head) = self.field.selection();
        self.session.select(anchor, head);
    }

    fn end(&mut self, cancel: Option<bool>, input: &mut InputState<ActionDescriptor>) {
        self.track();
        let event = match cancel {
            None => self.session.escape(),
            Some(true) => self.session.cancel(),
            Some(false) => self.session.commit(),
        };
        (self.dragging, self.stream) = (false, None);
        publish(&self.controller_id, &self.surface_id, event.into_iter().collect(), input);
    }

    fn local(&self, x: f32, y: f32) -> [f64; 2] {
        let [a, b, c, d, e, f] = self.matrix;
        let determinant = a * d - b * c;
        let (x, y) = (f64::from(x) - e, f64::from(y) - f);
        if determinant == 0.0 {
            return [0.0, 0.0];
        }
        [(d * x - c * y) / determinant, (a * y - b * x) / determinant]
    }

    fn screen(&self, [x, y]: [f64; 2]) -> [f32; 2] {
        let [a, b, c, d, e, f] = self.matrix;
        [(a * x + c * y + e) as f32, (b * x + d * y + f) as f32]
    }

    fn quad(&self, piece: [[f64; 2]; 4]) -> [[f32; 2]; 4] {
        piece.map(|corner| self.screen(corner))
    }

    fn covers(&self, point: [f64; 2]) -> bool {
        let Some(overlay) = self.session.overlay() else { return false };
        let room = overlay.style.font_size * HIT_ROOM_EM;
        let lines = self.lines();
        if let Some(distance) = text_overlay_distance(lines, point) {
            return distance <= room + lines.first().map_or(0.0, |line| line.height) / 2.0;
        }
        let stops = lines.iter().flat_map(|line| line.stops.iter().map(|stop| stop.x));
        let (left, right) = stops.fold((0.0_f64, overlay.width.unwrap_or(0.0)), |(left, right), x| (left.min(x), right.max(x)));
        let bottom = lines.last().map_or(overlay.style.font_size, |line| line.top + line.height);
        point[0] >= left - room && point[0] <= right + room && point[1] >= 0.0 && point[1] <= bottom
    }
}

/// 🔄️ Adopts what one canvas publishes while it is painted at `inner` under `camera` (`[x, y, zoom]`); a published edit opens the field with its value selected.
pub fn canvas_text_sync(controller_id: &str, surface_id: &str, published: Option<&serde_json::Value>, camera: [f64; 3], inner: [f64; 4], input: &mut InputState<ActionDescriptor>) {
    let published = published.and_then(|value| serde_json::from_value::<TextOverlay>(value.clone()).ok());
    CANVAS_TEXT.with(|cell| {
        let mut slot = cell.borrow_mut();
        if slot.as_ref().is_some_and(|host| host.surface_id != surface_id) {
            if published.is_none() {
                return;
            }
            if let Some(mut other) = slot.take() {
                other.end(Some(false), input);
            }
        }
        if slot.is_none() && published.is_none() {
            return;
        }
        let host = slot.get_or_insert_with(|| CanvasTextHost { surface_id: surface_id.into(), controller_id: controller_id.into(), ..Default::default() });
        host.track();
        let events = host.session.sync(published.as_ref());
        publish(&host.controller_id, &host.surface_id, events, input);
        match host.session.overlay() {
            Some(overlay) => {
                let placed = overlay.placement(camera, [inner[2], inner[3]]);
                host.matrix = [placed[0], placed[1], placed[2], placed[3], placed[4] + inner[0], placed[5] + inner[1]];
                if overlay.id != host.open_id {
                    host.open_id.clone_from(&overlay.id);
                    host.field = TextOverlayField::new(&overlay.value).limited(overlay.limit.map(|limit| limit as usize));
                    host.blink = (0, canvas_text_clock_ms());
                    host.unfocused = false;
                    host.draft.clear();
                    host.revision = overlay.revision;
                    if !overlay.live {
                        host.field.select_all();
                    }
                    crate::set_canvas_space_held(false);
                } else if overlay.revision != host.revision {
                    host.revision = overlay.revision;
                    let [anchor, head] = host.session.selection();
                    host.field = TextOverlayField::new(&overlay.value).limited(overlay.limit.map(|limit| limit as usize));
                    host.field.place(anchor, false);
                    host.field.place(head, true);
                }
            }
            None if published.is_none() => *slot = None,
            None => {}
        }
    });
}

/// 🧵️ For a canvas whose engine paints no draft: hands the typed value, the overlay and its screen placement of the field
/// open over `surface_id` to `lay`, and keeps the lines it returns for the caret and the pointer.
pub fn canvas_text_draft<R>(surface_id: &str, lay: impl FnOnce(&str, &TextOverlay, [f64; 6]) -> (Vec<TextOverlayLine>, R)) -> Option<R> {
    with_open(|host| {
        let overlay = host.session.overlay().filter(|overlay| host.surface_id == surface_id && overlay.lines.is_empty())?;
        let (lines, result) = lay(host.field.value(), overlay, host.matrix);
        host.draft = lines;
        Some(result)
    })
    .flatten()
}

/// 🔎️ Whether a canvas text field owns the keyboard.
pub fn canvas_text_active() -> bool {
    with_open(|_| ()).is_some()
}

/// ⌨️ Every key while the field is open: nothing reaches tools, shortcuts or space-panning.
pub fn canvas_text_key(action: &KeyAction, modifiers: &PointerModifiers, input: &mut InputState<ActionDescriptor>) -> CanvasTextKey {
    with_open(|host| {
        if host.field.composition().is_some() {
            return CanvasTextKey::Consumed;
        }
        let lines = host.lines().to_vec();
        let command = modifiers.ctrl_or_meta() && !(modifiers.ctrl && modifiers.alt);
        let word = modifiers.alt || modifiers.ctrl;
        let shift = modifiers.shift;
        let mut fitted = true;
        host.unfocused = false;
        match action {
            KeyAction::Escape => {
                host.end(None, input);
                return CanvasTextKey::Consumed;
            }
            KeyAction::Enter if command => {
                host.end(Some(false), input);
                return CanvasTextKey::Consumed;
            }
            KeyAction::Enter => fitted = host.field.insert("\n"),
            KeyAction::Space(true) => fitted = host.field.insert(" "),
            KeyAction::Backspace => host.field.delete(false, word, &lines),
            KeyAction::Delete => host.field.delete(true, word, &lines),
            KeyAction::ArrowLeft => host.field.motion(if modifiers.meta { TextOverlayMotion::LineStart } else if word { TextOverlayMotion::WordLeft } else { TextOverlayMotion::Left }, shift, &lines),
            KeyAction::ArrowRight => host.field.motion(if modifiers.meta { TextOverlayMotion::LineEnd } else if word { TextOverlayMotion::WordRight } else { TextOverlayMotion::Right }, shift, &lines),
            KeyAction::ArrowUp => host.field.motion(if modifiers.meta { TextOverlayMotion::TextStart } else { TextOverlayMotion::Up }, shift, &lines),
            KeyAction::ArrowDown => host.field.motion(if modifiers.meta { TextOverlayMotion::TextEnd } else { TextOverlayMotion::Down }, shift, &lines),
            KeyAction::Home => host.field.motion(if command { TextOverlayMotion::TextStart } else { TextOverlayMotion::LineStart }, shift, &lines),
            KeyAction::End => host.field.motion(if command { TextOverlayMotion::TextEnd } else { TextOverlayMotion::LineEnd }, shift, &lines),
            KeyAction::Char(key) if command => match key.to_lowercase().as_str() {
                "a" => host.field.select_all(),
                "c" => return match host.field.selected() {
                    "" => CanvasTextKey::Consumed,
                    text => CanvasTextKey::Copy(text.to_owned()),
                },
                "x" => {
                    let cut = host.field.cut();
                    host.report(input);
                    return cut.map_or(CanvasTextKey::Consumed, CanvasTextKey::Copy);
                }
                "v" => return CanvasTextKey::Paste,
                "z" if shift => host.field.redo(),
                "z" => host.field.undo(),
                "y" => host.field.redo(),
                chord => {
                    if !shift && !modifiers.alt {
                        host.track();
                        let events = host.session.chord(chord).into_iter().collect();
                        publish(&host.controller_id, &host.surface_id, events, input);
                    }
                }
            },
            KeyAction::Char(key) => fitted = host.field.insert(key),
            _ => {}
        }
        host.settle(fitted, input);
        CanvasTextKey::Consumed
    })
    .unwrap_or(CanvasTextKey::Ignored)
}

/// 📋️ Typed or pasted text, refused as a whole when it does not fit; `false` when no field is open.
pub fn canvas_text_insert(text: &str, input: &mut InputState<ActionDescriptor>) -> bool {
    with_open(|host| {
        host.unfocused = false;
        let fitted = host.field.composed(text);
        host.settle(fitted, input);
    })
    .is_some()
}

/// 🎼️ Preedit, commit and cancel of an input method.
pub fn canvas_text_ime_event(event: &ImeEvent, input: &mut InputState<ActionDescriptor>) -> bool {
    with_open(|host| {
        let mut fitted = true;
        match event {
            ImeEvent::Start => return,
            ImeEvent::Update { text, .. } if text.is_empty() && host.field.composition().is_none() => return,
            ImeEvent::Update { text, .. } => host.field.compose(text),
            ImeEvent::Commit { text } => fitted = host.field.composed(text),
            ImeEvent::Cancel if host.field.composition().is_none() => return,
            ImeEvent::Cancel => host.field.compose(""),
        }
        host.settle(fitted, input);
    })
    .is_some()
}

/// 🌊️ A paged paste: taken while a field is open, inserted once committed. Past the field's limit it is refused as a whole.
pub fn canvas_text_stream_start(stream: u64, declared_bytes: usize) -> bool {
    with_open(|host| host.stream = Some((stream, String::with_capacity(declared_bytes.min(STREAM_BYTES)), false))).is_some()
}

pub fn canvas_text_stream_chunk(stream: u64, text: &str) -> bool {
    with_open(|host| match &mut host.stream {
        Some((id, buffer, overflowed)) if *id == stream => {
            *overflowed |= buffer.len() + text.len() > STREAM_BYTES;
            if !*overflowed {
                buffer.push_str(text);
            }
            true
        }
        _ => false,
    })
    .unwrap_or(false)
}

/// ✅️ Ends the paged paste `stream`: `commit` inserts it, else it is dropped.
pub fn canvas_text_stream_end(stream: u64, commit: bool, input: &mut InputState<ActionDescriptor>) -> bool {
    with_open(|host| match host.stream.take() {
        Some((id, text, overflowed)) if id == stream => {
            if commit {
                let fitted = !overflowed && host.field.composed(&text);
                host.settle(fitted, input);
            }
            true
        }
        other => {
            host.stream = other;
            false
        }
    })
    .unwrap_or(false)
}

/// 🖱️ A press inside the text places the caret, two select the word, three the paragraph; a press outside commits and, on the
/// same canvas, goes no further. `true` when the field consumed the event.
pub fn canvas_text_button(x: f32, y: f32, down: bool, button: i16, extend: bool, now_ms: f64, over_canvas: bool, input: &mut InputState<ActionDescriptor>) -> bool {
    with_open(|host| {
        if !down {
            return std::mem::take(&mut host.dragging);
        }
        host.unfocused = false;
        let point = host.local(x, y);
        if !host.covers(point) {
            host.end(Some(false), input);
            return over_canvas;
        }
        if button != 0 {
            return true;
        }
        let (at, count, last_x, last_y) = host.click;
        let repeated = now_ms - at <= CLICK_MS && (x - last_x).abs() <= CLICK_DISTANCE && (y - last_y).abs() <= CLICK_DISTANCE;
        let count = if repeated { count + 1 } else { 1 };
        host.click = (now_ms, count, x, y);
        let offset = text_overlay_offset_at(host.lines(), point);
        match count {
            1 => host.field.place(offset, extend),
            2 => host.field.select_word(offset),
            _ => host.field.select_paragraph(offset),
        }
        host.dragging = count == 1;
        true
    })
    .unwrap_or(false)
}

/// ↔️ Extends the selection while the pressed pointer moves.
pub fn canvas_text_move(x: f32, y: f32) -> bool {
    with_open(|host| {
        if !host.dragging {
            return false;
        }
        let offset = text_overlay_offset_at(host.lines(), host.local(x, y));
        host.field.place(offset, true);
        true
    })
    .unwrap_or(false)
}

/// ♿️ What an assistive technology reads of the open field: its canvas, accessible name and typed value.
pub struct CanvasTextAccessibility {
    pub surface_id: String,
    pub label: String,
    pub value: String,
    /// 🔲️ The screen rectangle `[x, y, width, height]` around the laid-out lines.
    pub rect: Option<[f32; 4]>,
}

pub fn canvas_text_accessibility() -> Option<CanvasTextAccessibility> {
    with_open(|host| {
        let pieces = text_overlay_selection_pieces(host.lines(), 0, u32::MAX);
        let caret = text_overlay_caret_segment(host.lines(), 0).into_iter().flatten();
        let corners = pieces.into_iter().flatten().chain(caret).map(|corner| host.screen(corner)).collect::<Vec<_>>();
        let rect = corners.first().map(|first| {
            let [left, top, right, bottom] = corners.iter().fold([first[0], first[1], first[0], first[1]], |[l, t, r, b], [x, y]| [l.min(*x), t.min(*y), r.max(*x), b.max(*y)]);
            [left, top, right - left, bottom - top]
        });
        CanvasTextAccessibility { surface_id: host.surface_id.clone(), label: host.session.overlay().map_or_else(String::new, |overlay| overlay.label.clone()), value: host.field.value().to_owned(), rect }
    })
}

/// ♿️ Replaces the whole typed value, as an assistive technology sets a field.
pub fn canvas_text_set_value(value: &str, input: &mut InputState<ActionDescriptor>) -> bool {
    with_open(|host| {
        host.field.select_all();
        let fitted = host.field.composed(value);
        host.settle(fitted, input);
    })
    .is_some()
}

/// 🔎️ Whether the field is open over the canvas `surface_id`, whose other handles then stay hidden.
pub fn canvas_text_over(surface_id: &str) -> bool {
    with_open(|host| host.surface_id == surface_id).unwrap_or(false)
}

/// ⏱️ The clock the caret blinks on, in milliseconds.
pub fn canvas_text_clock_ms() -> f64 {
    semio_framework_job::default_now_ms().unwrap_or_default() as f64
}

/// 🪟️ Tells the field whether its window has focus; any input to the field means it does.
pub fn canvas_text_focus(focused: bool) {
    with_open(|host| host.unfocused = !focused);
}

/// ⏳️ Seconds until the caret next changes, the only time an idle open field needs a frame: `None` without a field, with a
/// selection, without focus or under reduced motion.
pub fn canvas_text_wake(now_ms: f64) -> Option<f64> {
    with_open(|host| {
        let (anchor, head) = host.field.selection();
        if host.still || host.unfocused || anchor != head {
            return None;
        }
        let elapsed = (now_ms - host.blink.1).max(0.0);
        Some(((elapsed / BLINK_MS).floor() + 1.0).mul_add(BLINK_MS, -elapsed) / 1000.0)
    })
    .flatten()
}

/// 🎨️ The screen quads over one canvas: `(corners, colour, is_caret)` for the selection, the composed range and the caret,
/// which blinks on `now_ms` and holds still without focus or under reduced motion.
pub fn canvas_text_quads(surface_id: &str, now_ms: f64, reduced_motion: bool) -> Vec<([[f32; 2]; 4], [f64; 4], bool)> {
    with_open(|host| {
        let Some(overlay) = host.session.overlay().filter(|_| host.surface_id == surface_id) else { return Vec::new() };
        let (color, size, lines) = (overlay.style.color, overlay.style.font_size, host.lines().to_vec());
        let (anchor, head) = host.field.selection();
        if host.blink.0 != head {
            host.blink = (head, now_ms);
        }
        host.still = reduced_motion;
        let mut quads: Vec<_> = text_overlay_selection_pieces(&lines, anchor, head).into_iter().map(|piece| (host.quad(piece), color, false)).collect();
        if let Some((from, to)) = host.field.composition() {
            let underline = text_overlay_selection_pieces(&lines, from, to).into_iter().map(|[top, next_top, next_bottom, bottom]| {
                let toward = |low: [f64; 2], high: [f64; 2]| {
                    let part = (size / 16.0 / (low[0] - high[0]).hypot(low[1] - high[1]).max(f64::MIN_POSITIVE)).min(1.0);
                    [low[0] + (high[0] - low[0]) * part, low[1] + (high[1] - low[1]) * part]
                };
                (host.quad([toward(bottom, top), toward(next_bottom, next_top), next_bottom, bottom]), color, true)
            });
            quads.extend(underline);
        }
        let lit = reduced_motion || host.unfocused || ((now_ms - host.blink.1).max(0.0) / BLINK_MS) as u64 % 2 == 0;
        if let Some([top, bottom]) = text_overlay_caret_segment(&lines, head).filter(|_| anchor == head && lit) {
            let scale = host.matrix[0].hypot(host.matrix[1]).max(f64::MIN_POSITIVE);
            let length = (bottom[0] - top[0]).hypot(bottom[1] - top[1]).max(f64::MIN_POSITIVE);
            let [wx, wy] = [(bottom[1] - top[1]) / length * 1.5 / scale, (top[0] - bottom[0]) / length * 1.5 / scale];
            quads.push((host.quad([top, [top[0] + wx, top[1] + wy], [bottom[0] + wx, bottom[1] + wy], bottom]), color, true));
        }
        quads
    })
    .unwrap_or_default()
}

/// 🈶️ What the window's input method must do: follow the caret while a field is open, and be released once after.
pub fn canvas_text_ime() -> Option<ImeDirective> {
    let cursor = with_open(|host| {
        let [top, bottom] = text_overlay_caret_segment(host.lines(), host.field.selection().1)?;
        let ([x, y], [to_x, to_y]) = (host.screen(top), host.screen(bottom));
        Some(ImeDirective::Enable { cursor_bounds: ui_render::Bounds::new(x.min(to_x), y.min(to_y), (to_x - x).abs().max(1.0), (to_y - y).abs().max(1.0)) })
    })
    .flatten();
    CANVAS_TEXT_IME.with(|cell| {
        let enabled = std::mem::replace(&mut *cell.borrow_mut(), cursor.is_some());
        cursor.or_else(|| enabled.then_some(ImeDirective::Disable))
    })
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
