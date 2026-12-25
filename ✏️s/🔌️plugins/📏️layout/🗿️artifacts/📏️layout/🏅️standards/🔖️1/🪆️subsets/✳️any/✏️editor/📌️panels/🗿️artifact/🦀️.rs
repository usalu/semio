//! 📄️ Layout play app panel — the document tree: spreads, pages, frames, parent pages, layers,
//! stories, links and styles of the current layout document.
//!
//! 🪟️ All NINE sections are virtualised the framework way: each publishes its FULL extent through
//! `TreeWindow { total, offset }` and materialises only the slice the host asked for
//! (`ViewModel::tree_windows`, read once per render as [`TreeWindows`]). A real print document —
//! hundreds of frames, links and styles across every page — therefore scrolls as one document; there
//! is no page cursor, no `.take(N)` truncation and no `+N` continuation row.
//!
//! 🎯️ Frame rows are the tree's pick targets: they carry a `granularity` and no binding of their
//! own, keyed by the BARE frame id, so the tree root's single `interactionSelect` (stamped by
//! [`PanelTreeBuilder::interaction_domain`]) serves every one of them at zero argument-arena cost.
//! Page rows (`setActivePage`) and link rows (a multi-target select over every referencing frame)
//! keep their own app actions.

use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::blueprint::config::LayoutWindowConfig;
use crate::terminology::{card_name, LayoutLabels};
use semio_plugin::{Buildable, HasBase};
use semio_ui_contract as ui;
use semio_s_artifact_layout_layout_model::groups::holds_frame;
use semio_s_artifact_layout_layout_model::{FrameGroup, Page};
use semio_s_artifact_layout_layout_editor_commands::{cards, layout_action, ui_value_map, ui_value_text, LAYOUT_GRANULARITY_ELEMENT, LAYOUT_INTERACTION_ELEMENTS, LAYOUT_PLAY_APP_ID};
use semio_s_artifact_layout_layout_engine::scene::thumbnails::{THUMBNAILS_PER_RENDER, page_thumbnail};
use semio_s_artifact_layout_layout_model::{Frame, LAYOUT_DOCUMENT_SCHEMA};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_plugin::tree_item_desc;
use semio_plugin::row_target;
use semio_plugin::RowTarget;
use semio_plugin::InteractionTarget;
use semio_ui_locale::Label;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::PluginAssemblyError;
use semio_plugin::TreeWindows;
use semio_plugin::UiFixedList;
use semio_plugin::UiText;
use semio_plugin::UiValue;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL;
use semio_plugin::INTERACTION_SELECT_ACTION_ID;

//#region 🔖️Constants
pub const LAYOUT_PLAY_BODY_ARTIFACT: &str = "layout.play.artifact";
pub const LAYOUT_DOCUMENT_ROOT: &str = "layout-document";
pub const LAYOUT_DOCUMENT_SECTIONS: [&str; 9] = [
    "layout-document.document",
    "layout-document.spreads",
    "layout-document.pages",
    "layout-document.frames",
    "layout-document.parentPages",
    "layout-document.layers",
    "layout-document.stories",
    "layout-document.links",
    "layout-document.styles",
];
/// 👥️ The section of the frame groups, shown while the document has one.
pub const LAYOUT_DOCUMENT_GROUPS: &str = "layout-document.groups";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_ARTIFACT_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL, "Dokument"),
        group: PanelGroup::Workbench,
        body_key: Some(LAYOUT_PLAY_BODY_ARTIFACT.into()),
        children: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️RowIds
fn frame_icon(frame: &Frame) -> &'static str {
    match frame {
        Frame::Text { .. } => "type",
        Frame::Image { .. } => "image",
        Frame::Card { card_kind, .. } => cards::entry(card_kind).map_or("square", |card| card.descriptor.icon),
        Frame::Rect { .. } => "square",
    }
}

fn frame_kind_word(frame: &Frame, labels: &LayoutLabels) -> String {
    match frame {
        Frame::Card { card_kind, .. } => card_name(card_kind, labels),
        _ => frame.kind_str().to_string(),
    }
}

fn page_row_id(page_id: &str) -> String {
    format!("layout-document.page.{page_id}")
}

fn layer_row_id(page_id: &str, layer_id: &str) -> String {
    format!("layout-document.layer.{page_id}.{layer_id}")
}

fn spread_row_id(spread_id: &str) -> String {
    format!("layout-document.spread.{spread_id}")
}

fn parent_page_row_id(parent_page_id: &str) -> String {
    format!("layout-document.parentPage.{parent_page_id}")
}

fn story_row_id(story_id: &str) -> String {
    format!("layout-document.story.{story_id}")
}

fn style_row_id(style_id: &str) -> String {
    format!("layout-document.style.{style_id}")
}
//#endregion 🔖️RowIds

//#region 🔖️Render
/// 🌳️ Layout's row shape (id/label/description/icon/optional-entity-target) over the SDK's
/// `tree_item_desc` — the icon assignment is the only bit the SDK helper doesn't cover. The target
/// names the ENTITY and only selects or navigates; it never mutates the artifact.
fn layout_tree_item(
    id: impl AsRef<str>,
    label: impl Into<Label>,
    description: Option<String>,
    icon_id: Option<String>,
    target: Option<RowTarget>,
    granularity: Option<&str>,
) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let label = label.into();
    let mut item = tree_item_desc(id, label.as_str(), description.clone())?;
    if let semio_plugin::Component::TreeItem(props) = &mut item.component {
        if props.description.is_none() {
            props.description = match description {
                Some(value) => Some(UiText::try_from_string(value).map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "layout row description admission failed"))?),
                None => None,
            };
        }
        props.target = target;
        props.icon = match icon_id {
            Some(value) => Some(UiText::try_from_string(value).map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "layout row icon admission failed"))?),
            None => None,
        };
        props.granularity = match granularity {
            Some(value) => Some(UiText::try_from_str(value).ok_or_else(|| PluginAssemblyError::new("ui.fixed-capacity", "layout row granularity admission failed"))?),
            None => None,
        };
    }
    Ok(item)
}

/// 👥️ One group row: its page, its group, its number on the page and how deep it is nested.
struct GroupRow<'a> {
    page: &'a Page,
    group: &'a FrameGroup,
    number: usize,
    depth: usize,
}

/// 🌿️ The groups of a page, each enclosing group before the groups in it.
fn group_rows(page: &Page) -> Vec<GroupRow<'_>> {
    let mut rows = Vec::new();
    let mut open: Vec<(&str, usize)> = page.groups.iter().rev().filter(|group| group.parent_id.is_none()).map(|group| (group.id.as_str(), 0)).collect();
    while let Some((id, depth)) = open.pop() {
        let Some(at) = page.groups.iter().position(|group| group.id == id) else { continue };
        rows.push(GroupRow { page, group: &page.groups[at], number: at + 1, depth });
        open.extend(page.groups.iter().rev().filter(|group| group.parent_id.as_deref() == Some(id)).map(|group| (group.id.as_str(), depth + 1)));
    }
    rows
}

/// ✏️ One group: it selects its frames, and its `commit` binding is the tree's inline rename.
fn group_item(row: &GroupRow<'_>, labels: &LayoutLabels) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let failed = |stage: &'static str| PluginAssemblyError::new("ui.fixed-capacity", stage);
    let text = |value: &str| UiText::try_from_str(value).ok_or_else(|| failed("layout group row text admission failed"));
    let shown = if row.group.name.is_empty() { format!("{} {}", labels.group_word.as_str(), row.number) } else { row.group.name.clone() };
    let members: Vec<String> = row.page.frames.iter().filter(|frame| holds_frame(&row.page.groups, &row.group.id, frame.id())).map(|frame| frame.id().to_string()).collect();
    let (action, args) = layout_action("renamePageGroup", Some(ui_value_map([("pageId", ui_value_text(&row.page.id)?), ("groupId", ui_value_text(&row.group.id)?), ("value", ui_value_text(&row.group.name)?)])?))?;
    let item = ui::tree_item(semio_s_artifact_layout_layout_editor_commands::ui_label(format!("{}{shown}", "· ".repeat(row.depth)))?)
        .try_id(&format!("layout-document.group.{}.{}", row.page.id, row.group.id))
        .map_err(|_| failed("layout group row id admission failed"))?
        .description(text(&format!("{} · {} {}", row.page.name, members.len(), labels.frames.as_str()))?)
        .icon(text("layers")?);
    let item = item.try_on_with(ui::Trigger::Commit, action, args.ok_or_else(|| failed("layout group rename admission failed"))?).map_err(|_| failed("layout group rename admission failed"))?;
    let mut node = item.try_build().map_err(|_| failed("layout group row admission failed"))?;
    let mut referenced: UiFixedList<String> = UiFixedList::default();
    let fits = members.into_iter().all(|id| referenced.try_push(id).is_ok());
    if fits {
        if let semio_plugin::Component::TreeItem(props) = &mut node.component {
            props.target = Some(row_target(LAYOUT_PLAY_APP_ID, Some(selection_args(referenced, "replace")?), Some(INTERACTION_SELECT_ACTION_ID))?);
        }
    }
    Ok(node)
}

/// 🎨️ One row of the merged style roster — paragraph and character styles are two document
/// collections that render as one windowed section, so they are flattened into one entry slice
/// before the window is taken.
struct StyleRow {
    id: String,
    name: String,
    description: String,
}

fn selection_args(ids: impl IntoIterator<Item = String>, merge: &str) -> semio_plugin::UiAssemblyResult<UiValue> {
    let mut targets: UiFixedList<InteractionTarget> = UiFixedList::default();
    for id in ids {
        targets.try_push(InteractionTarget { granularity: LAYOUT_GRANULARITY_ELEMENT.into(), id }).map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "layout selection target admission failed"))?;
    }
    let targets = serde_json::to_string(&targets).map_err(|error| PluginAssemblyError::new("ui.action-argument", error.to_string()))?;
    ui_value_map([("domainId", ui_value_text(LAYOUT_INTERACTION_ELEMENTS)?), ("targets", ui_value_text(targets)?), ("merge", ui_value_text(merge)?), ("method", ui_value_text("pick")?)])
}

/// 🕹️ Used to build a `layout_tree_item` that additionally dispatched `setHover`/clear-hover on
/// hover/unhover — deleted along with the framework-owned "elements" domain's presence stamping,
/// which now highlights any `.interaction_domain(LAYOUT_INTERACTION_ELEMENTS)?` row on hover
/// automatically (matching hover-source id against the row's own `id`), no per-row wiring needed
/// (ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM).
///
/// 🕹️ `_config` is unused now — page/frame selection moved into the framework-owned "elements"
/// interaction domain; `.interaction_domain(LAYOUT_INTERACTION_ELEMENTS)?` below has the framework's
/// renderer translate row hover into `interactionHover` and stamp presence from `InteractionState`,
/// replacing the deleted `.selected()?`/`.highlighted()?`/`.selection_change()` calls.
pub fn render(doc: &LayoutSnapshot, _config: &LayoutWindowConfig, labels: &LayoutLabels, windows: &TreeWindows<'_>) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let frames: Vec<_> = doc.pages.iter().flat_map(|page| page.frames.iter().map(move |frame| (page, frame))).collect();
    let layers: Vec<_> = doc.pages.iter().flat_map(|page| page.layers.iter().map(move |layer| (page, layer))).collect();
    let styles: Vec<StyleRow> = doc
        .paragraph_styles
        .iter()
        .map(|style| StyleRow { id: style.id.clone(), name: style.name.clone(), description: format!("{} · {}pt", style.font_family, style.font_size as i64) })
        .chain(doc.character_styles.iter().map(|style| {
            let font_family = style.font_family.as_deref().unwrap_or("—");
            StyleRow {
                id: style.id.clone(),
                name: style.name.clone().unwrap_or_else(|| style.id.clone()),
                description: match style.font_size {
                    Some(size) => format!("{font_family} · {}pt", size as i64),
                    None => font_family.to_string(),
                },
            }
        }))
        .collect();

    let mut budget = THUMBNAILS_PER_RENDER;

    let mut tree = PanelTreeBuilder::new(LAYOUT_DOCUMENT_ROOT)?
        .window_section(windows, LAYOUT_DOCUMENT_SECTIONS[0], Some(semio_s_artifact_layout_layout_editor_commands::ui_label(labels.artifact.as_str())?), true, std::slice::from_ref(doc), |document| {
            layout_tree_item("layout-document.document.root", Label::data(document.name.clone()), Some(LAYOUT_DOCUMENT_SCHEMA.into()), Some("file-text".into()), None, None)
        })?
        .window_section(windows, LAYOUT_DOCUMENT_SECTIONS[1], Some(semio_s_artifact_layout_layout_editor_commands::ui_label(labels.spreads.as_str())?), false, &doc.spreads, |spread| {
            layout_tree_item(spread_row_id(&spread.id), Label::data(spread.name.clone()), Some(spread.page_ids.join(", ")), Some("layout".into()), None, None)
        })?
        .window_section(windows, LAYOUT_DOCUMENT_SECTIONS[2], Some(semio_s_artifact_layout_layout_editor_commands::ui_label(labels.pages.as_str())?), true, &doc.pages, |page| {
            let target = row_target(LAYOUT_PLAY_APP_ID, Some(ui_value_map([("pageId", ui_value_text(&page.id)?)])?), Some("setActivePage"))?;
            layout_tree_item(
                page_row_id(&page.id),
                Label::data(page.name.clone()),
                page.parent_page_id.as_ref().map(|parent_id| format!("{}: {parent_id}", labels.parent.as_str())),
                page_thumbnail(doc, page, &mut budget).or_else(|| Some("file".into())),
                Some(target),
                None,
            )
        })?
        .window_section_or_placeholder(
            windows,
            LAYOUT_DOCUMENT_SECTIONS[3],
            Some(semio_s_artifact_layout_layout_editor_commands::ui_label(labels.frames.as_str())?),
            true,
            &frames,
            |(page, frame)| layout_tree_item(frame.id(), Label::data(frame.id()), Some(format!("{} · {}", page.name, frame_kind_word(frame, labels))), Some(frame_icon(frame).into()), None, Some(LAYOUT_GRANULARITY_ELEMENT)),
            semio_s_artifact_layout_layout_editor_commands::ui_label(labels.drop_here.as_str())?,
        )?;
    let groups: Vec<GroupRow<'_>> = doc.pages.iter().flat_map(group_rows).collect();
    if !groups.is_empty() {
        tree = tree.window_section(windows, LAYOUT_DOCUMENT_GROUPS, Some(semio_s_artifact_layout_layout_editor_commands::ui_label(labels.groups.as_str())?), true, &groups, |row| group_item(row, labels))?;
    }
    tree
        .window_section(windows, LAYOUT_DOCUMENT_SECTIONS[4], Some(semio_s_artifact_layout_layout_editor_commands::ui_label(labels.parent_pages.as_str())?), false, &doc.parent_pages, |parent| {
            layout_tree_item(parent_page_row_id(&parent.id), Label::data(parent.name.clone()), Some(format!("{}×{}", parent.width as i64, parent.height as i64)), Some("copy".into()), None, None)
        })?
        .window_section(windows, LAYOUT_DOCUMENT_SECTIONS[5], Some(semio_s_artifact_layout_layout_editor_commands::ui_label(labels.layers.as_str())?), false, &layers, |(page, layer)| {
            layout_tree_item(
                layer_row_id(&page.id, &layer.id),
                Label::data(format!("{} · {}", page.name, layer.name)),
                Some(format!("{} {}", layer.object_ids.len(), labels.objects.as_str())),
                Some("layers".into()),
                None,
                None,
            )
        })?
        .window_section(windows, LAYOUT_DOCUMENT_SECTIONS[6], Some(semio_s_artifact_layout_layout_editor_commands::ui_label(labels.stories.as_str())?), false, &doc.stories, |story| {
            layout_tree_item(story_row_id(&story.id), Label::data(story.id.clone()), Some(format!("{} {}", story.content.chars().count(), labels.chars.as_str())), Some("file-text".into()), None, None)
        })?
        .window_indexed_section(windows, LAYOUT_DOCUMENT_SECTIONS[7], Some(semio_s_artifact_layout_layout_editor_commands::ui_label(labels.links.as_str())?), false, doc.links.len(), |position| {
            let link = &doc.links[position];
            let mut referencing_ids: UiFixedList<String> = UiFixedList::default();
            for frame in doc.pages.iter().flat_map(|page| page.frames.iter()) {
                if let Some(link_id) = frame.link_id() {
                    if link_id == link.id {
                        referencing_ids.try_push(frame.id().to_string()).map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "layout link reference admission failed"))?;
                    }
                }
            }
            let target = if referencing_ids.is_empty() { None } else { Some(row_target(LAYOUT_PLAY_APP_ID, Some(selection_args(referencing_ids, "replace")?), Some(INTERACTION_SELECT_ACTION_ID))?) };
            let title = if link.artifact_kind.is_empty() { link.path.clone() } else { format!("{} {}", link.artifact_kind, link.artifact_ref) };
            let key = crate::link_presentation_key("layout-document", &link.id, position)?;
            let title = UiText::clipped(&title);
            let state = UiText::clipped(link.state.as_deref().unwrap_or("ok"));
            layout_tree_item(key.as_str(), Label::data(title.as_str()), Some(state.as_str().into()), Some("link".into()), target, None)
        })?
        .window_section(windows, LAYOUT_DOCUMENT_SECTIONS[8], Some(semio_s_artifact_layout_layout_editor_commands::ui_label(labels.styles.as_str())?), false, &styles, |style| {
            layout_tree_item(style_row_id(&style.id), Label::data(style.name.clone()), Some(style.description.clone()), Some("type".into()), None, None)
        })?
        .interaction_domain(LAYOUT_PLAY_APP_ID, LAYOUT_INTERACTION_ELEMENTS)?
        .build()
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
