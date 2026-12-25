//! 🔍️ Layout inspector: a pure form of the document summary, then editable document, page, and frame fields. It draws and reads no Drawing:
//! a page Drawing is a child artifact whose artboard is edited in its own Drawing source, so the inspector runs no render work.

use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::blueprint::config::LayoutWindowConfig;
use crate::terminology::{card_name, card_text, frame_word, LayoutLabels};
use semio_s_artifact_layout_layout_editor_commands::{cards, layout_action, ui_label, ui_value_map, ui_value_text, LayoutInteractionSnapshot};
use semio_s_artifact_layout_layout_model::rgba_to_hex;
use semio_s_artifact_layout_layout_editor_commands::patch_document::{text_chunks, used_links};
use semio_s_artifact_layout_layout_editor_commands::patch_page::page_format;
use semio_s_artifact_layout_layout_model::{Frame, Page, LAYOUT_DOCUMENT_SCHEMA};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_plugin::plugin_app_close_prelude::{InputKind, Trigger};
use semio_plugin::{Buildable, HasBase, HasChildren};
use semio_plugin::tree_item_desc;
use semio_plugin::ui_node_list;
use semio_plugin::BuiltNode;
use semio_ui_locale::LabelText;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::PluginAssemblyError;
use semio_plugin::UiAssemblyResult;
use semio_plugin::UiText;
use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_LABEL;
use semio_ui_contract as ui;

#[path = "🧾️data-fields/🦀️.rs"]
mod data_fields;

pub const LAYOUT_PLAY_BODY_INSPECTION: &str = "layout.play.inspection";

pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_INSPECTION_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_INSPECTION_LABEL, "Inspektion"),
        group: PanelGroup::Details,
        body_key: Some(LAYOUT_PLAY_BODY_INSPECTION.into()),
        children: Vec::new(),
    }
}

fn admit() -> PluginAssemblyError {
    PluginAssemblyError::new("layout.inspector.capacity", "Layout inspector exceeds its UI capacity")
}

fn text(value: &str) -> UiAssemblyResult<UiText> {
    UiText::try_from_str(value).ok_or_else(admit)
}

struct Field {
    key: String,
    label: LabelText,
    value: String,
    kind: InputKind,
}

fn number(value: impl ToString) -> String {
    value.to_string()
}

fn locate_frame<'a>(document: &'a LayoutSnapshot, id: &str, active_page_id: &str) -> Option<(&'a str, &'a Frame)> {
    document.pages.iter().filter(|page| page.id == active_page_id).chain(document.pages.iter().filter(|page| page.id != active_page_id)).find_map(|page| {
        if let Some(frame) = page.frames.iter().find(|frame| frame.id() == id) {
            return Some((page.id.as_str(), frame));
        }
        let parent = page.parent_page_id.as_ref().and_then(|parent_id| document.parent_pages.iter().find(|parent| parent.id == *parent_id))?;
        parent.frames.iter().find(|frame| frame.id() == id).map(|frame| (page.id.as_str(), frame))
    })
}


fn layer_select(windows: &semio_plugin::TreeWindows<'_>, frame_id: &str, page_id: &str, layer_id: &str, document: &LayoutSnapshot, labels: &LayoutLabels) -> UiAssemblyResult<BuiltNode> {
    let choices = document.pages.iter().find(|page| page.id == page_id).into_iter().flat_map(|page| &page.layers).map(|layer| (layer.id.as_str(), layer.name.as_str()));
    choice_row(windows, "patchFrame", "layerId", labels.group_layer, layer_id, choices, Some(frame_id), Some(page_id))
}

fn selection_frame(document: &LayoutSnapshot, page_id: &str, frame: &Frame) -> Frame {
    let Some(page) = document.pages.iter().find(|page| page.id == page_id) else { return frame.clone() };
    if page.frames.iter().any(|item| item.id() == frame.id()) {
        return frame.clone();
    }
    let Some(page_override) = page.overrides.iter().find(|item| item.object_id == frame.id()) else { return frame.clone() };
    let mut resolved = frame.clone();
    semio_s_artifact_layout_layout_model::apply_page_override(&mut resolved, page_override);
    resolved
}

fn frame_kind_label(frame: &Frame, labels: &LayoutLabels) -> String {
    match frame {
        Frame::Card { card_kind, .. } => card_name(card_kind, labels),
        _ => frame_word(frame.kind_str(), labels).to_string(),
    }
}

fn document_fields(document: &LayoutSnapshot, labels: &LayoutLabels) -> Vec<Field> {
    vec![
        Field { key: "name".into(), label: labels.name, value: document.name.clone(), kind: InputKind::Text },
        Field { key: "printTarget".into(), label: labels.print_target, value: document.print_target.clone().unwrap_or_default(), kind: InputKind::Text },
        Field { key: "baselineGrid".into(), label: labels.baseline_grid, value: number(document.grid.baseline_grid), kind: InputKind::Number },
        Field { key: "baselineOffset".into(), label: labels.baseline_offset, value: number(document.grid.baseline_offset), kind: InputKind::Number },
        Field { key: "snapToBaseline".into(), label: labels.snap_to_baseline, value: if document.grid.snap_to_baseline { "true".into() } else { "false".into() }, kind: InputKind::Text },
    ]
}

fn page_fields(page: &Page, labels: &LayoutLabels) -> Vec<Field> {
    vec![
        Field { key: "name".into(), label: labels.name, value: page.name.clone(), kind: InputKind::Text },
        Field { key: "width".into(), label: labels.width, value: number(page.width), kind: InputKind::Number },
        Field { key: "height".into(), label: labels.height, value: number(page.height), kind: InputKind::Number },
        Field { key: "marginTop".into(), label: labels.margin_top, value: number(page.margins.top), kind: InputKind::Number },
        Field { key: "marginRight".into(), label: labels.margin_right, value: number(page.margins.right), kind: InputKind::Number },
        Field { key: "marginBottom".into(), label: labels.margin_bottom, value: number(page.margins.bottom), kind: InputKind::Number },
        Field { key: "marginLeft".into(), label: labels.margin_left, value: number(page.margins.left), kind: InputKind::Number },
        Field { key: "columnsCount".into(), label: labels.columns, value: number(page.columns.count), kind: InputKind::Number },
        Field { key: "columnsGutter".into(), label: labels.gutter, value: number(page.columns.gutter), kind: InputKind::Number },
    ]
}

fn format_label<'a>(id: &'a str, labels: &'a LayoutLabels) -> &'a str {
    match id {
        page_format::SQUARE => labels.format_square.as_str(),
        page_format::CUSTOM => labels.format_custom.as_str(),
        "slide-16-9" => labels.format_slide.as_str(),
        id => page_format::PAGE_FORMATS.iter().find(|format| format.id == id).map_or(id, |format| format.en),
    }
}

fn frame_fields(frame: &Frame, document: &LayoutSnapshot, labels: &LayoutLabels) -> Vec<Field> {
    let bounds = frame.bounds();
    let mut rows = vec![
        Field { key: "x".into(), label: labels.x, value: number(bounds.x), kind: InputKind::Number },
        Field { key: "y".into(), label: labels.y, value: number(bounds.y), kind: InputKind::Number },
        Field { key: "width".into(), label: labels.width, value: number(bounds.width), kind: InputKind::Number },
        Field { key: "height".into(), label: labels.height, value: number(bounds.height), kind: InputKind::Number },
        Field { key: "rotation".into(), label: labels.rotation, value: number(bounds.rotation), kind: InputKind::Number },
        Field { key: "locked".into(), label: labels.locked, value: if frame.locked() { "true".into() } else { "false".into() }, kind: InputKind::Text },
        Field { key: "visible".into(), label: labels.visible, value: if frame.visible() { "true".into() } else { "false".into() }, kind: InputKind::Text },
    ];
    match frame {
        Frame::Rect { fill, stroke, .. } => {
            rows.push(Field { key: "fillEnabled".into(), label: labels.fill_enabled, value: fill.is_some().to_string(), kind: InputKind::Text });
            rows.push(Field { key: "fillAlpha".into(), label: labels.fill_alpha, value: number(fill.map(|color| color[3]).unwrap_or(1.0)), kind: InputKind::Number });
            rows.push(Field { key: "strokeEnabled".into(), label: labels.stroke_enabled, value: stroke.is_some().to_string(), kind: InputKind::Text });
            rows.push(Field { key: "strokeAlpha".into(), label: labels.stroke_alpha, value: number(stroke.map(|color| color[3]).unwrap_or(1.0)), kind: InputKind::Number });
            rows.push(Field { key: "fill".into(), label: labels.fill, value: rgba_to_hex(fill), kind: InputKind::Color });
            rows.push(Field { key: "stroke".into(), label: labels.stroke, value: rgba_to_hex(stroke), kind: InputKind::Color });
        }
        Frame::Text { columns, inset, .. } => {
            rows.push(Field { key: "columns".into(), label: labels.columns, value: number(columns), kind: InputKind::Number });

            rows.push(Field { key: "insetX".into(), label: labels.inset_x, value: number(inset.x), kind: InputKind::Number });
            rows.push(Field { key: "insetY".into(), label: labels.inset_y, value: number(inset.y), kind: InputKind::Number });
            rows.push(Field { key: "insetWidth".into(), label: labels.inset_width, value: number(inset.width), kind: InputKind::Number });
            rows.push(Field { key: "insetHeight".into(), label: labels.inset_height, value: number(inset.height), kind: InputKind::Number });

        }
        Frame::Image { link_id, .. } => {
            let link = document.links.iter().find(|link| link.id == *link_id);
            let path = link.map(|link| link.path.clone()).unwrap_or_default();
            let width = link.map(|link| number(link.width)).unwrap_or_default();
            let height = link.map(|link| number(link.height)).unwrap_or_default();
            let dpi = link.map(|link| number(link.dpi)).unwrap_or_default();
            let profile = link.and_then(|link| link.color_profile.clone()).unwrap_or_default();
            rows.push(Field { key: "linkPath".into(), label: labels.link_path, value: path, kind: InputKind::Text });
            rows.push(Field { key: "linkWidth".into(), label: labels.link_width, value: width, kind: InputKind::Number });
            rows.push(Field { key: "linkHeight".into(), label: labels.link_height, value: height, kind: InputKind::Number });
            rows.push(Field { key: "dpi".into(), label: labels.dpi, value: dpi, kind: InputKind::Number });
            rows.push(Field { key: "colorProfile".into(), label: labels.color_profile, value: profile, kind: InputKind::Text });
        }
        Frame::Card { .. } => {}
    }
    rows
}


/// 📏️ The longest card text one input holds; longer text is edited span by span.
const CARD_INLINE_TEXT_BYTES: usize = 252;

fn card_action(field: &str, frame_id: &str, page_id: &str) -> UiAssemblyResult<(semio_plugin::ActionId, semio_plugin::UiValue)> {
    let (action, args) = layout_action("patchFrame", Some(ui_value_map([("field", ui_value_text(field)?), ("frameId", ui_value_text(frame_id)?), ("pageId", ui_value_text(page_id)?)])?))?;
    Ok((action, args.ok_or_else(admit)?))
}

fn card_item(field: &str, label: &str, control: BuiltNode) -> UiAssemblyResult<BuiltNode> {
    ui::tree_item(ui::Label(text(label)?)).try_id(format!("layout-play-inspector.patchFrame.{field}")).map_err(|_| admit())?.try_child(control).map_err(|_| admit())?.try_build().map_err(|_| admit())
}

/// 🫧️ Numbers and colours stream as one press of the framework scrub tool; text holds its draft until Enter or blur.
fn card_input(field: &str, label: &str, value: &str, kind: InputKind, range: Option<[f64; 3]>, frame_id: &str, page_id: &str) -> UiAssemblyResult<BuiltNode> {
    let (action, args) = card_action(field, frame_id, page_id)?;
    let mut input = ui::input(kind).value(text(value)?).try_id(format!("layout-play-inspector.patchFrame.{field}.input")).map_err(|_| admit())?.try_label(label).map_err(|_| admit())?;
    if let Some([minimum, maximum, step]) = range {
        input = input.min(minimum).max(maximum).step(step);
    }
    let continuous = matches!(kind, InputKind::Color | InputKind::Number);
    let trigger = if continuous { Trigger::Change } else { Trigger::Commit };
    if !continuous {
        input = input.commit(text("blur")?);
    }
    card_item(field, label, input.try_on_with(trigger, action, args).map_err(|_| admit())?.try_build().map_err(|_| admit())?)
}

fn card_toggle(field: &str, label: &str, on: bool, frame_id: &str, page_id: &str) -> UiAssemblyResult<BuiltNode> {
    let (action, args) = card_action(field, frame_id, page_id)?;
    let control = ui::toggle(on).try_id(format!("layout-play-inspector.patchFrame.{field}.input")).map_err(|_| admit())?.try_label(label).map_err(|_| admit())?.try_on_with(Trigger::Change, action, args).map_err(|_| admit())?.try_build().map_err(|_| admit())?;
    card_item(field, label, control)
}

fn card_long_text(windows: &semio_plugin::TreeWindows<'_>, field: &str, label: &str, content: &str, frame_id: &str, page_id: &str) -> UiAssemblyResult<BuiltNode> {
    let location = format!("layout-play-inspector.patchFrame.{field}");
    let stamp = text_chunks::fingerprint(content.as_bytes());
    let ranges = text_chunks::ranges(content);
    let item = ui::tree_item(ui::Label(text(label)?)).try_id(&location).map_err(|_| admit())?;
    semio_plugin::tree_window_indexed_item(windows, item, &location, true, ranges.len(), |index| {
        let range = ranges.get(index).ok_or_else(admit)?;
        card_input(&format!("{field}.chunk.{}.{}.{stamp}", range.start, range.end), label, &content[range.bytes.clone()], InputKind::LongText, None, frame_id, page_id)
    })
}

fn link_title(link: &semio_s_artifact_layout_layout_model::ImageLink) -> &str {
    if link.path.is_empty() { &link.id } else { &link.path }
}

fn link_choices(document: &LayoutSnapshot) -> impl Iterator<Item = (&str, &str)> + Clone {
    document.links.iter().map(|link| (link.id.as_str(), link_title(link)))
}

/// 🃏️ One control per descriptor field, then the linked file of cards that read one. `prefix` is `parent.` for shared parent frames.
fn card_rows<'a>(windows: &'a semio_plugin::TreeWindows<'_>, prefix: &'a str, frame: &'a Frame, page_id: &'a str, document: &'a LayoutSnapshot, labels: &'a LayoutLabels) -> Vec<Row<'a>> {
    let Frame::Card { id, card_kind, content, link_id, .. } = frame else { return Vec::new() };
    let Some(card) = cards::entry(card_kind) else {
        return vec![lazy(move || tree_item_desc("layout-play-inspector.frame.card-unknown", ui_label(labels.card_kind_unknown.as_str())?, Some(card_kind.clone())))];
    };
    let descriptor = card.descriptor;
    let record = cards::CardContent::parse(content).unwrap_or_default();
    let mut rows: Vec<Row<'a>> = Vec::new();
    for field in descriptor.fields {
        let name = card_text(field.label, labels);
        let key = format!("{prefix}card.{}", field.key);
        match field.kind {
            cards::CardFieldKind::Text { multiline, .. } => {
                let value = record.text(descriptor, field.key);
                rows.push(lazy(move || {
                    if value.len() > CARD_INLINE_TEXT_BYTES {
                        card_long_text(windows, &key, name, &value, id, page_id)
                    } else {
                        card_input(&key, name, &value, if multiline { InputKind::LongText } else { InputKind::Text }, None, id, page_id)
                    }
                }));
            }
            cards::CardFieldKind::Number { minimum, maximum, step } => {
                let value = number(record.number(descriptor, field.key));
                rows.push(lazy(move || card_input(&key, name, &value, InputKind::Number, Some([minimum, maximum, step]), id, page_id)));
            }
            cards::CardFieldKind::Flag => {
                let on = record.flag(descriptor, field.key);
                rows.push(lazy(move || card_toggle(&key, name, on, id, page_id)));
            }
            cards::CardFieldKind::Color => {
                let color = record.color(descriptor, field.key);
                let hex = cards::format_color(color)[..7].to_string();
                let alpha_key = format!("{key}.alpha");
                rows.push(lazy(move || card_input(&key, name, &hex, InputKind::Color, None, id, page_id)));
                rows.push(lazy(move || card_input(&alpha_key, &format!("{name} \u{b7} {}", labels.opacity.as_str()), &number(color[3]), InputKind::Number, Some([0.0, 1.0, 0.01]), id, page_id)));
            }
            cards::CardFieldKind::Choice { options } => {
                let value = record.text(descriptor, field.key);
                rows.push(lazy(move || select_row_at(&format!("layout-play-inspector.patchFrame.{key}"), "patchFrame", &key, name, &value, options.iter().map(|option| (option.value, card_text(option.label, labels))), Some(id), Some(page_id))));
            }
        }
    }
    if !descriptor.media.is_empty() {
        let key = format!("{prefix}linkId");
        rows.push(lazy(move || choice_row(windows, "patchFrame", &key, labels.asset, link_id.as_deref().unwrap_or(""), std::iter::once(("", labels.thread_none.as_str())).chain(link_choices(document)), Some(id), Some(page_id))));
    }
    rows
}

fn byte_chars(content: &str, byte: u64) -> usize {
    let byte=usize::try_from(byte).unwrap_or(content.len());
    content.get(..byte.min(content.len())).unwrap_or(content).chars().count()
}

fn field_row(command: &str, field: &Field, frame_id: Option<&str>, page_id: Option<&str>) -> UiAssemblyResult<BuiltNode> {
    let args = match (frame_id, page_id) {
        (Some(frame_id), Some(page_id)) => ui_value_map([("field", ui_value_text(&field.key)?), ("frameId", ui_value_text(frame_id)?), ("pageId", ui_value_text(page_id)?)])?,
        (None, Some(page_id)) => ui_value_map([("field", ui_value_text(&field.key)?), ("pageId", ui_value_text(page_id)?)])?,
        _ => ui_value_map([("field", ui_value_text(&field.key)?)])?,
    };
    let (action, args) = layout_action(command, Some(args))?;
    let id = format!("layout-play-inspector.{command}.{}.input", field.key);
    let key = field.key.rsplit('.').next().unwrap_or(&field.key);
    if matches!(key, "snapToBaseline" | "locked" | "visible" | "fillEnabled" | "strokeEnabled") {
        let control = ui::toggle(field.value == "true").try_id(&id).map_err(|_| admit())?.try_label(field.label.as_str()).map_err(|_| admit())?.try_on_with(Trigger::Change, action, args.ok_or_else(admit)?).map_err(|_| admit())?.try_build().map_err(|_| admit())?;
        return ui::tree_item(ui::Label(text(field.label.as_str())?)).try_id(format!("layout-play-inspector.{command}.{}", field.key)).map_err(|_| admit())?.try_child(control).map_err(|_| admit())?.try_build().map_err(|_| admit());
    }
    let mut input = ui::input(field.kind).value(text(&field.value)?).try_id(&id).map_err(|_| admit())?.try_label(field.label.as_str()).map_err(|_| admit())?;
    let trigger = if matches!(field.kind, InputKind::Color) { Trigger::Change } else { Trigger::Commit };
    if !matches!(field.kind, InputKind::Color) {
        input = input.commit(text("blur")?);
    }
    if field.kind == InputKind::Number {
        input = input.step(if matches!(key, "columns" | "columnsCount" | "dpi" | "linkWidth" | "linkHeight") || field.key.starts_with("run.") { 1.0 } else { 0.1 });
        if field.key.ends_with("Alpha") { input = input.min(0.0).max(1.0).step(0.01); }
        if matches!(key, "width" | "height" | "columns" | "columnsCount" | "dpi" | "linkWidth" | "linkHeight") { input = input.min(1.0); }
    }
    let control = input.try_on_with(trigger, action, args.ok_or_else(admit)?).map_err(|_| admit())?.try_build().map_err(|_| admit())?;
    ui::tree_item(ui::Label(text(field.label.as_str())?)).try_id(format!("layout-play-inspector.{}.{}", command, field.key)).map_err(|_| admit())?.try_child(control).map_err(|_| admit())?.try_build().map_err(|_| admit())
}

fn wrap_row(frame_id: &str, page_id: &str, wrap_mode: &str, labels: &LayoutLabels) -> UiAssemblyResult<BuiltNode> {
    let args = ui_value_map([("field", ui_value_text("wrapMode")?), ("frameId", ui_value_text(frame_id)?), ("pageId", ui_value_text(page_id)?)])?;
    let (action, args) = layout_action("patchFrame", Some(args))?;
    let mut input = ui::select(text(wrap_mode)?).try_id("layout-play-inspector.patchFrame.wrapMode").map_err(|_| admit())?.try_label(labels.wrap_mode.as_str()).map_err(|_| admit())?;
    for (value, label) in [("none", labels.wrap_none), ("box", labels.wrap_box), ("contour", labels.wrap_contour)] {
        input = input.try_item(text(value)?, ui::Label(text(label.as_str())?)).map_err(|_| admit())?;
    }
    let control = input.try_on_with(Trigger::Change, action, args.ok_or_else(admit)?).map_err(|_| admit())?.try_build().map_err(|_| admit())?;
    ui::tree_item(ui::Label(text(labels.wrap_mode.as_str())?)).try_id("layout-play-inspector.frame.wrapMode").map_err(|_| admit())?.try_child(control).map_err(|_| admit())?.try_build().map_err(|_| admit())
}

fn paragraph_input(style_id: &str, key: &str, label: LabelText, value: String, kind: InputKind) -> UiAssemblyResult<BuiltNode> {
    let field = format!("{style_id}.{key}");
    document_input(&format!("layout-play-inspector.patchDocument.{field}"), &field, label, value, kind)
}

fn document_input(location: &str, field: &str, label: LabelText, value: String, kind: InputKind) -> UiAssemblyResult<BuiltNode> {
    let args = ui_value_map([("field", ui_value_text(field)?)])?;
    let (action, args) = layout_action("patchDocument", Some(args))?;
    let mut input = ui::input(kind).value(text(&value)?).try_id(format!("{location}.input")).map_err(|_| admit())?.try_label(label.as_str()).map_err(|_| admit())?;
    let trigger = if matches!(kind, InputKind::Color) { Trigger::Change } else { Trigger::Commit };
    if kind == InputKind::Number {
        let key = field.rsplit('.').next().unwrap_or(field);
        input = input.step(if key == "fontWeight" { 100.0 } else { 0.1 });
        if key == "colorAlpha" { input = input.min(0.0).max(1.0).step(0.01); }
    }
    if kind != InputKind::Color { input = input.commit(text("blur")?); }
    let control = input.try_on_with(trigger, action, args.ok_or_else(admit)?).map_err(|_| admit())?.try_build().map_err(|_| admit())?;
    ui::tree_item(ui::Label(text(label.as_str())?)).try_id(location).map_err(|_| admit())?.try_child(control).map_err(|_| admit())?.try_build().map_err(|_| admit())
}

fn paragraph_alignment(style_id: &str, alignment: &str, labels: &LayoutLabels) -> UiAssemblyResult<BuiltNode> {
    let field = format!("{style_id}.alignment");
    let args = ui_value_map([("field", ui_value_text(&field)?)])?;
    let (action, args) = layout_action("patchDocument", Some(args))?;
    let mut input = ui::select(text(alignment)?).try_id(format!("layout-play-inspector.patchDocument.{field}.input")).map_err(|_| admit())?.try_label(labels.alignment.as_str()).map_err(|_| admit())?;
    for (value, label) in [("left", labels.align_left), ("center", labels.align_center), ("right", labels.align_right), ("justify", labels.align_justify)] {
        input = input.try_item(text(value)?, ui::Label(text(label.as_str())?)).map_err(|_| admit())?;
    }
    let control = input.try_on_with(Trigger::Change, action, args.ok_or_else(admit)?).map_err(|_| admit())?.try_build().map_err(|_| admit())?;
    ui::tree_item(ui::Label(text(labels.alignment.as_str())?)).try_id(format!("layout-play-inspector.patchDocument.{field}")).map_err(|_| admit())?.try_child(control).map_err(|_| admit())?.try_build().map_err(|_| admit())
}

fn grouped(id: &str, label: &str, children: impl IntoIterator<Item = BuiltNode>) -> UiAssemblyResult<BuiltNode> {
    let mut row = ui::tree_item(ui::Label(text(label)?)).try_id(id).map_err(|_| admit())?;
    for child in children { row = row.try_child(child).map_err(|_| admit())?; }
    row.try_build().map_err(|_| admit())
}

fn paragraph_row(style: &semio_s_artifact_layout_layout_model::ParagraphStyle, labels: &LayoutLabels) -> UiAssemblyResult<BuiltNode> {
    grouped(&format!("layout-play-inspector.paragraph.{}", style.id), &style.name, [
        paragraph_input(&style.id, "name", labels.name, style.name.clone(), InputKind::Text)?,
        paragraph_input(&style.id, "fontFamily", labels.font_family, style.font_family.clone(), InputKind::Text)?,
        paragraph_input(&style.id, "fontSize", labels.font_size, number(style.font_size), InputKind::Number)?,
        paragraph_input(&style.id, "fontWeight", labels.font_weight, number(style.font_weight), InputKind::Number)?,
        paragraph_input(&style.id, "leading", labels.leading, number(style.leading), InputKind::Number)?,
        paragraph_input(&style.id, "tracking", labels.tracking, number(style.tracking), InputKind::Number)?,
        paragraph_alignment(&style.id, &style.alignment, labels)?,
        paragraph_input(&style.id, "spaceBefore", labels.space_before, style.space_before.map(number).unwrap_or_default(), InputKind::Number)?,
        paragraph_input(&style.id, "spaceAfter", labels.space_after, style.space_after.map(number).unwrap_or_default(), InputKind::Number)?,
        paragraph_input(&style.id, "firstLineIndent", labels.first_line_indent, style.first_line_indent.map(number).unwrap_or_default(), InputKind::Number)?,
        paragraph_input(&style.id, "leftIndent", labels.left_indent, style.left_indent.map(number).unwrap_or_default(), InputKind::Number)?,
        paragraph_input(&style.id, "rightIndent", labels.right_indent, style.right_indent.map(number).unwrap_or_default(), InputKind::Number)?,
        select_row("patchDocument", &format!("{}.listKind", style.id), labels.list_kind, style.list_kind.as_deref().unwrap_or("none"), [("none", labels.list_none.as_str()), ("bullet", labels.list_bullet.as_str()), ("number", labels.list_number.as_str())], None, None)?,
        paragraph_input(&style.id, "listMarker", labels.list_marker, style.list_marker.clone().unwrap_or_default(), InputKind::Text)?,
        document_button(&format!("{}.delete", style.id), "true", labels.delete_paragraph_style)?,
    ])
}

fn character_row(style: &semio_s_artifact_layout_layout_model::CharacterStyle, labels: &LayoutLabels) -> UiAssemblyResult<BuiltNode> {
    grouped(&format!("layout-play-inspector.character.{}", style.id), style.name.as_deref().unwrap_or(&style.id), [
        paragraph_input(&style.id, "name", labels.name, style.name.clone().unwrap_or_default(), InputKind::Text)?,
        paragraph_input(&style.id, "fontFamily", labels.font_family, style.font_family.clone().unwrap_or_default(), InputKind::Text)?,
        paragraph_input(&style.id, "fontSize", labels.font_size, style.font_size.map(number).unwrap_or_default(), InputKind::Number)?,
        paragraph_input(&style.id, "fontWeight", labels.font_weight, style.font_weight.map(number).unwrap_or_default(), InputKind::Number)?,
        select_row("patchDocument", &format!("{}.italic", style.id), labels.italic, style.italic.map(|flag| if flag { "true" } else { "false" }).unwrap_or(""), [("", labels.inherit.as_str()), ("true", labels.on.as_str()), ("false", labels.off.as_str())], None, None)?,
        document_toggle(&format!("{}.colorEnabled", style.id), style.color.is_some(), labels.color_enabled)?,
        paragraph_input(&style.id, "color", labels.color, rgba_to_hex(&style.color), InputKind::Color)?,
        paragraph_input(&style.id, "colorAlpha", labels.opacity, number(style.color.map(|color| color[3]).unwrap_or(1.0)), InputKind::Number)?,
        paragraph_input(&style.id, "tracking", labels.tracking, style.tracking.map(number).unwrap_or_default(), InputKind::Number)?,
        document_button(&format!("{}.delete", style.id), "true", labels.delete_character_style)?,
    ])
}

/// 🎨️ What a character style is called in a list: its name, else the emphasis it sets, else its id.
fn character_style_title(style: &semio_s_artifact_layout_layout_model::CharacterStyle, labels: &LayoutLabels) -> String {
    if let Some(name) = style.name.as_deref().filter(|name| !name.is_empty()) {
        return name.to_string();
    }
    let emphasis: Vec<&str> = [(style.font_weight.is_some_and(|weight| weight >= 600), &labels.bold), (style.italic == Some(true), &labels.italic)].into_iter().filter(|(on, _)| *on).map(|(_, label)| label.as_str()).collect();
    if emphasis.is_empty() { style.id.clone() } else { emphasis.join(" ") }
}

/// 🖍️ Sets the text last selected on the canvas in one of the document's character styles, or clears it.
fn selection_style_row(windows: &semio_plugin::TreeWindows<'_>, document: &LayoutSnapshot, labels: &LayoutLabels) -> UiAssemblyResult<BuiltNode> {
    let id = "layout-play-inspector.styleTextSelection.styleId";
    let item = ui::tree_item(ui::Label(text(labels.selection_style.as_str())?)).try_id(id).map_err(|_| admit())?;
    semio_plugin::tree_window_indexed_item(windows, item, id, false, document.character_styles.len() + 1, |index| {
        let style = index.checked_sub(1).map(|at| document.character_styles.get(at).ok_or_else(admit)).transpose()?;
        let title = style.map_or_else(|| labels.thread_none.as_str().to_string(), |style| character_style_title(style, labels));
        let args = ui_value_map([("styleId", ui_value_text(style.map_or("", |style| style.id.as_str()))?)])?;
        semio_plugin::tree_item_with_action(format!("{id}.choice.{index}"), ui_label(&title)?, None, layout_action("styleTextSelection", Some(args))?)
    })
}

fn story_select(windows: &semio_plugin::TreeWindows<'_>, frame_id: &str, page_id: &str, story_id: &str, document: &LayoutSnapshot, labels: &LayoutLabels) -> UiAssemblyResult<BuiltNode> {
    choice_row(windows, "patchFrame", "storyId", labels.story, story_id, document.stories.iter().map(|story| (story.id.as_str(), story.id.as_str())), Some(frame_id), Some(page_id))
}

fn style_run(windows: &semio_plugin::TreeWindows<'_>, frame_id: &str, page_id: &str, index: usize, run: &semio_s_artifact_layout_layout_model::TextStyleRun, content: &str, document: &LayoutSnapshot, labels: &LayoutLabels) -> UiAssemblyResult<BuiltNode> {
    let prefix = format!("run.{index}");
    let mut row = ui::tree_item(ui::Label(text(&format!("{} {}", labels.style_run.as_str(), index + 1))?)).try_id(format!("layout-play-inspector.patchFrame.{prefix}")).map_err(|_| admit())?;
    for (key, label, value) in [("start", labels.style_start, byte_chars(content, run.start)), ("end", labels.style_end, byte_chars(content, run.end))] {
        row = row.try_child(field_row("patchFrame", &Field { key: format!("{prefix}.{key}"), label, value: number(value), kind: InputKind::Number }, Some(frame_id), Some(page_id))?).map_err(|_| admit())?;
    }
    row=row.try_child(choice_row(windows,"patchFrame",&format!("{prefix}.paragraphStyle"),labels.paragraph_style,run.paragraph_style_id.as_deref().unwrap_or(""),std::iter::once(("",labels.thread_none.as_str())).chain(document.paragraph_styles.iter().map(|style|(style.id.as_str(),style.name.as_str()))),Some(frame_id),Some(page_id))?).map_err(|_|admit())?;
    row=row.try_child(choice_row(windows,"patchFrame",&format!("{prefix}.characterStyle"),labels.character_style,run.character_style_id.as_deref().unwrap_or(""),std::iter::once(("",labels.thread_none.as_str())).chain(document.character_styles.iter().map(|style|(style.id.as_str(),style.name.as_deref().unwrap_or(&style.id)))),Some(frame_id),Some(page_id))?).map_err(|_|admit())?;
    row.try_child(frame_button(frame_id, page_id, &format!("{prefix}.delete"), labels.delete_style_run)?).map_err(|_| admit())?.try_build().map_err(|_| admit())
}

fn select_row<'a>(command: &str, field: &str, label: LabelText, value: &str, choices: impl IntoIterator<Item = (&'a str, &'a str)>, frame_id: Option<&str>, page_id: Option<&str>) -> UiAssemblyResult<BuiltNode> {
    select_row_at(&format!("layout-play-inspector.{command}.{field}"), command, field, label.as_str(), value, choices, frame_id, page_id)
}


fn choice_arguments(field: &str, value: Option<&str>, frame_id: Option<&str>, page_id: Option<&str>) -> UiAssemblyResult<semio_plugin::UiValue> {
    let mut builder = semio_plugin::UiMapBuilder::try_new().ok_or_else(admit)?;
    for (key, value) in [("field", Some(field)), ("frameId", frame_id), ("pageId", page_id), ("value", value)] {
        if let Some(value) = value {
            builder.push(key.into(), ui_value_text(value)?).map_err(|_| admit())?;
        }
    }
    Ok(semio_plugin::UiValue::Map(builder.finish()))
}

fn select_row_at<'a>(location: &str, command: &str, field: &str, label: &str, value: &str, choices: impl IntoIterator<Item = (&'a str, &'a str)>, frame_id: Option<&str>, page_id: Option<&str>) -> UiAssemblyResult<BuiltNode> {
    let (action, args) = layout_action(command, Some(choice_arguments(field, None, frame_id, page_id)?))?;
    let id = location;
    let mut input = ui::select(text(value)?).try_id(format!("{id}.input")).map_err(|_| admit())?.try_label(label).map_err(|_| admit())?;
    for (value, label) in choices { input = input.try_item(text(value)?, ui::Label(text(label)?)).map_err(|_| admit())?; }
    let control = input.try_on_with(Trigger::Change, action, args.ok_or_else(admit)?).map_err(|_| admit())?.try_build().map_err(|_| admit())?;
    ui::tree_item(ui::Label(text(label)?)).try_id(id).map_err(|_| admit())?.try_child(control).map_err(|_| admit())?.try_build().map_err(|_| admit())
}

fn choice_row<'a>(windows: &semio_plugin::TreeWindows<'_>, command: &str, field: &str, label: LabelText, current: &str, choices: impl Iterator<Item = (&'a str, &'a str)>+Clone, frame_id: Option<&str>, page_id: Option<&str>) -> UiAssemblyResult<BuiltNode> {
    let id = format!("layout-play-inspector.{command}.{field}");
    let selected = choices.clone().find(|(value, _)| *value == current).map_or(current, |(_, label)| label);
    let item = ui::tree_item(ui::Label(text(label.as_str())?)).try_id(&id).map_err(|_| admit())?.description(text(selected)?);
    semio_plugin::tree_window_indexed_item(windows, item, &id, false, choices.clone().count(), |index| {
        let (value,title)=choices.clone().nth(index).ok_or_else(admit)?;
        let args = choice_arguments(field, Some(value), frame_id, page_id)?;
        let mut row = semio_plugin::tree_item_with_action(format!("{id}.choice.{index}"), ui_label(title)?, None, layout_action(command, Some(args))?)?;
        if let semio_plugin::Component::TreeItem(props) = &mut row.component { props.selected = Some(value == current); }
        Ok(row)
    })
}

fn chunked_text(windows: &semio_plugin::TreeWindows<'_>, location: &str, field: &str, content: &str, label: LabelText, stamp: &str) -> UiAssemblyResult<BuiltNode> {
    let ranges = text_chunks::ranges(content);
    let item = ui::tree_item(ui::Label(text(label.as_str())?)).try_id(location).map_err(|_| admit())?;
    semio_plugin::tree_window_indexed_item(windows, item, location, true, ranges.len(), |index| {
        let range=ranges.get(index).ok_or_else(admit)?;
        document_input(&format!("{location}.span.{}.{}", range.start, range.end), &format!("{field}.chunk.{}.{}.{stamp}", range.start, range.end), label, content[range.bytes.clone()].into(), InputKind::LongText)
    })
}

fn chunked_bytes(windows: &semio_plugin::TreeWindows<'_>, location: &str, field: &str, bytes: &[u8], label: LabelText, stamp: &str) -> UiAssemblyResult<BuiltNode> {
    let ranges = text_chunks::byte_ranges(bytes.len());
    let item = ui::tree_item(ui::Label(text(label.as_str())?)).try_id(location).map_err(|_| admit())?;
    semio_plugin::tree_window_indexed_item(windows, item, location, true, ranges.len(), |index| {
        let range=ranges.get(index).ok_or_else(admit)?;
        let value = bytes[range.clone()].iter().map(|byte| format!("{byte:02x}")).collect();
        document_input(&format!("{location}.span.{}.{}", range.start, range.end), &format!("{field}.bytes.{}.{}.{stamp}", range.start, range.end), label, value, InputKind::Text)
    })
}

fn thread_select(windows: &semio_plugin::TreeWindows<'_>, frame_id: &str, page_id: &str, thread_next: &Option<String>, document: &LayoutSnapshot, labels: &LayoutLabels) -> UiAssemblyResult<BuiltNode> {
    let choices = document.pages.iter().flat_map(|page| &page.frames).filter_map(|frame| match frame { Frame::Text { id, .. } if id != frame_id => Some((id.as_str(), id.as_str())), _ => None });
    choice_row(windows, "patchFrame", "threadNext", labels.thread_next, thread_next.as_deref().unwrap_or(""), std::iter::once(("", labels.thread_none.as_str())).chain(choices), Some(frame_id), Some(page_id))
}

fn layer_name(page_id: &str, layer_id: &str, name: &str, labels: &LayoutLabels) -> UiAssemblyResult<BuiltNode> {
    let field = format!("{layer_id}.name");
    let args = ui_value_map([("field", ui_value_text(&field)?), ("pageId", ui_value_text(page_id)?), ("value", ui_value_text(name)?)])?;
    let (action, args) = layout_action("patchPage", Some(args))?;
    let control = ui::input(InputKind::Text).value(text(name)?).try_id(format!("layout-play-inspector.patchPage.{field}.input")).map_err(|_| admit())?.try_label(labels.name.as_str()).map_err(|_| admit())?.commit(text("blur")?).try_on_with(Trigger::Commit, action, args.ok_or_else(admit)?).map_err(|_| admit())?.try_build().map_err(|_| admit())?;
    ui::tree_item(ui::Label(text(&format!("{} {}", labels.group_layer.as_str(), name))?)) .try_id(format!("layout-play-inspector.patchPage.{field}")).map_err(|_| admit())?.try_child(control).map_err(|_| admit())?.try_build().map_err(|_| admit())
}

fn layer_flag(page_id: &str, layer_id: &str, key: &str, on: bool, label: LabelText) -> UiAssemblyResult<BuiltNode> {
    let field = format!("{layer_id}.{key}");
    let args = ui_value_map([("field", ui_value_text(&field)?), ("pageId", ui_value_text(page_id)?)])?;
    let (action, args) = layout_action("patchPage", Some(args))?;
    let control = ui::toggle(on).try_id(format!("layout-play-inspector.patchPage.{field}.input")).map_err(|_| admit())?.try_label(label.as_str()).map_err(|_| admit())?.try_on_with(Trigger::Change, action, args.ok_or_else(admit)?).map_err(|_| admit())?.try_build().map_err(|_| admit())?;
    ui::tree_item(ui::Label(text(label.as_str())?)).try_id(format!("layout-play-inspector.patchPage.{field}")).map_err(|_| admit())?.try_child(control).map_err(|_| admit())?.try_build().map_err(|_| admit())
}

fn document_button(field: &str, value: &str, label: LabelText) -> UiAssemblyResult<BuiltNode> {
    document_button_at(&format!("layout-play-inspector.patchDocument.{field}"), field, value, label)
}

fn document_button_at(location: &str, field: &str, value: &str, label: LabelText) -> UiAssemblyResult<BuiltNode> {
    let args = ui_value_map([("field", ui_value_text(field)?), ("value", ui_value_text(value)?)])?;
    let (action, args) = layout_action("patchDocument", Some(args))?;
    let control = ui::button(ui::Label(text(label.as_str())?)).try_id(format!("{location}.input")).map_err(|_| admit())?.try_on_with(Trigger::Activate, action, args.ok_or_else(admit)?).map_err(|_| admit())?.try_build().map_err(|_| admit())?;
    ui::tree_item(ui::Label(text(label.as_str())?)).try_id(location).map_err(|_| admit())?.try_child(control).map_err(|_| admit())?.try_build().map_err(|_| admit())
}

fn document_toggle(field: &str, on: bool, label: LabelText) -> UiAssemblyResult<BuiltNode> {
    document_toggle_at(&format!("layout-play-inspector.patchDocument.{field}"), field, on, label)
}

fn document_toggle_at(location: &str, field: &str, on: bool, label: LabelText) -> UiAssemblyResult<BuiltNode> {
    let args = ui_value_map([("field", ui_value_text(field)?)])?;
    let (action, args) = layout_action("patchDocument", Some(args))?;
    let control = ui::toggle(on).try_id(format!("{location}.input")).map_err(|_| admit())?.try_label(label.as_str()).map_err(|_| admit())?.try_on_with(Trigger::Change, action, args.ok_or_else(admit)?).map_err(|_| admit())?.try_build().map_err(|_| admit())?;
    ui::tree_item(ui::Label(text(label.as_str())?)).try_id(location).map_err(|_| admit())?.try_child(control).map_err(|_| admit())?.try_build().map_err(|_| admit())
}

fn parent_select(windows: &semio_plugin::TreeWindows<'_>, page_id: &str, parent_page_id: &Option<String>, document: &LayoutSnapshot, labels: &LayoutLabels) -> UiAssemblyResult<BuiltNode> {
    choice_row(windows, "patchPage", "parentPageId", labels.parent_page, parent_page_id.as_deref().unwrap_or(""), std::iter::once(("", labels.thread_none.as_str())).chain(document.parent_pages.iter().map(|parent| (parent.id.as_str(), parent.name.as_str()))), None, Some(page_id))
}

fn parent_frame_fields(windows: &semio_plugin::TreeWindows<'_>, document: &LayoutSnapshot, page_id: &str, frame: &Frame, labels: &LayoutLabels) -> UiAssemblyResult<BuiltNode> {
    let page = document.pages.iter().find(|page| page.id == page_id).ok_or_else(admit)?;
    let parent = page.parent_page_id.as_ref().and_then(|id| document.parent_pages.iter().find(|parent| parent.id == *id)).ok_or_else(admit)?;
    let mut fields = frame_fields(frame, document, labels);
    fields.retain(|field| !matches!(field.key.as_str(), "linkPath" | "linkWidth" | "linkHeight" | "dpi" | "colorProfile") && !field.key.starts_with("drawingText"));
    for field in &mut fields { field.key = format!("parent.{}", field.key); }
    let mut nodes: Vec<_> = fields.iter().map(|field| field_row("patchFrame", field, Some(frame.id()), Some(page_id))).collect::<UiAssemblyResult<_>>()?;
    for row in card_rows(windows, "parent.", frame, page_id, document, labels) { nodes.push(row()?); }
    nodes.push(choice_row(windows, "patchFrame", "parent.layerId", labels.group_layer, frame.layer_id(), parent.layers.iter().map(|layer| (layer.id.as_str(), layer.name.as_str())), Some(frame.id()), Some(page_id))?);
    if let Frame::Text { story_id, thread_next, wrap_mode, .. } = frame {
        nodes.push(select_row("patchFrame", "parent.wrapMode", labels.wrap_mode, wrap_mode, [("none", labels.wrap_none.as_str()), ("box", labels.wrap_box.as_str()), ("contour", labels.wrap_contour.as_str())], Some(frame.id()), Some(page_id))?);
        nodes.push(choice_row(windows, "patchFrame", "parent.storyId", labels.story, story_id, document.stories.iter().map(|story| (story.id.as_str(), story.id.as_str())), Some(frame.id()), Some(page_id))?);
        let choices = parent.frames.iter().filter_map(|target| match target { Frame::Text { id, .. } if id != frame.id() => Some((id.as_str(), id.as_str())), _ => None });
        nodes.push(choice_row(windows, "patchFrame", "parent.threadNext", labels.thread_next, thread_next.as_deref().unwrap_or(""), std::iter::once(("", labels.thread_none.as_str())).chain(choices), Some(frame.id()), Some(page_id))?);
    }
    if let Frame::Image { link_id, .. } = frame {
        nodes.push(choice_row(windows, "patchFrame", "parent.linkId", labels.asset, link_id, link_choices(document), Some(frame.id()), Some(page_id))?);
    }
    nodes.push(frame_button(frame.id(), page_id, "parent.forward", labels.bring_forward)?);
    nodes.push(frame_button(frame.id(), page_id, "parent.backward", labels.send_backward)?);
    grouped("layout-play-inspector.parent-frame", labels.shared_parent_frame.as_str(), nodes)
}

fn guide_input(page_id: &str, index: usize, key: &str, label: LabelText, value: f64) -> UiAssemblyResult<BuiltNode> {
    let field = format!("guide.{index}.{key}");
    let args = ui_value_map([("field", ui_value_text(&field)?), ("pageId", ui_value_text(page_id)?)])?;
    let (action, args) = layout_action("patchPage", Some(args))?;
    let control = ui::input(InputKind::Number).value(text(&number(value))?).try_id(format!("layout-play-inspector.patchPage.{field}.input")).map_err(|_| admit())?.try_label(label.as_str()).map_err(|_| admit())?.step(0.1).commit(text("blur")?).try_on_with(Trigger::Commit, action, args.ok_or_else(admit)?).map_err(|_| admit())?.try_build().map_err(|_| admit())?;
    ui::tree_item(ui::Label(text(label.as_str())?)).try_id(format!("layout-play-inspector.patchPage.{field}")).map_err(|_| admit())?.try_child(control).map_err(|_| admit())?.try_build().map_err(|_| admit())
}

fn frame_button(frame_id: &str, page_id: &str, field: &str, label: LabelText) -> UiAssemblyResult<BuiltNode> {
    let args = ui_value_map([("field", ui_value_text(field)?), ("frameId", ui_value_text(frame_id)?), ("pageId", ui_value_text(page_id)?), ("value", ui_value_text("true")?)])?;
    let (action, args) = layout_action("patchFrame", Some(args))?;
    let control = ui::button(ui::Label(text(label.as_str())?)).try_id(format!("layout-play-inspector.patchFrame.{field}.input")).map_err(|_| admit())?.try_on_with(Trigger::Activate, action, args.ok_or_else(admit)?).map_err(|_| admit())?.try_build().map_err(|_| admit())?;
    ui::tree_item(ui::Label(text(label.as_str())?)).try_id(format!("layout-play-inspector.patchFrame.{field}")).map_err(|_| admit())?.try_child(control).map_err(|_| admit())?.try_build().map_err(|_| admit())
}

fn page_button(page_id: &str, field: &str, label: LabelText) -> UiAssemblyResult<BuiltNode> {
    page_button_value(page_id, field, "true", label)
}

/// 🖊️ The `createPageDrawing` or destructive `clearPageDrawing` command of one page, addressed by its explicit page id.
fn page_drawing_button(page_id: &str, command: &str, id: &str, label: LabelText) -> UiAssemblyResult<BuiltNode> {
    let (action, args) = layout_action(command, Some(ui_value_map([("pageId", ui_value_text(page_id)?)])?))?;
    let control = ui::button(ui::Label(text(label.as_str())?)).try_id(format!("{id}.input")).map_err(|_| admit())?.try_on_with(Trigger::Activate, action, args.ok_or_else(admit)?).map_err(|_| admit())?.try_build().map_err(|_| admit())?;
    ui::tree_item(ui::Label(text(label.as_str())?)).try_id(id).map_err(|_| admit())?.try_child(control).map_err(|_| admit())?.try_build().map_err(|_| admit())
}

fn page_button_value(page_id: &str, field: &str, value: &str, label: LabelText) -> UiAssemblyResult<BuiltNode> {
    let args = ui_value_map([("field", ui_value_text(field)?), ("pageId", ui_value_text(page_id)?), ("value", ui_value_text(value)?)])?;
    let (action, args) = layout_action("patchPage", Some(args))?;
    let control = ui::button(ui::Label(text(label.as_str())?)).try_id(format!("layout-play-inspector.patchPage.{field}.input")).map_err(|_| admit())?.try_on_with(Trigger::Activate, action, args.ok_or_else(admit)?).map_err(|_| admit())?.try_build().map_err(|_| admit())?;
    ui::tree_item(ui::Label(text(label.as_str())?)).try_id(format!("layout-play-inspector.patchPage.{field}")).map_err(|_| admit())?.try_child(control).map_err(|_| admit())?.try_build().map_err(|_| admit())
}

type Row<'a> = Box<dyn Fn() -> UiAssemblyResult<BuiltNode> + 'a>;

fn lazy<'a>(build: impl Fn() -> UiAssemblyResult<BuiltNode> + 'a) -> Row<'a> {
    Box::new(build)
}

fn field_rows<'a>(fields: &'a [Field], command: &'a str, frame_id: Option<&'a str>, page_id: Option<&'a str>) -> Vec<Row<'a>> {
    fields.iter().map(|field| lazy(move || field_row(command, field, frame_id, page_id))).collect()
}

fn row_section(builder: PanelTreeBuilder, windows: &semio_plugin::TreeWindows<'_>, id: &str, label: LabelText, rows: &[Row<'_>]) -> UiAssemblyResult<PanelTreeBuilder> {
    builder.window_section(windows, id, Some(ui_label(label.as_str())?), true, rows, |build| build())
}

/// 🕹️ The sections of the current selection come first (frame, style runs, page), the document-wide ones after them. Summary stays a read-only tree; document, active page and selected frame are inputs bound to `patchDocument`, `patchPage` and `patchFrame`.
pub fn render(document: &LayoutSnapshot, config: &LayoutWindowConfig, interaction: &LayoutInteractionSnapshot, labels: &LayoutLabels, windows: &semio_plugin::TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let dictionary_stamp = text_chunks::dictionary_stamp(document);
    let mut builder = PanelTreeBuilder::new("layout-play-inspector")?;
    if let Some(frame_id) = interaction.ids.first() {
        builder = frame_sections(builder, document, config, labels, windows, frame_id)?;
    }
    if let Some(page) = document.pages.iter().find(|page| page.id == config.active_page_id) {
        let page_values = page_fields(page, labels);
        let mut page_rows = field_rows(&page_values, "patchPage", None, Some(&page.id));
        page_rows.insert(1, lazy(|| select_row("patchPage", "format", labels.page_format, page_format::format_of(page.width, page.height), page_format::choices().map(|(id, ..)| (id, format_label(id, labels))), None, Some(&page.id))));
        page_rows.insert(2, lazy(|| select_row("patchPage", "orientation", labels.orientation, page_format::orientation_of(page.width, page.height), [(page_format::PORTRAIT, labels.portrait.as_str()), (page_format::LANDSCAPE, labels.landscape.as_str())], None, Some(&page.id))));
        page_rows.push(lazy(|| choice_row(windows, "patchPage", "spreadId", labels.spread, &page.spread_id, document.spreads.iter().map(|spread| (spread.id.as_str(), spread.name.as_str())), None, Some(&page.id))));
        page_rows.push(lazy(|| parent_select(windows, &page.id, &page.parent_page_id, document, labels)));
        if document.background_drawing.is_some() {
            page_rows.push(lazy(|| {
                let control = ui::button(ui::Label(text(labels.copy_document_drawing.as_str())?)).disabled(true).try_id("layout-play-inspector.patchPage.copyDocumentDrawing.input").map_err(|_| admit())?.try_build().map_err(|_| admit())?;
                ui::tree_item(ui::Label(text(labels.copy_document_drawing.as_str())?)).try_id("layout-play-inspector.patchPage.copyDocumentDrawing").map_err(|_| admit())?.description(text(labels.drawing_copy_unavailable.as_str())?).try_child(control).map_err(|_| admit())?.try_build().map_err(|_| admit())
            }));
        }
        page_rows.push(lazy(|| match page.background_drawing {
            Some(_) => page_drawing_button(&page.id, "clearPageDrawing", "layout-play-inspector.clearPageDrawing", labels.clear_page_drawing),
            None => page_drawing_button(&page.id, "createPageDrawing", "layout-play-inspector.createPageDrawing", labels.create_page_drawing),
        }));
        page_rows.push(lazy(|| page_button(&page.id, "addGuide", labels.add_guide)));
        page_rows.push(lazy(|| page_button(&page.id, "moveEarlier", labels.move_earlier)));
        page_rows.push(lazy(|| page_button(&page.id, "moveLater", labels.move_later)));
        if document.pages.len() > 1 { page_rows.push(lazy(|| page_button(&page.id, "delete", labels.delete_page))); }
        page_rows.push(lazy(|| page_button_value(&page.id, "addLayer", labels.group_layer.as_str(), labels.add_layer)));
        builder = row_section(builder, windows, "layout-play-inspector.page", labels.group_page, &page_rows)?;
        let guides: Vec<_> = page.guides.iter().enumerate().collect();
        builder = builder.window_section(windows, "layout-play-inspector.guides", Some(ui_label(labels.guide.as_str())?), true, &guides, |(index, guide)| grouped(&format!("layout-play-inspector.guide.{index}"), &format!("{} {}", labels.guide.as_str(), index + 1), [
            guide_input(&page.id, *index, "x", labels.x, guide.x)?,
            guide_input(&page.id, *index, "y", labels.y, guide.y)?,
            guide_input(&page.id, *index, "width", labels.width, guide.width)?,
            guide_input(&page.id, *index, "height", labels.height, guide.height)?,
            page_button(&page.id, &format!("guide.{index}.moveEarlier"), labels.move_earlier)?,
            page_button(&page.id, &format!("guide.{index}.moveLater"), labels.move_later)?,
            page_button(&page.id, &format!("guide.{index}.delete"), labels.delete_guide)?,
        ]))?;
        builder = builder.window_section(windows, "layout-play-inspector.layers", Some(ui_label(labels.layers.as_str())?), true, &page.layers, |layer| grouped(&format!("layout-play-inspector.layer.{}", layer.id), &layer.name, [
            layer_name(&page.id, &layer.id, &layer.name, labels)?,
            layer_flag(&page.id, &layer.id, "visible", layer.visible, labels.visible)?,
            layer_flag(&page.id, &layer.id, "locked", layer.locked, labels.locked)?,
            page_button(&page.id, &format!("{}.moveEarlier", layer.id), labels.move_earlier)?,
            page_button(&page.id, &format!("{}.moveLater", layer.id), labels.move_later)?,
            page_button(&page.id, &format!("{}.delete", layer.id), labels.delete_layer)?,
        ]))?;
    }
    let items = ui_node_list([
        tree_item_desc("layout-play-inspector.schema", ui_label(labels.schema.as_str())?, Some(LAYOUT_DOCUMENT_SCHEMA.into())),
        tree_item_desc("layout-play-inspector.name", ui_label(labels.name.as_str())?, Some(document.name.clone())),
        tree_item_desc("layout-play-inspector.pages", ui_label(labels.pages.as_str())?, Some(document.pages.len().to_string())),
        tree_item_desc("layout-play-inspector.active-page", ui_label(labels.active_page.as_str())?, Some(config.active_page_id.clone())),
        tree_item_desc("layout-play-inspector.selected-count", ui_label(labels.selected.as_str())?, Some(interaction.ids.len().to_string())),
    ])?;
    builder = builder.section("layout-play-inspector.summary", Some(ui_label(labels.inspection.as_str())?), true, items)?;
    let document_values = document_fields(document, labels);
    builder = row_section(builder, windows, "layout-play-inspector.document", labels.group_document, &field_rows(&document_values, "patchDocument", None, None))?;
    builder = row_section(builder, windows, "layout-play-inspector.create", labels.create, &[
        lazy(|| document_button("addStory", "true", labels.add_story)),
        lazy(|| document_button("addDataField", "true", labels.add_data_member)),
        lazy(|| document_button_at("layout-play-inspector.patchDocument.clearDataFields", &format!("clearDataFields.at.{dictionary_stamp}"), "true", labels.clear_data_fields)),
        lazy(|| document_button("addParagraphStyle", labels.paragraph_style.as_str(), labels.add_paragraph_style)),
        lazy(|| document_button("addCharacterStyle", labels.character_style.as_str(), labels.add_character_style)),
        lazy(|| document_button("addParentPage", labels.parent_page.as_str(), labels.add_parent_page)),
        lazy(|| document_button("addSpread", labels.spread.as_str(), labels.add_spread)),
    ])?;
    builder = builder.window_section(windows, "layout-play-inspector.stories", Some(ui_label(labels.stories.as_str())?), true, &document.stories, |story| {
        let id = format!("story.{}", story.id);
        let mut nodes = vec![chunked_text(windows, &format!("layout-play-inspector.global.story.{}.content", story.id), &format!("{id}.content"), &story.content, labels.story, &text_chunks::fingerprint(story.content.as_bytes()))?];
        let referenced = document.pages.iter().flat_map(|page| &page.frames).chain(document.parent_pages.iter().flat_map(|page| &page.frames)).any(|frame| matches!(frame, Frame::Text { story_id, .. } if story_id == &story.id));
        if !referenced { nodes.push(document_button(&format!("{id}.delete"), "true", labels.delete_story)?); }
        grouped(&format!("layout-play-inspector.{id}"), &story.id, nodes)
    })?;
    let data_rows = data_fields::rows(document);
    builder = builder.window_section(windows, "layout-play-inspector.data", Some(ui_label(labels.data_fields.as_str())?), true, &data_rows, |row| data_fields::render(windows, row, labels, &dictionary_stamp))?;
    builder = builder.window_section(windows, "layout-play-inspector.paragraph-style", Some(ui_label(labels.paragraph_style.as_str())?), true, &document.paragraph_styles, |style| paragraph_row(style, labels))?;
    builder = builder.window_section(windows, "layout-play-inspector.character-style", Some(ui_label(labels.character_style.as_str())?), true, &document.character_styles, |style| character_row(style, labels))?;
    builder = builder.window_section(windows, "layout-play-inspector.spreads", Some(ui_label(labels.spreads.as_str())?), true, &document.spreads, |spread| grouped(&format!("layout-play-inspector.spread.{}", spread.id), &spread.name, [
        paragraph_input(&spread.id, "name", labels.name, spread.name.clone(), InputKind::Text)?,
        document_button(&format!("{}.delete", spread.id), "true", labels.delete_spread)?,
    ]))?;
    builder = builder.window_section(windows, "layout-play-inspector.parents", Some(ui_label(labels.parent_pages.as_str())?), true, &document.parent_pages, |parent| grouped(&format!("layout-play-inspector.parent.{}", parent.id), &parent.name, [
        paragraph_input(&parent.id, "name", labels.name, parent.name.clone(), InputKind::Text)?,
        paragraph_input(&parent.id, "width", labels.width, number(parent.width), InputKind::Number)?,
        paragraph_input(&parent.id, "height", labels.height, number(parent.height), InputKind::Number)?,
        document_button(&format!("{}.capture", parent.id), &config.active_page_id, labels.capture_parent)?,
        document_button(&format!("{}.delete", parent.id), "true", labels.delete_parent_page)?,
    ]))?;
    let used = used_links(document);
    let mut link_rows: Vec<_> = document.links.iter().map(Some).collect();
    if document.links.iter().any(|link| !used.contains(link.id.as_str())) { link_rows.insert(0, None); }
    builder = builder.window_section(windows, "layout-play-inspector.links", Some(ui_label(labels.links.as_str())?), true, &link_rows, |row| match row {
        None => document_button("deleteUnusedLinks", "true", labels.delete_unused_links),
        Some(link) => {
            let delete = (!used.contains(link.id.as_str())).then(|| document_button(&format!("link.{}.delete", link.id), "true", labels.delete_unused_link)).transpose()?;
            grouped(&format!("layout-play-inspector.link.{}", link.id), link_title(link), delete)
        }
    })?;
    builder.build()
}

/// 🖼️ The sections of the selected frame: its fields, then the style runs of its story.
fn frame_sections(builder: PanelTreeBuilder, document: &LayoutSnapshot, config: &LayoutWindowConfig, labels: &LayoutLabels, windows: &semio_plugin::TreeWindows<'_>, frame_id: &str) -> UiAssemblyResult<PanelTreeBuilder> {
    let Some((page_id, source)) = locate_frame(document, frame_id, &config.active_page_id) else {
        let missing = ui_node_list([tree_item_desc("layout-play-inspector.missing", ui_label(labels.selection_not_found.as_str())?, None)])?;
        return builder.section("layout-play-inspector.frame", Some(ui_label(labels.group_frame.as_str())?), true, missing);
    };
    let frame = selection_frame(document, page_id, source);
    let local = document.pages.iter().any(|page| page.id == page_id && page.frames.iter().any(|item| item.id() == frame.id()));
    let mut fields = frame_fields(&frame, document, labels);
    if !local { fields.retain(|field| matches!(field.key.as_str(), "x" | "y" | "width" | "height" | "rotation" | "locked" | "visible" | "linkPath" | "linkWidth" | "linkHeight" | "dpi" | "colorProfile") || field.key.starts_with("drawingText")); }
    let mut frame_rows = field_rows(&fields, "patchFrame", Some(frame_id), Some(page_id));
    if !local {
        frame_rows.push(lazy(|| tree_item_desc("layout-play-inspector.parent-frame.scope", ui_label(labels.parent_frame_scope.as_str())?, None)));
        frame_rows.push(lazy(|| parent_frame_fields(windows, document, page_id, source, labels)));
    }
    if local {
        frame_rows.push(lazy(|| layer_select(windows, frame_id, page_id, frame.layer_id(), document, labels)));
        frame_rows.push(lazy(|| frame_button(frame_id, page_id, "forward", labels.bring_forward)));
        frame_rows.push(lazy(|| frame_button(frame_id, page_id, "backward", labels.send_backward)));
    }
    frame_rows.push(lazy(|| tree_item_desc("layout-play-inspector.frame.kind", ui_label(labels.kind.as_str())?, Some(frame_kind_label(&frame, labels)))));
    if let Frame::Text { wrap_mode, story_id, thread_next, vertical_align, .. } = &frame {
        if let Some(story) = document.stories.iter().find(|story| story.id == *story_id) {
            frame_rows.push(lazy(|| chunked_text(windows, &format!("layout-play-inspector.selected.story.{}.content", story.id), &format!("story.{}.content", story.id), &story.content, labels.story, &text_chunks::fingerprint(story.content.as_bytes()))));
        }
        if local {
            frame_rows.push(lazy(|| wrap_row(frame_id, page_id, wrap_mode, labels)));
            frame_rows.push(lazy(|| select_row("patchFrame", "verticalAlign", labels.vertical_align, vertical_align.as_deref().unwrap_or("top"), [("top", labels.align_top.as_str()), ("center", labels.align_middle.as_str()), ("bottom", labels.align_bottom.as_str())], Some(frame_id), Some(page_id))));
            frame_rows.push(lazy(|| story_select(windows, frame_id, page_id, story_id, document, labels)));
        }
        frame_rows.push(lazy(|| frame_button(frame_id, page_id, "addStyleRun", labels.add_style_run)));
        frame_rows.push(lazy(|| frame_button(frame_id, page_id, "clearStyleRuns", labels.clear_style_runs)));
        if local { frame_rows.push(lazy(|| thread_select(windows, frame_id, page_id, thread_next, document, labels))); }
        frame_rows.push(lazy(|| selection_style_row(windows, document, labels)));
    }
    if local { frame_rows.extend(card_rows(windows, "", &frame, page_id, document, labels)); }
    if let Frame::Image { link_id, .. } = &frame {
        if local { frame_rows.push(lazy(|| choice_row(windows, "patchFrame", "linkId", labels.asset, link_id, link_choices(document), Some(frame_id), Some(page_id)))); }
    }
    if let Some(link_id) = frame.link_id() {
        if let Some(link) = document.links.iter().find(|link| link.id == link_id) {
            if matches!(frame, Frame::Card { .. }) {
                frame_rows.push(lazy(|| field_row("patchFrame", &Field { key: "linkPath".into(), label: labels.link_path, value: link.path.clone(), kind: InputKind::Text }, Some(frame_id), Some(page_id))));
            }
            if !link.artifact_kind.is_empty() {
                frame_rows.push(lazy(|| tree_item_desc("layout-play-inspector.frame.artifact", ui_label(labels.artifact.as_str())?, Some(format!("{} {}", link.artifact_kind, link.artifact_ref)))));
            }
            if semio_s_artifact_layout_layout_editor_commands::native_open(&link.artifact_kind).is_some() && !link.artifact_ref.trim().is_empty() {
                frame_rows.push(lazy(|| frame_button(frame_id, page_id, "open", labels.open_source)));
            }
        }
    }
    let mut builder = row_section(builder, windows, "layout-play-inspector.frame", labels.group_frame, &frame_rows)?;
    if let Frame::Text { story_id, .. } = &frame {
        if let Some(story) = document.stories.iter().find(|story| story.id == *story_id) {
            let runs: Vec<_> = story.style_runs.iter().enumerate().collect();
            builder = builder.window_section(windows, "layout-play-inspector.runs", Some(ui_label(labels.style_run.as_str())?), true, &runs, |(index, run)| style_run(windows, frame_id, page_id, *index, run, &story.content, document, labels))?;
        }
    }
    Ok(builder)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

#[cfg(test)]
#[path = "🧪️tests/🔬️semantic-contract/🦀️.rs"]
mod semantic_contract;

#[cfg(test)]#[path="🧪️tests/📄️drawing/🦀️.rs"]mod page_drawing_control_tests;
