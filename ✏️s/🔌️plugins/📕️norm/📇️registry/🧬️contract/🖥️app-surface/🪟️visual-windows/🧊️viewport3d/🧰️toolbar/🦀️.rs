//! 🧰️ The viewport toolbar and window panel: field picker and playback transport above the `world-3d` surface, the one place every Eurocode viewport window renders its dynamics. See the viewport3d crate.

use crate::viewport3d::config::{CameraPreset, ColourRamp, Lang, SectionPlane, Viewport3dWindowConfig};
use semio_framework_value::{DslValue, FromValue};
use crate::viewport3d::fields;
use crate::lane_overlays::{apply, LaneOverlays};
use crate::ViewLane;
use crate::viewport3d::lowering::{lower_dynamic, ViewportInputs};
use crate::viewport3d::measure::MeasureState;
use crate::viewport3d::parts::BasicTessellator;
use crate::viewport3d::playback::{self, PlaybackState, ACTION_SEEK, ACTION_SELECT_TRACK, ACTION_SET_ACTIVE_FIELD, ACTION_SET_SPEED, ACTION_STEP, ACTION_TOGGLE_PLAY};
use semio_s_plugin_norm_structural_scene::{Handle, LocalizedCopy, StructuralScene, Vec3};
use crate::viewport3d::window::render_viewport_page;
use crate::*;

pub const VIEWPORT_TOOLBAR_ID: &str = "norm-viewport-toolbar";
pub const VIEWPORT_FIELD_SECTION_ID: &str = "norm-viewport-fields";
pub const VIEWPORT_PLAYBACK_SECTION_ID: &str = "norm-viewport-playback";
pub const VIEWPORT_INSERT_SECTION_ID: &str = "norm-viewport-insert";
pub const PLAYBACK_SPEEDS: [f64; 3] = [0.5, 1.0, 2.0];

/// 🎛️ Everything a viewport window renders from besides the scene: the persisted local-only configuration, the ephemeral transport state and the live lanes (grips, open drag, insert ghost, other users).
#[derive(Clone, Debug, Default)]
pub struct ViewportView<'a> {
    pub config: Viewport3dWindowConfig,
    pub playback: PlaybackState,
    pub lanes: LaneOverlays,
    pub lane: ViewLane,
    pub tree_context: Option<(&'a semio_plugin::ViewModel, &'a str)>,
}

impl ViewportView<'_> {
    /// 🎞️ The view with the live lane folded in: the lane's colour field, speed, camera preset, colour ramp, deformation scale and section replace the configured ones, its hidden layers join them, and a lane track that the scene has becomes the transport state at its snapped value; an unknown or absent track keeps the explicit playback.
    pub fn resolved(&self, scene: &StructuralScene) -> Self {
        let mut config = self.config.clone();
        config.active_field = self.lane.active_field.clone().or(config.active_field);
        config.playback_speed = self.lane.speed;
        if let Some(preset) = self.lane.camera.preset.as_ref().and_then(|preset| CameraPreset::from_value(DslValue::String(preset.clone())).ok()) {
            config.preset = preset;
        }
        if let Some(ramp) = self.lane.colour_map.as_ref().and_then(|ramp| ColourRamp::from_value(DslValue::String(ramp.clone())).ok()) {
            config.ramp = ramp;
        }
        config.hidden_layers.extend(self.lane.hidden_layers.iter().cloned());
        config.deformation_scale = self.lane.deformation_scale.unwrap_or(config.deformation_scale);
        config.section = self.lane.section.map(|height| SectionPlane { origin: Vec3::new(0.0, 0.0, height), normal: Vec3::new(0.0, 0.0, 1.0), cap: true }).or(config.section);
        let playback = match self.lane.track.as_deref().and_then(|id| playback::find(&scene.tracks, id)) {
            Some(track) => {
                let selected = PlaybackState { track: Some(track.id.clone()), playing: self.lane.playing, clock: self.lane.clock, ..PlaybackState::default() };
                let at = playback::reduce(&selected, &scene.tracks, self.lane.speed, &playback::PlaybackCommand::Seek(self.lane.value.unwrap_or(track.min)));
                PlaybackState { playing: self.lane.playing, clock: self.lane.clock, ..at }
            }
            None => self.playback.clone(),
        };
        Self { config, playback, ..self.clone() }
    }
}

/// 🌐️ The text of a localized copy in the shell locale.
pub fn text_of(copy: &LocalizedCopy, locale: Locale) -> String {
    if locale == Locale::De { copy.de.clone() } else { copy.en.clone() }
}

fn mark(on: bool) -> &'static str {
    if on { "●" } else { "○" }
}

pub const VIEWPORT_ACT_TOOL: &str = "viewportAct";

fn row(controller_id: &'static str, id: String, label: String, action: &str, text: Option<&str>, number: Option<f64>) -> UiAssemblyResult<BuiltNode> {
    let mut args = vec![("action", ui_value_text(action)?)];
    if let Some(text) = text { args.push(("text", ui_value_text(text)?)); }
    if let Some(number) = number { args.push(("number", UiValue::Number(number))); }
    tree_item_with_action(id, norm_ui_label(label)?, None, norm_action(controller_id, VIEWPORT_ACT_TOOL, Some(action_args_map(args)?))?)
}

/// ➕ The armed tool of the insert palette: the spec of the ghost that follows the cursor.
fn armed_spec<'a>(view: &'a ViewportView<'_>) -> Option<&'a str> {
    match view.lanes.frame.transient.ghost.as_ref().map(|ghost| &ghost.source) {
        Some(crate::GhostSource::Insert { spec, .. }) => Some(spec.as_str()),
        _ => None,
    }
}

/// ➕ The Select row disarms the tool, followed by the insert tools of the live editor.
fn insert_row(view: &ViewportView, index: usize, locale: Locale, controller_id: &'static str) -> UiAssemblyResult<BuiltNode> {
    let armed = armed_spec(view);
    if index == 0 {
        return tree_item_with_action("norm-viewport.insert.off", norm_ui_label(format!("{} {}", mark(armed.is_none()), chrome("Select", "Auswählen", locale)))?, None, norm_action(controller_id, "clearPreview", None)?);
    }
    let entry = &view.lanes.palette[index - 1];
    let label = if locale == Locale::De { &entry.label_de } else { &entry.label_en };
    let args = action_args_map(vec![("insertSpec", ui_value_text(&entry.id)?)])?;
    tree_item_with_action(format!("norm-viewport.insert.{}", entry.id), norm_ui_label(format!("{} {} {label}", mark(armed == Some(entry.id.as_str())), chrome("Insert", "Einfügen", locale)))?, None, norm_action(controller_id, "previewRemedy", Some(args))?)
}

/// 🕹️ The gesture bindings of the world surface of a live editor: pointer phases (`delta` streams, `commit` releases, `abort` cancels) drive the handle drag through `setFields`; an armed insert tool also binds hover (ghost at the snapped cursor) and drop (one placement). The host merges the pick id (`handle`), the drag parameter (`s`, `origin`), the modifiers and the cursor (`at`) under the static arguments.
fn gesture_bindings(view: &ViewportView, controller_id: &'static str) -> UiAssemblyResult<Vec<ui::ActionBinding>> {
    let mut bindings = Vec::new();
    let mut bind = |trigger: ui::Trigger, action: &str, args: Vec<(&str, UiValue)>| -> UiAssemblyResult<()> {
        let (action, args) = norm_action(controller_id, action, Some(action_args_map(args)?))?;
        bindings.push(ui::ActionBinding { trigger, action, args, capability: None });
        Ok(())
    };
    for (trigger, phase) in [(ui::Trigger::Delta, "stream"), (ui::Trigger::Commit, "commit"), (ui::Trigger::Abort, "abort")] {
        bind(trigger, "setFields", vec![("phase", ui_value_text(phase)?)])?;
    }
    if let Some(spec) = armed_spec(view) {
        bind(ui::Trigger::HoverPreview, "previewRemedy", vec![("insertSpec", ui_value_text(spec)?)])?;
        bind(ui::Trigger::Drop, "setFields", vec![("placeSpec", ui_value_text(spec)?)])?;
    }
    Ok(bindings)
}

fn field_row(choices: &[fields::FieldChoice], index: usize, active: Option<&str>, locale: Locale, controller_id: &'static str) -> UiAssemblyResult<BuiltNode> {
    if index == 0 {
        return row(controller_id, "norm-viewport.field.utilisation".into(), format!("{} {}", mark(active.is_none()), chrome("Utilisation", "Ausnutzung", locale)), ACTION_SET_ACTIVE_FIELD, Some(""), None);
    }
    let choice = &choices[index - 1];
    row(controller_id, format!("norm-viewport.field.{}", choice.id), format!("{} {}", mark(active == Some(choice.id.as_str())), text_of(&choice.title, locale)), ACTION_SET_ACTIVE_FIELD, Some(choice.id.as_str()), None)
}

const PLAYBACK_TRANSPORT_ROWS: usize = 3;

fn playback_row(scene: &StructuralScene, view: &ViewportView, index: usize, locale: Locale, controller_id: &'static str) -> UiAssemblyResult<BuiltNode> {
    let state = &view.playback;
    let speed = view.config.playback_speed;
    if index == 0 {
        return row(controller_id, "norm-viewport.track.none".into(), format!("{} {}", mark(state.track.is_none()), chrome("Static view", "Statische Ansicht", locale)), ACTION_SELECT_TRACK, Some(""), None);
    }
    if let Some(track) = scene.tracks.get(index - 1) {
        return row(controller_id, format!("norm-viewport.track.{}", track.id), format!("{} {}", mark(state.track.as_deref() == Some(track.id.as_str())), text_of(&track.label, locale)), ACTION_SELECT_TRACK, Some(track.id.as_str()), None);
    }
    let track = state.track.as_deref().and_then(|id| playback::find(&scene.tracks, id)).ok_or_else(|| ui_error("viewport.playback.track"))?;
    let index = index - scene.tracks.len() - 1;
    if index == 0 {
        let readout = text_of(&playback::readout(track, state.value), locale);
        let transport = if state.playing { chrome("Pause", "Anhalten", locale) } else { chrome("Play", "Abspielen", locale) };
        return row(controller_id, "norm-viewport.play".into(), format!("{transport} · {readout}"), ACTION_TOGGLE_PLAY, None, None);
    }
    let steps = [("back", "Step back", "Schritt zurück", -1.0), ("forward", "Step forward", "Schritt vor", 1.0)];
    if let Some((id, en, de, direction)) = steps.get(index - 1).copied() {
        return row(controller_id, format!("norm-viewport.step-{id}"), chrome(en, de, locale), ACTION_STEP, None, Some(direction));
    }
    let index = index - PLAYBACK_TRANSPORT_ROWS;
    if let Some(key) = track.keyframes.get(index) {
        let current = (key.at - state.value).abs() < track.step / 2.0;
        return row(controller_id, format!("norm-viewport.seek.{index}"), format!("{} {}", mark(current), text_of(&key.caption, locale)), ACTION_SEEK, None, Some(key.at));
    }
    let choice = PLAYBACK_SPEEDS[index - track.keyframes.len()];
    row(controller_id, format!("norm-viewport.speed.{choice}"), format!("{} {} ×{choice}", mark((speed - choice).abs() < 1e-9), chrome("Speed", "Geschwindigkeit", locale)), ACTION_SET_SPEED, None, Some(choice))
}

const VIEWPORT_TOOLBAR_ROW_BUDGET: usize = 64;

fn toolbar_section(tree: PanelTreeBuilder, windows: &TreeWindows<'_>, id: &str, label: String, rows: usize, windowed: bool, row: impl Fn(usize) -> UiAssemblyResult<BuiltNode>) -> UiAssemblyResult<PanelTreeBuilder> {
    let label = Some(norm_ui_label(label)?);
    if windowed {
        tree.window_indexed_section(windows, id, label, true, rows, row)
    } else {
        tree.section(id, label, true, ui_node_list((0..rows).map(row))?)
    }
}

/// 🧰️ The viewport toolbar and its maximum retained node count across host window requests.
pub fn render_toolbar(scene: &StructuralScene, view: &ViewportView, locale: Locale, controller_id: &'static str) -> UiAssemblyResult<(Option<BuiltNode>, usize)> {
    let fields = fields::available(scene);
    let insert = view.lanes.palette.len();
    let controls = view.playback.track.as_deref().and_then(|id| playback::find(&scene.tracks, id)).map_or(0, |track| PLAYBACK_TRANSPORT_ROWS + track.keyframes.len() + PLAYBACK_SPEEDS.len());
    let menus = [
        (VIEWPORT_FIELD_SECTION_ID, if fields.is_empty() { 0 } else { fields.len() + 1 }),
        (VIEWPORT_PLAYBACK_SECTION_ID, if scene.tracks.is_empty() { 0 } else { scene.tracks.len() + 1 + controls }),
        (VIEWPORT_INSERT_SECTION_ID, if insert == 0 { 0 } else { insert + 1 }),
    ];
    let total = menus.iter().map(|(_, rows)| rows).sum::<usize>();
    if total == 0 { return Ok((None, 0)); }
    let fixed = menus.iter().map(|(_, rows)| *rows).filter(|rows| *rows <= semio_ui_contract::UI_FIXED_LIST_ITEMS).sum::<usize>();
    let window_all = total > VIEWPORT_TOOLBAR_ROW_BUDGET && fixed >= VIEWPORT_TOOLBAR_ROW_BUDGET;
    let windowed = |rows| rows > semio_ui_contract::UI_FIXED_LIST_ITEMS || (window_all && rows > 0);
    let count = menus.iter().filter(|(_, rows)| windowed(*rows)).count();
    let reserve = if window_all { 0 } else { fixed.min(VIEWPORT_TOOLBAR_ROW_BUDGET) };
    let cap = (VIEWPORT_TOOLBAR_ROW_BUDGET - reserve) / count.max(1);
    let reserved_nodes = 1 + menus.iter().filter(|(_, rows)| *rows > 0)
        .map(|(_, rows)| 1 + if windowed(*rows) { (*rows).min(cap) } else { *rows }).sum::<usize>();
    let body = view.tree_context.map_or(VIEWPORT_TOOLBAR_ID, |(_, body)| body);
    let host = view.tree_context.map(|(host, _)| host);
    let mut bounded = semio_plugin::ViewModel::new(locale, semio_ui_locale::Terminology::Native);
    bounded.tree_windows = menus.into_iter().filter(|(_, rows)| windowed(*rows)).map(|(id, _)| {
        let request = host.and_then(|host| host.tree_windows.iter().find(|request| request.body_key == body && request.node_key == id));
        semio_plugin::TreeWindowRequest {
            body_key: body.into(), node_key: id.into(), open: request.and_then(|request| request.open),
            offset: request.map_or(0, |request| request.offset), rows: request.map_or(cap as u32, |request| request.rows.min(cap as u32)),
        }
    }).collect();
    let windows = TreeWindows::for_body(&bounded, body);
    let mut tree = PanelTreeBuilder::new(VIEWPORT_TOOLBAR_ID)?;
    let [(_, field_count), (_, playback_count), (_, insert_count)] = menus;
    if field_count != 0 {
        tree = toolbar_section(tree, &windows, VIEWPORT_FIELD_SECTION_ID, chrome("Field", "Feld", locale), field_count, windowed(field_count), |index| field_row(&fields, index, view.config.active_field.as_deref(), locale, controller_id))?;
    }
    if playback_count != 0 {
        tree = toolbar_section(tree, &windows, VIEWPORT_PLAYBACK_SECTION_ID, chrome("Playback", "Wiedergabe", locale), playback_count, windowed(playback_count), |index| playback_row(scene, view, index, locale, controller_id))?;
    }
    if insert_count != 0 {
        let row = |index| {
            let index = if windowed(insert_count) { index } else { (index + 1) % insert_count };
            insert_row(view, index, locale, controller_id)
        };
        tree = toolbar_section(tree, &windows, VIEWPORT_INSERT_SECTION_ID, chrome("Insert", "Einfügen", locale), insert_count, windowed(insert_count), row)?;
    }
    tree.build().map(|node| (Some(node), reserved_nodes))
}

/// ✋️ The id of the control tree of the viewport panel: the Edit menu of touch devices and the nudge buttons.
pub const VIEWPORT_TOUCH_ID: &str = "norm-viewport-touch";

/// ✋️ The nudge buttons of the grips of the selection, how a tap or a keyboard moves a handle without dragging it: per grip a minus and a plus row named with grip, direction and step that nudge the bound field by one schema step (Shift and Alt scale are the keyboard's). A row carries the flat gesture that commits the nudged parameter in one `setFields` (the pointer drag's commit, freed from snapping so a step never snaps back), and says the current value as its description; a grip at its limit gets a row that says so. `focused` narrows the list to one grip.
pub fn nudge_rows(lanes: &LaneOverlays, locale: Locale, controller_id: &'static str) -> UiAssemblyResult<Vec<BuiltNode>> {
    use crate::accessibility::screen_reader::handle_value_text;
    use crate::direct_manipulation::{nudge, Modifiers};
    let lang = Lang::of(locale);
    let mut rows = Vec::new();
    for handle in lanes.handles.iter().filter(|handle| lanes.focused.as_deref().map_or(true, |id| id == handle.id)) {
        let at = lanes.rest_of(handle);
        let name = text_of(&handle.accessible_name, locale);
        let value = handle_value_text(handle, at, lang);
        for (id, sign, direction) in [("minus", "\u{2212}", -1.0), ("plus", "+", 1.0)] {
            let to = nudge(handle, at, direction, Modifiers::NONE).s;
            let row_id = format!("norm-viewport.nudge.{}.{id}", handle.id);
            let step = handle.writes.first().map_or_else(|| (to - at).abs(), |write| (write.value_at(to) - write.value_at(at)).abs());
            let unit = handle.writes.first().map_or("", |write| write.unit.as_str());
            let choice = handle.writes.first().is_some_and(|write| write.quantise.is_some());
            let verb = if direction < 0.0 { chrome("decrease", "verringern", locale) } else { chrome("increase", "erhöhen", locale) };
            let amount = if choice { format!("{} {}", chrome("to", "auf", locale), handle_value_text(handle, to, lang)) } else { format!("{} {} {unit}", chrome("by", "um", locale), crate::viewport3d::overlays::number(step, lang == Lang::De, 3)).trim_end().to_string() };
            let label = norm_ui_label(if lang == Lang::De { format!("{sign} {name}: {amount} {verb}") } else { format!("{sign} {name}: {verb} {amount}") })?;
            rows.push(if (to - at).abs() > f64::EPSILON {
                let args = action_args_map(vec![("handle", ui_value_text(&handle.id)?), ("s", UiValue::Number(to)), ("origin", UiValue::Number(at)), ("phase", ui_value_text("commit")?), ("ctrl", UiValue::Bool(true))])?;
                tree_item_with_action(row_id, label, Some(value.clone()), norm_action(controller_id, "setFields", Some(args))?)?
            } else {
                tree_item_desc(row_id, label, Some(chrome("At the limit", "Am Grenzwert", locale)))?
            });
        }
    }
    Ok(rows)
}

/// 📢️ The values of the grips of the selection in one line, a polite live region: a step a button or a key takes is read out.
pub fn nudge_readout(lanes: &LaneOverlays, locale: Locale) -> UiAssemblyResult<Option<BuiltNode>> {
    use crate::accessibility::screen_reader::handle_value_text;
    use semio_plugin::HasBase;
    let lang = Lang::of(locale);
    let values: Vec<String> = lanes.handles.iter().filter(|handle| lanes.focused.as_deref().map_or(true, |id| id == handle.id)).map(|handle| format!("{}: {}", text_of(&handle.accessible_name, locale), handle_value_text(handle, lanes.rest_of(handle), lang))).collect();
    if values.is_empty() {
        return Ok(None);
    }
    let builder = ui::text(norm_ui_label(values.join(" · "))?).try_id(format!("{VIEWPORT_TOUCH_ID}.values")).map_err(|_| ui_error("ui.node.id"))?;
    builder.live(semio_ui_contract::Liveness::Polite).try_build().map(Some).map_err(|_| ui_error("ui.node.build"))
}

/// 🖐️ The controls of the viewport panel of a live editor beside its surface: the Edit menu while the view lane holds it open ([`render_touch_menu`] over the entries the published selection, clip and governing check allow, with a row that closes it; its accessibility nodes are published for the screen reader; the shell hook closes it on an outside tap or Escape) and the nudge rows of the selected grips, open on a device whose profile asks for nudge buttons and collapsed under one line elsewhere. On such a device and with the menu open the tree is a touch tree: every row is at least 44 px tall. `None` when neither applies.
pub fn render_touch_controls(view: &ViewportView, device: Option<crate::viewport3d::config::DeviceClass>, domain_id: &str, locale: Locale, controller_id: &'static str) -> UiAssemblyResult<Option<BuiltNode>> {
    let tapped = device.is_some_and(|class| crate::device_profiles::device_profile(class).nudge_buttons);
    let nudges = match device {
        Some(_) => nudge_rows(&view.lanes, locale, controller_id)?,
        None => Vec::new(),
    };
    crate::note_touch_menu(domain_id, view.lane.menu);
    if !view.lane.menu && nudges.is_empty() {
        return Ok(None);
    }
    let mut tree = PanelTreeBuilder::new(VIEWPORT_TOUCH_ID)?;
    if tapped || view.lane.menu {
        tree = tree.presentation(semio_ui_contract::TreePresentation::Touch);
    }
    if view.lane.menu {
        let context = crate::host_context();
        let entries = crate::touch_menu(context.ids.len(), context.clip_json.is_some(), crate::host_focus());
        crate::publish_touch_menu_access(domain_id, &entries, Lang::of(locale));
        let close = row(controller_id, "norm-viewport.touch.close".into(), chrome("Close menu", "Menü schließen", locale), VIEW_ACTION_MENU, None, Some(0.0))?;
        tree = tree.section(format!("{VIEWPORT_TOUCH_ID}.edit"), None, true, ui_node_list([crate::render_touch_menu(&entries, controller_id, locale)?, close].into_iter().map(Ok))?)?;
    }
    let mut pending = nudges.into_iter().peekable();
    for page in 0.. {
        if pending.peek().is_none() {
            break;
        }
        let rows = ui_node_list(pending.by_ref().take(semio_ui_contract::UI_FIXED_LIST_ITEMS).map(Ok))?;
        let id = if page == 0 { format!("{VIEWPORT_TOUCH_ID}.nudge") } else { format!("{VIEWPORT_TOUCH_ID}.nudge.{page}") };
        tree = tree.section(id, Some(norm_ui_label(chrome("Move with buttons", "Mit Knöpfen verschieben", locale))?), tapped, rows)?;
    }
    tree.build().map(Some)
}

/// ⌨️ The id of the keyboard help section of the viewport panel.
pub const VIEWPORT_HELP_SECTION_ID: &str = "norm-viewport-help";

const VIEWPORT_HELP_LIST_ID: &str = "norm-viewport-help.list";
const VIEWPORT_HELP_PAGE_ROWS: usize = 16;

/// ⌨️ Pages all shortcuts with their scope and platform's key chord when the host opens help.
pub fn render_shortcut_help(windows: &TreeWindows<'_>, locale: Locale, mac: bool) -> UiAssemblyResult<BuiltNode> {
    use crate::accessibility::focus_order::{chord_text, shortcuts, Scope};
    let all = shortcuts();
    let slice = windows.slice(VIEWPORT_HELP_LIST_ID, false, all.len());
    let scopes = [(Scope::Global, "Everywhere", "Überall"), (Scope::Viewport, "3D model", "3D-Modell"), (Scope::Handle, "Handle", "Griff")];
    let rows = scopes.into_iter().flat_map(|(scope, en, de)| all.iter().enumerate().filter(move |(_, shortcut)| shortcut.scope == scope).map(move |(index, shortcut)| {
        let detail = format!("{} · {}", chord_text(shortcut.chord, mac), chrome(en, de, locale));
        tree_item_desc(format!("norm-viewport.help.{index}"), norm_ui_label(text_of(&shortcut.label, locale))?, Some(detail))
    }));
    let label = norm_ui_label(chrome("Keyboard shortcuts", "Tastenkürzel", locale))?;
    let section = ui::tree_section(label).try_id(VIEWPORT_HELP_LIST_ID).map_err(|_| ui_error("ui.node.id"))?
        .default_open(false).window(TreeWindows::window(&slice))
        .try_children(rows.skip(slice.offset).take(slice.len.min(VIEWPORT_HELP_PAGE_ROWS)).collect::<UiAssemblyResult<Vec<_>>>()?).map_err(|_| ui_error("ui.node.children"))?
        .try_build().map_err(|_| ui_error("ui.node.build"))?;
    ui::tree().try_id(VIEWPORT_HELP_SECTION_ID).map_err(|_| ui_error("ui.node.id"))?
        .try_child(section).map_err(|_| ui_error("ui.node.child"))?.try_build().map_err(|_| ui_error("ui.node.build"))
}

/// 🎥️ The lowered viewport of a resolved view with the live lanes applied; the frame target of the view lane chooses what the camera shows (`selection`, `worst` or the whole scene), without one a held check (a click or a stepping shortcut selected it) frames the selected entities; the orbit, pan and zoom of the lane then move that camera.
pub fn lowered_viewport(scene: &StructuralScene, view: &ViewportView, selected: &[String], lang: Lang) -> crate::viewport3d::lowering::LoweredViewport {
    let measure = MeasureState::default();
    let inputs = ViewportInputs { config: &view.config, selected, hovered: None, measure: &measure, lang };
    let mut lowered = apply(lower_dynamic(scene, &inputs, &view.playback, &BasicTessellator::default()), scene, &view.lanes);
    let ids = || selected.iter().filter_map(|address| match crate::viewport3d::picking::resolve(scene, address) { Some(crate::viewport3d::picking::PickTarget::Entity { entity, .. }) => Some(entity.id), _ => None }).collect::<Vec<String>>();
    match view.lane.frame.as_deref() {
        Some("selection") => lowered.camera = crate::viewport3d::camera::fit_selection(scene, &ids(), view.config.preset),
        Some("worst") => lowered.camera = crate::viewport3d::camera::fit_worst(scene, view.config.preset),
        Some(_) => {}
        None if view.lane.check.is_some() => lowered.camera = crate::viewport3d::camera::fit_selection(scene, &ids(), view.config.preset),
        None => {}
    }
    let camera = &view.lane.camera;
    if camera.zoom.is_some() || [camera.yaw, camera.pitch, camera.pan_x, camera.pan_y].iter().any(|moved| *moved != 0.0) {
        lowered.camera = crate::viewport3d::camera::adjust(lowered.camera, camera.yaw, camera.pitch, camera.pan_x, camera.pan_y, camera.zoom.unwrap_or(1.0));
    }
    lowered
}

const VIEWPORT_SCENE_PAGER_ID: &str = "norm-viewport-scene-page";
const VIEWPORT_SCENE_PAGER_NODES: usize = 4;

fn scene_pager(page: usize, total: usize, locale: Locale, controller_id: &'static str) -> UiAssemblyResult<BuiltNode> {
    let page_number = page + 1;
    let label = if locale == Locale::De { format!("Modellseite {page_number} von {total}") } else { format!("Model page {page_number} of {total}") };
    let mut rows = Vec::new();
    if page > 0 {
        rows.push(row(controller_id, format!("{VIEWPORT_SCENE_PAGER_ID}.previous"), chrome("Previous model page", "Vorherige Modellseite", locale), VIEW_ACTION_SCENE_PAGE, None, Some((page - 1) as f64))?);
    }
    if page_number < total {
        rows.push(row(controller_id, format!("{VIEWPORT_SCENE_PAGER_ID}.next"), chrome("Next model page", "Nächste Modellseite", locale), VIEW_ACTION_SCENE_PAGE, None, Some(page_number as f64))?);
    }
    PanelTreeBuilder::new(VIEWPORT_SCENE_PAGER_ID)?.section(format!("{VIEWPORT_SCENE_PAGER_ID}.controls"), Some(norm_ui_label(label)?), true, ui_node_list(rows.into_iter().map(Ok))?)?.build()
}

fn viewport_node_count(node: &BuiltNode) -> usize {
    1 + node.children.iter().map(viewport_node_count).sum::<usize>()
}

/// 🧊️ The viewport panel of a window: lowers the scene at the transport state and stacks the toolbar above the `world-3d` surface.
pub fn render_viewport_panel(body_key: &str, scene: &StructuralScene, view: &ViewportView, selected: &[String], domain_id: &str, controller_id: &'static str, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let lang = Lang::of(locale);
    let view = &view.resolved(scene);
    publish_resting_viewport_access(domain_id, scene, selected, &view.lanes.handles, &|handle| view.lanes.rest_of(handle), lang);
    let lowered = lowered_viewport(scene, view, selected, lang);
    let (toolbar, toolbar_nodes) = render_toolbar(scene, view, locale, controller_id)?;
    let mut children: Vec<BuiltNode> = toolbar.into_iter().collect();
    let touch = if crate::controller_is_live(controller_id) && controller_id.ends_with("#editor") {
        render_touch_controls(view, crate::device_profiles::current_device(), domain_id, locale, controller_id)?
    } else { None };
    let additional_nodes = toolbar_nodes + touch.as_ref().map_or(0, viewport_node_count) + usize::from(touch.is_some()) + 1 + VIEWPORT_SCENE_PAGER_NODES + 2 + VIEWPORT_HELP_PAGE_ROWS;
    let device = crate::device_profiles::current_device();
    let readout = if touch.is_some() { nudge_readout(&view.lanes, locale)? } else { None };
    let above = view.lane.menu || device.is_some_and(|class| crate::device_profiles::device_profile(class).nudge_buttons);
    let (before, after) = if above { (touch.into_iter().chain(readout).collect::<Vec<_>>(), Vec::new()) } else { (Vec::new(), touch.into_iter().chain(readout).collect()) };
    children.extend(before);
    let windows = view.tree_context.map_or_else(TreeWindows::unhosted, |(host, body)| TreeWindows::for_body(host, body));
    children.push(render_shortcut_help(&windows, locale, cfg!(target_os = "macos"))?);
    let (mut surface, page, total) = render_viewport_page(body_key, &lowered, domain_id, view.config.sun, view.lane.scene_page as usize, additional_nodes, &chrome("Model view", "Modellansicht", locale))?;
    if crate::controller_is_live(controller_id) && controller_id.ends_with("#editor") {
        for binding in gesture_bindings(view, controller_id)? {
            surface.bindings.try_push(binding).map_err(|_| ui_error("ui.node.binding"))?;
        }
    }
    if total > 1 {
        children.push(scene_pager(page, total, locale, controller_id)?);
    }
    children.push(surface);
    children.extend(after);
    ui::column().try_children(children).map_err(|_| ui_error("ui.node.children"))?.try_build().map_err(|_| ui_error("ui.node.build"))
}
