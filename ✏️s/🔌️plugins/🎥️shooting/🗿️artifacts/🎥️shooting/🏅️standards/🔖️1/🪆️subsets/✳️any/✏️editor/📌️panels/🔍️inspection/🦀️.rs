//! 🔍️ Shooting inspector — edits every selected shot (else the active one) through semantic field controls; disagreeing values read as mixed.

use crate::editor::shooting::ui_helpers_and_io::{paper_name, rounded_text, section_preset_normal, sheet_ids, sheet_of, style_preset, target_shots, MIXED_VALUE, SECTION_PRESETS, STYLE_PRESETS};
use crate::editor::shooting::config::ShootingConfig;
use crate::editor::shooting::terminology::ShootingLabels;
use crate::editor::shooting::transient::{ShootingModelLayers, ShootingTransient};
use crate::mutations::patch_shot_camera::PatchShotCamera;
use crate::standards::v1::subsets::any::io::text::snapshot::shooting_shot_assets;
use crate::editor::shooting::ui_helpers_and_io::{shooting_action, ui_capacity_error, ui_label, ui_text, ui_value_list, ui_value_map, ui_value_text};
use semio_plugin::ui_node_list;
use crate::{ShootingDrawing, ShootingLayerMapping, ShootingShot, ShootingSnapshot, SHOOTING_DOCUMENT_SCHEMA};
use semio_plugin::plugin_app_close_prelude::{InputKind, Trigger};
use semio_plugin::{Buildable, HasBase, HasChildren};
use semio_plugin::tree_item;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::{reference_picker_item, tree_window_item, TreeWindows, TREE_WINDOW_BODY_NODE_BUDGET};
use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_LABEL;
use semio_ui_contract::{input, BuiltNode, ToggleAppearance, UiNumberBound, UiNumberLimits, UI_DOCUMENT_NODES};

//#region 🔖️Constants
pub const SHOOTING_PLAY_BODY_INSPECTION: &str = "shooting.play.inspection";
const ROOT: &str = "shooting-play-inspector";
/// 🏷️ The controls of one layer's style group, in row order; a mapped layer adds `reset`.
const LAYER_STYLE_PROPERTIES: [&str; 7] = ["target", "merge", "color", "width", "fillColor", "opacity", "reset"];
/// 📏️ Longest layer name in bytes whose edit field still fits one UI text.
const LAYER_NAME_EDIT_BYTES: usize = semio_ui_contract::UI_TEXT_MAX_BYTES - "layerMapping:fillColor:".len();
/// 🫥️ The choice value of a select that nothing has been chosen in.
const UNCHOSEN: &str = "custom";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_INSPECTION_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_INSPECTION_LABEL, "Inspektion"),
        group: PanelGroup::Details,
        body_key: Some(SHOOTING_PLAY_BODY_INSPECTION.into()),
        children: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
fn control_row(row_id: &str, label: &str, control: BuiltNode) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    semio_ui_contract::tree_item(ui_label(label)?)
        .try_id(row_id)
        .map_err(|_| ui_capacity_error())?
        .try_child(control)
        .map_err(|_| ui_capacity_error())?
        .try_build()
        .map_err(|_| ui_capacity_error())
}

/// 🎯️ Preserves the stored coordinate through editing and treats both signed zeros as the same coordinate.
fn coordinate_text(value: f64) -> String {
    if value == 0.0 { "0".into() } else { value.to_string() }
}

fn picker_color(value: &str) -> std::borrow::Cow<'_, str> {
    if let Some(hex) = value.strip_prefix('#').filter(|hex| hex.len() == 3) {
        let mut full = String::from("#");
        for digit in hex.chars() {
            full.push(digit);
            full.push(digit);
        }
        return full.into();
    }
    value.into()
}

enum Field<'a> {
    Input(InputKind),
    Choice(&'a [(&'a str, &'a str)]),
    Slider { max: f64 },
    Toggle,
    Button(&'a str),
}

/// 🎯️ The shots the inspector edits together; the first one supplies the value a control cannot leave empty.
struct Edited<'a> {
    shots: Vec<&'a ShootingShot>,
    primary: &'a ShootingShot,
    labels: &'a ShootingLabels,
}

impl Edited<'_> {
    fn mixed<T: PartialEq>(&self, get: impl Fn(&ShootingShot) -> T) -> bool {
        let first = get(self.primary);
        self.shots.iter().any(|shot| get(shot) != first)
    }

    fn ids(&self) -> semio_plugin::UiAssemblyResult<semio_plugin::UiValue> {
        let ids = self.shots.iter().map(|shot| ui_value_text(&shot.id)).collect::<semio_plugin::UiAssemblyResult<Vec<_>>>()?;
        ui_value_list(ids)
    }

    fn field(&self, name: &str, label: &str, field: Field<'_>, get: impl Fn(&ShootingShot) -> String) -> semio_plugin::UiAssemblyResult<BuiltNode> {
        self.control(name, name, label, field, get)
    }

    /// 🎛️ One control that patches `target` on every edited shot and is identified by `name`.
    fn control(&self, name: &str, target: &str, label: &str, field: Field<'_>, get: impl Fn(&ShootingShot) -> String) -> semio_plugin::UiAssemblyResult<BuiltNode> {
        let id = format!("{ROOT}.shot.{name}");
        let mixed = self.mixed(&get);
        let first = get(self.primary);
        let caption = if mixed { format!("{label} ({})", self.labels.mixed.as_str()) } else { label.to_owned() };
        let label = caption.as_str();
        let field_args = [("field", ui_value_text(target)?), ("shotIds", self.ids()?)];
        let args = match field {
            Field::Button(_) => ui_value_map(field_args.into_iter().chain([("value", ui_value_text(&first)?)]))?,
            _ => ui_value_map(field_args)?,
        };
        let (action, args) = shooting_action("patchShots", Some(args))?;
        let args = args.ok_or_else(ui_capacity_error)?;
        let input_id = format!("{id}.input");
        let control = match field {
            Field::Input(kind) => {
                let value = if mixed && kind != InputKind::Color { "" } else { first.as_str() };
                let builder = input(kind).value(ui_text(value)?);
                let (builder, trigger) = match kind {
                    InputKind::Text | InputKind::Number => {
                        let draft = match self.shots.len() {
                            1 => format!("{}:{name}", self.primary.id),
                            count => format!("{}+{}:{name}", self.primary.id, count - 1),
                        };
                        (builder.commit(ui_text("blur")?).draft_target(ui_text(draft)?), Trigger::Commit)
                    }
                    _ => (builder, Trigger::Change),
                };
                let bound = |value, exclusive| Some(UiNumberBound { value, exclusive, refusal: None });
                let builder = match name {
                    "width" | "height" => builder.min(1.0).max(f64::from(ShootingShot::MAXIMUM_PIXELS)).step(1.0),
                    "widthMm" | "heightMm" => builder.step(0.1)
                        .limits(UiNumberLimits { min: bound(0.0, true), max: bound(self.primary.millimetres(ShootingShot::MAXIMUM_PIXELS), false) }),
                    "resolution" => builder.max(ShootingShot::MAXIMUM_RESOLUTION).step(1.0)
                        .limits(UiNumberLimits { min: bound(1.0, false), max: bound(ShootingShot::MAXIMUM_RESOLUTION, false) }),
                    "scale" => builder.step(1.0)
                        .limits(UiNumberLimits { min: bound(0.0, true), max: bound(ShootingShot::MAXIMUM_SCALE, false) }),
                    "fillTones" => builder.min(2.0).max(16.0).step(1.0),
                    "visibleWidth" | "hiddenWidth" | "outlineWidth" | "sectionWidth" => builder.max(64.0).step(0.1)
                        .limits(UiNumberLimits { min: bound(0.0, true), max: bound(64.0, false) }),
                    "fillOpacity" => builder.min(0.0).max(1.0).step(0.01),
                    "lineEasing" => builder.min(0.0).max(10.0).step(0.1),
                    _ if (name.starts_with("layerMapping.") || name.starts_with("source.")) && name.ends_with(".opacity") => builder.min(0.0).max(1.0).step(0.01),
                    _ if name.starts_with("layerMapping.") && name.ends_with(".width") => builder.max(64.0).step(0.1)
                        .limits(UiNumberLimits { min: bound(0.0, true), max: bound(64.0, false) }),
                    "zoom" => builder.step(0.1)
                        .limits(UiNumberLimits { min: bound(0.0, true), max: None }),
                    "fov" => builder.step(0.1)
                        .limits(UiNumberLimits { min: bound(0.0, true), max: bound(180.0, true) }),
                    _ if kind == InputKind::Number => builder.step(0.1),
                    _ => builder,
                };
                builder.try_label(label).map_err(|_| ui_capacity_error())?
                    .try_id(input_id).map_err(|_| ui_capacity_error())?
                    .try_on_with(trigger, action, args).map_err(|_| ui_capacity_error())?
                    .try_build()
            }
            Field::Choice(options) => {
                let mut select = semio_ui_contract::select(ui_text(if mixed { MIXED_VALUE } else { first.as_str() })?).try_label(label).map_err(|_| ui_capacity_error())?;
                if mixed {
                    select = select.try_item(ui_text(MIXED_VALUE)?, ui_label(self.labels.mixed.as_str())?).map_err(|_| ui_capacity_error())?;
                }
                for (key, text) in options {
                    select = select.try_item(ui_text(*key)?, ui_label(text)?).map_err(|_| ui_capacity_error())?;
                }
                select.try_id(input_id).map_err(|_| ui_capacity_error())?
                    .try_on_with(Trigger::Change, action, args).map_err(|_| ui_capacity_error())?
                    .try_build()
            }
            Field::Slider { max } => semio_ui_contract::slider(first.parse::<f64>().unwrap_or_default())
                .min(0.0).max(max).step(1.0)
                .try_label(label).map_err(|_| ui_capacity_error())?
                .try_id(input_id).map_err(|_| ui_capacity_error())?
                .try_on_with(Trigger::Change, action, args).map_err(|_| ui_capacity_error())?
                .try_build(),
            Field::Toggle => semio_ui_contract::toggle(!mixed && first == "true")
                .appearance(ToggleAppearance::Checkbox)
                .try_label(label).map_err(|_| ui_capacity_error())?
                .try_id(input_id).map_err(|_| ui_capacity_error())?
                .try_on_with(Trigger::Change, action, args).map_err(|_| ui_capacity_error())?
                .try_build(),
            Field::Button(caption) => semio_ui_contract::button(ui_label(caption)?)
                .try_id(input_id).map_err(|_| ui_capacity_error())?
                .try_on_with(Trigger::Activate, action, args).map_err(|_| ui_capacity_error())?
                .try_build(),
        }.map_err(|_| ui_capacity_error())?;
        control_row(&id, label, control)
    }

    /// 🎨️ The style controls: a preset for every edited shot, and another shot's drawing settings copied onto them.
    fn style_rows(&self, snapshot: &ShootingSnapshot) -> semio_plugin::UiAssemblyResult<Vec<BuiltNode>> {
        let labels = self.labels;
        let matching = |shot: &ShootingShot| {
            let matches = |preset: &&str| style_preset(preset).is_some_and(|patch| patch.apply(shot.drawing.as_ref()) == Some(shot.drawing.clone().unwrap_or_default()));
            STYLE_PRESETS.into_iter().find(matches).unwrap_or(UNCHOSEN)
        };
        let current = if self.mixed(matching) { MIXED_VALUE } else { matching(self.primary) };
        let presets = [
            (UNCHOSEN, labels.style_custom.as_str()),
            (STYLE_PRESETS[0], labels.style_line_drawing.as_str()),
            (STYLE_PRESETS[1], labels.style_dashed_hidden.as_str()),
            (STYLE_PRESETS[2], labels.style_hidden_line.as_str()),
            (STYLE_PRESETS[3], labels.fill_style_tones.as_str()),
            (STYLE_PRESETS[4], labels.fill_style_shaded.as_str()),
        ];
        let mixed = (current == MIXED_VALUE).then_some((MIXED_VALUE, labels.mixed.as_str()));
        let preset = self.command_select("stylePreset", labels.style_preset.as_str(), "applyShotStyle", current, mixed.into_iter().chain(presets))?;
        let sources = std::iter::once((UNCHOSEN, labels.style_copy_choose.as_str())).chain(snapshot.shots.iter().take(semio_ui_contract::UI_FIXED_LIST_ITEMS - 1).map(|shot| (shot.id.as_str(), shot.label.as_str())));
        let copy = self.command_select("styleCopy", labels.style_copy_from.as_str(), "copyShotStyle", UNCHOSEN, sources)?;
        Ok(vec![preset, copy])
    }

    /// ✂️ The cut plane controls: presets apply to every selected shot, and field edits require a plane on every shot.
    fn section_rows(&self) -> semio_plugin::UiAssemblyResult<Vec<BuiltNode>> {
        let labels = self.labels;
        let matching = |shot: &ShootingShot| match &shot.section {
            None => "none",
            Some(section) => SECTION_PRESETS.into_iter().find(|preset| Some(section.normal) == section_preset_normal(preset)).unwrap_or(UNCHOSEN),
        };
        let current = if self.mixed(matching) { MIXED_VALUE } else { matching(self.primary) };
        let presets = [
            (SECTION_PRESETS[0], labels.section_horizontal.as_str()),
            (SECTION_PRESETS[1], labels.section_vertical_x.as_str()),
            (SECTION_PRESETS[2], labels.section_vertical_y.as_str()),
        ];
        let state = match current {
            "none" => Some(("none", labels.section_choose.as_str())),
            UNCHOSEN => Some((UNCHOSEN, labels.style_custom.as_str())),
            MIXED_VALUE => Some((MIXED_VALUE, labels.mixed.as_str())),
            _ => None,
        };
        let mut rows = vec![self.command_select("sectionPreset", labels.section_plane.as_str(), "setShotSection", current, state.into_iter().chain(presets))?];
        if self.shots.iter().any(|shot| shot.section.is_none()) {
            if self.shots.iter().any(|shot| shot.section.is_some()) {
                rows.push(self.command_button("sectionRemove", labels.section_remove.as_str(), "clearShotSection")?);
            }
            return Ok(rows);
        }
        let read = |get: fn(&crate::ShootingSection) -> String| move |shot: &ShootingShot| shot.section.as_ref().map(get).unwrap_or_default();
        rows.push(self.field("sectionHatch", labels.section_hatch.as_str(), Field::Choice(&[
            ("none", labels.hatch_none.as_str()),
            ("solid", labels.hatch_solid.as_str()),
            ("lines", labels.hatch_lines.as_str()),
            ("cross", labels.hatch_cross.as_str()),
        ]), read(|section| section.hatch.clone()))?);
        rows.push(self.field("sectionFill", labels.section_fill.as_str(), Field::Input(InputKind::Text), read(|section| section.fill.clone().unwrap_or_default()))?);
        rows.push(self.field("sectionOriginX", labels.section_origin_x.as_str(), Field::Input(InputKind::Number), read(|section| coordinate_text(section.origin[0])))?);
        rows.push(self.field("sectionOriginY", labels.section_origin_y.as_str(), Field::Input(InputKind::Number), read(|section| coordinate_text(section.origin[1])))?);
        rows.push(self.field("sectionOriginZ", labels.section_origin_z.as_str(), Field::Input(InputKind::Number), read(|section| coordinate_text(section.origin[2])))?);
        rows.push(self.field("sectionNormalX", labels.section_normal_x.as_str(), Field::Input(InputKind::Number), read(|section| coordinate_text(section.normal[0])))?);
        rows.push(self.field("sectionNormalY", labels.section_normal_y.as_str(), Field::Input(InputKind::Number), read(|section| coordinate_text(section.normal[1])))?);
        rows.push(self.field("sectionNormalZ", labels.section_normal_z.as_str(), Field::Input(InputKind::Number), read(|section| coordinate_text(section.normal[2])))?);
        rows.push(self.command_button("sectionRemove", labels.section_remove.as_str(), "clearShotSection")?);
        Ok(rows)
    }

    /// 🔘️ A button that dispatches `command` for every edited shot.
    fn command_button(&self, name: &str, label: &str, command: &str) -> semio_plugin::UiAssemblyResult<BuiltNode> {
        let id = format!("{ROOT}.shot.{name}");
        let (action, args) = shooting_action(command, Some(ui_value_map([("shotIds", self.ids()?)])?))?;
        let control = semio_ui_contract::button(ui_label(label)?)
            .try_id(format!("{id}.input")).map_err(|_| ui_capacity_error())?
            .try_on_with(Trigger::Activate, action, args.ok_or_else(ui_capacity_error)?).map_err(|_| ui_capacity_error())?
            .try_build()
            .map_err(|_| ui_capacity_error())?;
        control_row(&id, label, control)
    }

    /// 🔽️ A select that dispatches `command` with the chosen value for every edited shot.
    fn command_select<'o>(&self, name: &str, label: &str, command: &str, value: &str, options: impl Iterator<Item = (&'o str, &'o str)>) -> semio_plugin::UiAssemblyResult<BuiltNode> {
        let id = format!("{ROOT}.shot.{name}");
        let (action, args) = shooting_action(command, Some(ui_value_map([("shotIds", self.ids()?)])?))?;
        let mut select = semio_ui_contract::select(ui_text(value)?).try_label(label).map_err(|_| ui_capacity_error())?;
        for (key, text) in options {
            select = select.try_item(ui_text(key)?, ui_label(semio_ui_contract::UiText::clipped(text).as_str())?).map_err(|_| ui_capacity_error())?;
        }
        let control = select.try_id(format!("{id}.input")).map_err(|_| ui_capacity_error())?
            .try_on_with(Trigger::Change, action, args.ok_or_else(ui_capacity_error)?).map_err(|_| ui_capacity_error())?
            .try_build()
            .map_err(|_| ui_capacity_error())?;
        control_row(&id, label, control)
    }
}

/// 📄️ The sheet choices: no paper size, then every paper size in both orientations.
fn sheet_options(labels: &ShootingLabels) -> Vec<(String, String)> {
    let orientation = [labels.sheet_portrait.as_str(), labels.sheet_landscape.as_str()];
    let names = sheet_ids().zip(orientation.into_iter().cycle()).map(|(id, side)| { let name = format!("{} {side}", paper_name(&id)); (id, name) });
    std::iter::once((crate::editor::shooting::ui_helpers_and_io::CUSTOM_SHEET.to_owned(), labels.style_custom.as_str().to_owned())).chain(names).collect()
}

/// 📌️ A row that only explains.
fn note_row(row_id: &str, text: &str) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    semio_ui_contract::tree_item(semio_ui_contract::Label(semio_ui_contract::UiText::clipped(text)))
        .try_id(row_id)
        .map_err(|_| ui_capacity_error())?
        .try_build()
        .map_err(|_| ui_capacity_error())
}

/// 📦️ Model inclusion, role, drawing order and face opacity in the paged inspector tree.
fn shot_source_section(panel: PanelTreeBuilder, snapshot: &ShootingSnapshot, edited: &Edited<'_>, windows: &TreeWindows<'_>) -> semio_plugin::UiAssemblyResult<PanelTreeBuilder> {
    let labels = edited.labels;
    let section = format!("{ROOT}.sources");
    let explicit = edited.shots.iter().any(|shot| shot.sources.is_some());
    let count = if explicit { snapshot.assets.len() + 1 } else { 1 };
    panel.window_indexed_section(windows, &section, Some(ui_label(labels.shot_sources.as_str())?), true, count, |index| {
        if index == 0 {
            return edited.field("sourceMode", labels.shot_source_mode.as_str(), Field::Choice(&[
                ("active", labels.shot_source_active.as_str()),
                ("selection", labels.shot_source_selection.as_str()),
            ]), |shot| if shot.sources.is_some() { "selection" } else { "active" }.into());
        }
        let asset = &snapshot.assets[index - 1];
        let key = ShootingLayerMapping::new(&asset.id).key();
        let id = format!("{section}.{key}");
        let title = semio_ui_contract::UiText::clipped(&asset.name);
        let item = semio_ui_contract::tree_item(semio_ui_contract::Label(title)).try_id(id.clone()).map_err(|_| ui_capacity_error())?;
        if asset.id.len() > semio_ui_contract::UI_TEXT_MAX_BYTES - "source:enabled:".len() {
            return item.try_build().map_err(|_| ui_capacity_error());
        }
        let selected = |shot: &ShootingShot| match &shot.sources {
            Some(sources) => sources.iter().any(|source| source.asset_id == asset.id),
            None => crate::active_asset(snapshot).is_some_and(|active| active.id == asset.id),
        };
        let role = |shot: &ShootingShot| shot.sources.as_ref().and_then(|sources| sources.iter().find(|source| source.asset_id == asset.id)).and_then(|source| source.role.clone()).unwrap_or_else(|| "subject".into());
        let opacity = |shot: &ShootingShot| shot.sources.as_ref().and_then(|sources| sources.iter().find(|source| source.asset_id == asset.id)).and_then(|source| source.opacity);
        let index_in_shot = |shot: &ShootingShot| shot.sources.as_ref().and_then(|sources| sources.iter().position(|source| source.asset_id == asset.id));
        let mut properties = vec!["enabled"];
        if edited.shots.iter().any(|shot| selected(shot)) { properties.push("role"); }
        if edited.shots.len() == 1 && edited.primary.sources.as_ref().is_some_and(|sources| sources.len() > 1) && index_in_shot(edited.primary).is_some() {
            properties.push("order");
        }
        let subjects = || edited.shots.iter().copied().filter(|shot| selected(shot) && role(shot) != "cutter");
        if subjects().next().is_some() { properties.push("opacity"); }
        if subjects().any(|shot| opacity(shot).is_some()) { properties.push("resetOpacity"); }
        tree_window_item(windows, item, &id, true, &properties, |property| {
            if *property == "enabled" {
                return edited.control(&format!("source.{key}.enabled"), &format!("source:enabled:{}", asset.id), labels.shot_source_include.as_str(), Field::Toggle, |shot| selected(shot).to_string());
            }
            if *property == "role" {
                return edited.control(&format!("source.{key}.role"), &format!("source:role:{}", asset.id), labels.shot_source_role.as_str(), Field::Choice(&[
                    ("subject", labels.shot_source_subject.as_str()), ("cutter", labels.shot_source_cutter.as_str()),
                ]), role);
            }
            if *property == "order" {
                return edited.control(&format!("source.{key}.order"), &format!("source:order:{}", asset.id), labels.shot_source_order.as_str(), Field::Input(InputKind::Number), |shot| {
                    index_in_shot(shot).map(|index| (index + 1).to_string()).unwrap_or_default()
                });
            }
            let target = format!("source:opacity:{}", asset.id);
            if *property == "resetOpacity" {
                let label = labels.shot_source_reset_opacity.as_str();
                return edited.control(&format!("source.{key}.resetOpacity"), &target, label, Field::Button(label), |_| String::new());
            }
            edited.control(&format!("source.{key}.opacity"), &target, labels.layer_opacity.as_str(), Field::Input(InputKind::Number), |shot| {
                opacity(shot).map(|value| value.to_string()).unwrap_or_default()
            })
        })
    })
}

fn shot_inspector_group(snapshot: &ShootingSnapshot, cfg: &ShootingConfig, edited: &Edited<'_>, windows: &TreeWindows<'_>, transient: &ShootingTransient) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let labels = edited.labels;
    let shot = edited.primary;
    let camera = |shot: &ShootingShot| crate::shooting_resolve_shot_camera(snapshot, shot, &cfg.camera);
    let perspective = edited.shots.iter().any(|shot| camera(shot).projection.as_deref() != Some("orthographic"));
    let scale_label = if perspective { labels.field_scale_perspective.as_str() } else { labels.field_scale.as_str() };
    let framed = edited.shots.iter().any(|shot| shot.auto_fit.unwrap_or(cfg.center_model));
    let perspective_shown = edited.shots.iter().any(|shot| camera(shot).projection.as_deref() != Some("orthographic"));
    let sheets = sheet_options(labels);
    let sheets: Vec<(&str, &str)> = sheets.iter().map(|(id, name)| (id.as_str(), name.as_str())).collect();
    let fields = ui_node_list([
        edited.field("label", labels.field_label.as_str(), Field::Input(InputKind::Text), |shot| shot.label.clone()),
        edited.field("format", labels.field_format.as_str(), Field::Choice(&[("svg", labels.format_svg.as_str()), ("png", labels.format_png.as_str())]), |shot| shot.format.clone()),
        edited.field("shape", labels.field_shape.as_str(), Field::Choice(&[("rectangle", labels.shape_rectangle.as_str()), ("ellipse", labels.shape_ellipse.as_str())]), |shot| shot.shape.clone()),
        edited.field("sheetSize", labels.field_sheet_size.as_str(), Field::Choice(&sheets), sheet_of),
        edited.field("widthMm", labels.field_width_mm.as_str(), Field::Input(InputKind::Number), |shot| rounded_text(shot.millimetres(shot.width))),
        edited.field("heightMm", labels.field_height_mm.as_str(), Field::Input(InputKind::Number), |shot| rounded_text(shot.millimetres(shot.height))),
        edited.field("resolution", labels.field_resolution.as_str(), Field::Input(InputKind::Number), |shot| rounded_text(shot.dpi())),
        edited.field("width", labels.field_width.as_str(), Field::Input(InputKind::Number), |shot| shot.width.to_string()),
        edited.field("height", labels.field_height.as_str(), Field::Input(InputKind::Number), |shot| shot.height.to_string()),
        edited.field("scale", scale_label, Field::Input(InputKind::Number), |shot| shot.scale.map(|scale| scale.to_string()).unwrap_or_default()),
    ])?;
    let fields_count = fields.len();
    let has_saved_camera = edited.shots.iter().any(|shot| shot.camera_id.as_ref().is_some_and(|id| snapshot.saved_cameras.iter().any(|saved| &saved.id == id)));
    let coordinate = |name: &str, label: &str, value: fn(&crate::ShootingCamera) -> f64| edited.field(name, label, Field::Input(InputKind::Number), |shot| coordinate_text(value(&camera(shot))));
    let placed = |name: &str, label: &str, value: fn(&crate::ShootingCamera) -> f64| (!framed).then(|| coordinate(name, label, value));
    let projection = ui_node_list([
        edited.field("autoFit", labels.shot_framing.as_str(), Field::Choice(&[
            ("scene", labels.shot_framing_scene.as_str()),
            ("fit", labels.shot_framing_fit.as_str()),
            ("manual", labels.shot_framing_manual.as_str()),
        ]), |shot| match shot.auto_fit {
            Some(true) => "fit".into(),
            Some(false) => "manual".into(),
            None => "scene".into(),
        }),
        edited.field("projection", labels.drawing_projection.as_str(), Field::Choice(&[("perspective", labels.drawing_perspective.as_str()), ("orthographic", labels.drawing_orthographic.as_str())]), |shot| camera(shot).projection.unwrap_or_else(|| "perspective".into())),
    ].into_iter()
        .chain(placed("zoom", labels.drawing_zoom.as_str(), |camera| camera.zoom))
        .chain(perspective_shown.then(|| coordinate("fov", labels.drawing_fov.as_str(), |camera| camera.fov)))
        .chain([
            placed("eyeX", labels.eye_x.as_str(), |camera| camera.position[0]),
            placed("eyeY", labels.eye_y.as_str(), |camera| camera.position[1]),
            placed("eyeZ", labels.eye_z.as_str(), |camera| camera.position[2]),
            placed("targetX", labels.target_x.as_str(), |camera| camera.target[0]),
            placed("targetY", labels.target_y.as_str(), |camera| camera.target[1]),
            placed("targetZ", labels.target_z.as_str(), |camera| camera.target[2]),
        ].into_iter().flatten())
        .chain([
            coordinate("upX", labels.up_x.as_str(), |camera| PatchShotCamera::editable_up(camera)[0]),
            coordinate("upY", labels.up_y.as_str(), |camera| PatchShotCamera::editable_up(camera)[1]),
            coordinate("upZ", labels.up_z.as_str(), |camera| PatchShotCamera::editable_up(camera)[2]),
        ])
        .chain(framed.then(|| note_row(&format!("{ROOT}.projection.framed"), labels.camera_framed_note.as_str()))))?;
    let projection_count = projection.len();
    let style_rows = edited.style_rows(snapshot)?;
    let style_count = style_rows.len();
    let section_rows = edited.section_rows()?;
    let section_count = section_rows.len();
    let title = match edited.shots.len() {
        1 => labels.shot.as_str().to_owned(),
        count => format!("{}: {count}", labels.shots.as_str()),
    };
    let panel = PanelTreeBuilder::new(ROOT)?
        .section(format!("{ROOT}.shot"), Some(ui_label(&title)?), true, fields)?
        .section(format!("{ROOT}.projection"), Some(ui_label(if has_saved_camera { labels.drawing_saved.as_str() } else { labels.drawing_live.as_str() })?), true, projection)?
        .section(format!("{ROOT}.style"), Some(ui_label(labels.shot_style.as_str())?), true, ui_node_list(style_rows.into_iter().map(Ok))?)?
        .section(format!("{ROOT}.cut"), Some(ui_label(labels.section_cut.as_str())?), true, ui_node_list(section_rows.into_iter().map(Ok))?)?;
    let style = shot.drawing.clone().unwrap_or_default();
    let read = |get: fn(&ShootingDrawing) -> String| move |shot: &ShootingShot| get(&shot.drawing.clone().unwrap_or_default());
    let boolean = [("true", labels.drawing_enabled.as_str()), ("false", labels.drawing_disabled.as_str())];
    let tones = edited.shots.iter().any(|shot| shot.drawing.as_ref().is_some_and(|drawing| drawing.fill_style == "tones"));
    let drawing = ui_node_list([
        edited.field("background", labels.drawing_background.as_str(), Field::Choice(&boolean), read(|style| style.background.to_string())),
        edited.field("fill", labels.drawing_fill.as_str(), Field::Choice(&boolean), read(|style| style.fill.to_string())),
        edited.field("fillColor", labels.drawing_fill_color.as_str(), Field::Input(InputKind::Text), read(|style| style.fill_color.clone().unwrap_or_default())),
        edited.field("fillOpacity", labels.drawing_fill_opacity.as_str(), Field::Input(InputKind::Number), read(|style| style.fill_opacity.to_string())),
        edited.field("visibleLines", labels.drawing_visible_lines.as_str(), Field::Choice(&boolean), read(|style| style.visible_lines.to_string())),
        edited.field("hiddenLines", labels.drawing_hidden_lines.as_str(), Field::Choice(&boolean), read(|style| style.hidden_lines.to_string())),
        edited.field("outlineLines", labels.drawing_outline_lines.as_str(), Field::Choice(&boolean), read(|style| style.outline_lines.to_string())),
        edited.field("visibleColor", labels.drawing_visible_color.as_str(), Field::Input(InputKind::Color), read(|style| picker_color(&style.visible_color).into_owned())),
        edited.field("hiddenColor", labels.drawing_hidden_color.as_str(), Field::Input(InputKind::Color), read(|style| picker_color(&style.hidden_color).into_owned())),
        edited.field("outlineColor", labels.drawing_outline_color.as_str(), Field::Input(InputKind::Color), read(|style| picker_color(&style.outline_color).into_owned())),
        edited.field("visibleWidth", labels.drawing_visible_width.as_str(), Field::Input(InputKind::Number), read(|style| style.visible_width.to_string())),
        edited.field("hiddenWidth", labels.drawing_hidden_width.as_str(), Field::Input(InputKind::Number), read(|style| style.hidden_width.to_string())),
        edited.field("outlineWidth", labels.drawing_outline_width.as_str(), Field::Input(InputKind::Number), read(|style| style.outline_width.to_string())),
        edited.field("sectionWidth", labels.section_width.as_str(), Field::Input(InputKind::Number), read(|style| style.section_width.map(|width| width.to_string()).unwrap_or_default())),
        edited.field("lineEasing", labels.drawing_line_easing.as_str(), Field::Input(InputKind::Number), read(|style| style.line_easing.to_string())),
        edited.field("creaseAngle", labels.drawing_crease_angle.as_str(), Field::Slider { max: 180.0 }, read(|style| style.crease_angle.to_string())),
        edited.field("intersectionLines", labels.drawing_intersection_lines.as_str(), Field::Toggle, read(|style| style.intersection_lines.to_string())),
        edited.field("fillStyle", labels.drawing_fill_style.as_str(), Field::Choice(&[
            ("shaded", labels.fill_style_shaded.as_str()),
            ("flat", labels.fill_style_flat.as_str()),
            ("tones", labels.fill_style_tones.as_str()),
        ]), read(|style| style.fill_style.clone())),
    ].into_iter()
        .chain(tones.then(|| edited.field("fillTones", labels.drawing_fill_tones.as_str(), Field::Input(InputKind::Number), read(|style| style.fill_tones.to_string())))))?;
    let asset = if let Some(asset)=crate::active_asset(snapshot) {
        let scale=crate::shooting_asset_scale(asset);
        ui_node_list([asset_name_row(asset,labels),asset_axis_row(asset,"positionX",labels.asset_position_x.as_str(),asset.origin[0]),asset_axis_row(asset,"positionY",labels.asset_position_y.as_str(),asset.origin[1]),asset_axis_row(asset,"positionZ",labels.asset_position_z.as_str(),asset.origin[2]),asset_axis_row(asset,"scaleX",labels.asset_scale_x.as_str(),scale[0]),asset_axis_row(asset,"scaleY",labels.asset_scale_y.as_str(),scale[1]),asset_axis_row(asset,"scaleZ",labels.asset_scale_z.as_str(),scale[2])])?
    } else {ui_node_list([])?};
    let fixed_rows = fields_count + projection_count + style_count + section_count + drawing.len() + 2 * asset.len();
    let panel = panel.section(format!("{ROOT}.drawing"), Some(ui_label(labels.drawing_section.as_str())?), true, drawing)?;
    let panel = if asset.is_empty() { panel } else { panel.section(format!("{ROOT}.asset"), Some(ui_label(labels.active_asset_section.as_str())?), true, asset)? };
    let reports = shooting_shot_assets(snapshot, shot).map(|assets| {
        assets.into_iter().map(|source| transient.model(&source.asset.url)).collect::<Vec<_>>()
    }).unwrap_or_else(|| vec![None]);
    let panel = layer_sections(panel, windows, edited, &style, &reports, fixed_rows + 4)?;
    shot_source_section(panel, snapshot, edited, windows)?.build()
}

/// 📏️ Edits one absolute asset transform component.
fn asset_axis_row(asset:&crate::ShootingAsset,field:&str,label:&str,value:f64)->semio_plugin::UiAssemblyResult<BuiltNode>{
 let id=format!("{ROOT}.asset.{field}");
 let args=ui_value_map([("assetIds",ui_value_list([ui_value_text(&asset.id)?])?),("field",ui_value_text(field)?)])?;
 let (action,args)=shooting_action("patchAssets",Some(args))?;
 let control=input(InputKind::Number).value(ui_text(coordinate_text(value))?).commit(ui_text("blur")?).draft_target(ui_text(format!("asset-transform:{}:{field}",asset.id))?).try_label(label).map_err(|_|ui_capacity_error())?.try_id(format!("{id}.input")).map_err(|_|ui_capacity_error())?.try_on_with(Trigger::Commit,action,args.ok_or_else(ui_capacity_error)?).map_err(|_|ui_capacity_error())?.try_build().map_err(|_|ui_capacity_error())?;
 control_row(&id,label,control)
}

/// 📦️ Renames the active asset.
fn asset_name_row(asset: &crate::ShootingAsset, labels: &ShootingLabels) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let id = format!("{ROOT}.asset.name");
    let args = ui_value_map([("assetIds", ui_value_list([ui_value_text(&asset.id)?])?), ("field", ui_value_text("name")?)])?;
    let (action, args) = shooting_action("patchAssets", Some(args))?;
    let control = input(InputKind::Text)
        .value(ui_text(&asset.name)?)
        .commit(ui_text("blur")?)
        .draft_target(ui_text(format!("asset-name:{}", asset.id))?)
        .try_label(labels.asset_name.as_str())
        .map_err(|_| ui_capacity_error())?
        .try_id(format!("{id}.input"))
        .map_err(|_| ui_capacity_error())?
        .try_on_with(Trigger::Commit, action, args.ok_or_else(ui_capacity_error)?)
        .map_err(|_| ui_capacity_error())?
        .try_build()
        .map_err(|_| ui_capacity_error())?;
    control_row(&id, labels.asset_name.as_str(), control)
}

/// 🗂️ The layers a drawing can style and the mappings that match none of them.
struct DrawingLayers<'a> {
    names: Vec<&'a str>,
    orphans: Vec<&'a str>,
}

/// 🗂️ Named layers in source order. Unlisted mappings stay editable while any source report is incomplete.
fn drawing_layers<'a>(style: &'a ShootingDrawing, reports: &[Option<&'a ShootingModelLayers>]) -> DrawingLayers<'a> {
    let mut listed = std::collections::HashSet::new();
    let mut names: Vec<&str> = reports.iter().flatten().flat_map(|model| &model.layers).map(String::as_str)
        .filter(|name| !name.is_empty() && listed.insert(*name)).collect();
    let unlisted: Vec<&str> = style.layer_mappings.iter().map(|mapping| mapping.source.as_str()).filter(|source| !listed.contains(source)).collect();
    if reports.iter().all(|model| model.is_some_and(|model| !model.truncated)) {
        return DrawingLayers { names, orphans: unlisted };
    }
    names.extend(unlisted);
    DrawingLayers { names, orphans: Vec::new() }
}

fn mapping_of<'a>(style: &'a ShootingDrawing, source: &str) -> Option<&'a ShootingLayerMapping> {
    style.layer_mappings.iter().find(|mapping| mapping.source == source)
}

/// 🏷️ A layer's row label: its name, and the output layer it is renamed or merged into.
fn layer_label(style: &ShootingDrawing, name: &str) -> semio_ui_contract::UiText {
    match mapping_of(style, name).and_then(|mapping| mapping.target.as_deref()) {
        Some(target) => semio_ui_contract::UiText::clipped(&format!("{name} → {target}")),
        None => semio_ui_contract::UiText::clipped(name),
    }
}

fn layer_item(id: &str, label: semio_ui_contract::UiText) -> semio_plugin::UiAssemblyResult<semio_ui_contract::BuiltNode> {
    semio_ui_contract::tree_item(semio_ui_contract::Label(label))
        .try_id(id)
        .map_err(|_| ui_capacity_error())?
        .try_build()
        .map_err(|_| ui_capacity_error())
}

/// 🗂️ Windowed sections over the model's layers: a visibility switch per layer, a closed style group per layer and the orphaned mappings.
fn layer_sections(mut panel: PanelTreeBuilder, windows: &TreeWindows<'_>, edited: &Edited<'_>, style: &ShootingDrawing, reports: &[Option<&ShootingModelLayers>], fixed_rows: usize) -> semio_plugin::UiAssemblyResult<PanelTreeBuilder> {
    let labels = edited.labels;
    let layers = drawing_layers(style, reports);
    let fixed_nodes = 6 + 2 * fixed_rows;
    let _ = windows.try_debit_unreserved(fixed_nodes.saturating_sub(UI_DOCUMENT_NODES - 1 - TREE_WINDOW_BODY_NODE_BUDGET));
    let mut notes: Vec<&str> = Vec::new();
    if reports.iter().any(Option::is_none) { notes.push(labels.layer_reading.as_str()); }
    if reports.iter().flatten().any(|model| model.truncated) { notes.push(labels.layer_truncated.as_str()); }
    if notes.is_empty() && layers.names.is_empty() { notes.push(labels.layer_none.as_str()); }
    let id = format!("{ROOT}.layers");
    panel = panel.window_indexed_section(windows, &id, Some(ui_label(labels.drawing_layers.as_str())?), true, notes.len() + layers.names.len(), |index| {
        let Some(position) = index.checked_sub(notes.len()) else { return layer_item(&format!("{id}.note.{index}"), semio_ui_contract::UiText::clipped(notes[index])) };
        layer_switch(edited, style, layers.names[position])
    })?;
    if !layers.names.is_empty() {
        let id = format!("{ROOT}.layerStyles");
        panel = panel.window_indexed_section(windows, &id, Some(ui_label(labels.drawing_layer_mappings.as_str())?), true, layers.names.len(), |index| {
            layer_style(windows, edited, style, &layers, layers.names[index])
        })?;
    }
    if !layers.orphans.is_empty() {
        let id = format!("{ROOT}.layerOrphans");
        panel = panel.window_indexed_section(windows, &id, Some(ui_label(labels.drawing_layer_orphans.as_str())?), true, layers.orphans.len(), |index| {
            layer_orphan(edited, style, layers.orphans[index])
        })?;
    }
    Ok(panel)
}

/// 👁️ One layer's visibility switch; switching it off or on again adds or drops the mapping by itself.
fn layer_switch(edited: &Edited<'_>, style: &ShootingDrawing, name: &str) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let key = ShootingLayerMapping::new(name).key();
    let label = layer_label(style, name);
    if name.len() > LAYER_NAME_EDIT_BYTES {
        return layer_item(&format!("{ROOT}.layer.{key}"), label);
    }
    edited.control(&format!("layerMapping.{key}.visible"), &format!("layerMapping:visible:{name}"), label.as_str(), Field::Toggle, |shot| {
        shot.drawing.as_ref().and_then(|drawing| mapping_of(drawing, name)).is_none_or(|mapping| mapping.visible).to_string()
    })
}

/// 🎨️ One layer's closed style group; its controls are built only while it is open, so every layer of a model stays reachable.
fn layer_style(windows: &TreeWindows<'_>, edited: &Edited<'_>, style: &ShootingDrawing, layers: &DrawingLayers<'_>, name: &str) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let key = ShootingLayerMapping::new(name).key();
    let id = format!("{ROOT}.layerStyle.{key}");
    let item = semio_ui_contract::tree_item(semio_ui_contract::Label(layer_label(style, name))).try_id(id.clone()).map_err(|_| ui_capacity_error())?;
    if name.len() > LAYER_NAME_EDIT_BYTES {
        return item.try_build().map_err(|_| ui_capacity_error());
    }
    let labels = edited.labels;
    let mapping = mapping_of(style, name);
    let properties = &LAYER_STYLE_PROPERTIES[..LAYER_STYLE_PROPERTIES.len() - usize::from(mapping.is_none())];
    tree_window_item(windows, item, &id, false, properties, |property| {
        let control = |label: &str, field: Field<'_>, get: &dyn Fn(&ShootingDrawing, Option<&ShootingLayerMapping>) -> String| {
            edited.control(&format!("layerMapping.{key}.{property}"), &format!("layerMapping:{property}:{name}"), label, field, |shot| {
                let drawing = shot.drawing.clone().unwrap_or_default();
                get(&drawing, mapping_of(&drawing, name))
            })
        };
        match *property {
            "target" => control(labels.layer_target.as_str(), Field::Input(InputKind::Text), &|_, mapping| mapping.and_then(|mapping| mapping.target.as_deref()).filter(|target| target.len() <= semio_ui_contract::UI_TEXT_MAX_BYTES).unwrap_or("").to_owned()),
            "merge" => layer_merge(windows, edited, style, layers, name),
            "color" => control(labels.layer_color.as_str(), Field::Input(InputKind::Color), &|drawing, mapping| picker_color(mapping.and_then(|mapping| mapping.color.as_deref()).unwrap_or(&drawing.visible_color)).into_owned()),
            "width" => control(labels.layer_width.as_str(), Field::Input(InputKind::Number), &|_, mapping| mapping.and_then(|mapping| mapping.width).map(|width| width.to_string()).unwrap_or_default()),
            "opacity" => control(labels.layer_opacity.as_str(), Field::Input(InputKind::Number), &|_, mapping| mapping.and_then(|mapping| mapping.opacity).map(|opacity| opacity.to_string()).unwrap_or_default()),
            "fillColor" => control(labels.layer_fill_color.as_str(), Field::Input(InputKind::Color), &|drawing, mapping| picker_color(mapping.and_then(|mapping| mapping.fill_color.as_deref()).or(drawing.fill_color.as_deref()).unwrap_or("#ffffff")).into_owned()),
            _ => edited.control(&format!("layerMapping.{key}.reset"), &format!("removeLayerMapping:{name}"), labels.layer_mapping_reset.as_str(), Field::Button(labels.layer_mapping_reset.as_str()), |_| String::new()),
        }
    })
}

/// 🔀️ The output layers one layer can be merged into with one activation: its own first, then every other layer's.
fn layer_merge(windows: &TreeWindows<'_>, edited: &Edited<'_>, style: &ShootingDrawing, layers: &DrawingLayers<'_>, name: &str) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let labels = edited.labels;
    let output = |source: &'_ str| mapping_of(style, source).and_then(|mapping| mapping.target.clone()).unwrap_or_else(|| source.to_owned());
    let key = |value: &str| ShootingLayerMapping::new(value).key();
    let mut seen = std::collections::HashSet::from([name.to_owned()]);
    let mut outputs = vec![name.to_owned()];
    outputs.extend(layers.names.iter().map(|source| output(source)).filter(|value| value.len() <= LAYER_NAME_EDIT_BYTES && seen.insert(value.clone())));
    let options: Vec<(String, String)> = outputs
        .iter()
        .map(|value| (key(value), semio_ui_contract::UiText::clipped(if value == name { labels.layer_own.as_str() } else { value }).as_str().to_owned()))
        .collect();
    let id = format!("{ROOT}.layerStyle.{}.merge", key(name));
    let field = format!("layerMapping:target:{name}");
    reference_picker_item(windows, &id, ui_label(labels.layer_merge.as_str())?, &key(&output(name)), &options, |chosen| {
        let value = outputs.iter().find(|value| key(value) == chosen).map_or(name, String::as_str);
        let args = ui_value_map([("field", ui_value_text(&field)?), ("shotIds", edited.ids()?), ("value", ui_value_text(value)?)])?;
        shooting_action("patchShots", Some(args))
    })
}

/// 👻️ A mapping whose source layer the model does not have, with the control that removes it.
fn layer_orphan(edited: &Edited<'_>, style: &ShootingDrawing, name: &str) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let key = ShootingLayerMapping::new(name).key();
    let label = layer_label(style, name);
    if name.len() > LAYER_NAME_EDIT_BYTES {
        return layer_item(&format!("{ROOT}.layerOrphan.{key}"), label);
    }
    edited.control(&format!("layerMapping.{key}.remove"), &format!("removeLayerMapping:{name}"), label.as_str(), Field::Button(edited.labels.layer_mapping_remove.as_str()), |_| String::new())
}

/// 🔍️ Edits the selected shots, else the document's active shot, else shows a localized summary.
pub fn render(snapshot: &ShootingSnapshot, cfg: &ShootingConfig, labels: &ShootingLabels, windows: &TreeWindows<'_>, transient: &ShootingTransient) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let shots = target_shots(snapshot, &[], &cfg.selected_shot_ids);
    let primary = shots.iter().find(|shot| shot.id == snapshot.active_shot_id).or_else(|| shots.first()).copied();
    if let Some(primary) = primary {
        return shot_inspector_group(snapshot, cfg, &Edited { shots, primary, labels }, windows, transient);
    }
    let summary = ui_node_list([
        tree_item(format!("{ROOT}.schema"), SHOOTING_DOCUMENT_SCHEMA),
        tree_item(format!("{ROOT}.shots"), format!("{}: {}", labels.shots.as_str(), snapshot.shots.len())),
        tree_item(format!("{ROOT}.assets"), format!("{}: {}", labels.assets.as_str(), snapshot.assets.len())),
    ])?;
    PanelTreeBuilder::new(ROOT)?.section(format!("{ROOT}.empty"), Some(ui_label(labels.inspection_title.as_str())?), true, summary)?.build()
}
//#endregion 🔖️Render

//#region 🧪️Tests

//#endregion 🧪️Tests


