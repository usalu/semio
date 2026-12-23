//! 🛍️ Layout play app panel — the catalogue: draggable page/frame-kind creation items.
//!
//! 🪟️ The roster is a windowed section like every other container: it stamps its FULL extent and
//! materialises only the host's slice (`ViewModel::tree_windows`), never a `+N` row — the same law
//! whether the roster stays a compile-time array or becomes document-derived.
//!
//! 🕹️ Deliberately UNBOUND to an interaction domain: a catalogue row is not a pick, it is its own
//! `addPage`/`addFrame` command, so the rows keep their action, their drag payload and their
//! catalogue-namespaced keys, and stamp no `granularity`.

use crate::terminology::{card_text, frame_word};
use crate::terminology::LayoutLabels;
use semio_s_artifact_layout_layout_editor_commands::{cards, layout_action, native_artifact_kind, ui_label, ui_value_map, ui_value_text};
use semio_s_artifact_layout_layout_editor_commands::canvas_drop::FILE_DROP_KIND;
use semio_s_artifact_layout_layout_engine::scene::thumbnails::{THUMBNAILS_PER_RENDER, card_thumbnail, kind_thumbnail};
use semio_plugin::{tree_item_desc, tree_item_with_action};
use semio_s_artifact_layout_layout_model::ImageLink;
use semio_ui_locale::Label;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::PluginAssemblyError;
use semio_plugin::TreeWindows;
use semio_plugin::UiFixedMap;
use semio_plugin::UiText;
use semio_plugin::FRAMEWORK_PANEL_TAB_CATALOGUE_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_CATALOGUE_LABEL;

//#region 🔖️Constants
pub const LAYOUT_PLAY_BODY_CATALOGUE: &str = "layout.play.catalogue";
pub const LAYOUT_CATALOGUE_ROOT: &str = "layout-catalogue";
pub const LAYOUT_CATALOGUE_KINDS_SECTION: &str = "layout-catalogue.kinds";
pub const LAYOUT_CATALOGUE_LINKS_SECTION: &str = "layout-catalogue.links";


const BUILTIN_ROWS: [(&str, &str); 3] = [("page", "file"), ("rect", "square"), ("text", "type")];
pub const LAYOUT_CATALOGUE_DRAG_MIME: &str = "application/x-semio-catalogue-item";
pub const LAYOUT_CATALOGUE_KIND_MIME_PREFIX: &str = "application/x-semio-catalogue-kind.";

/// 🛍️ The creation roster: the page and frame tools, then one row per registered card.
fn roster() -> Vec<(String, &'static str)> {
    BUILTIN_ROWS.iter().map(|(kind, icon)| ((*kind).to_string(), *icon)).chain(cards::entries().iter().map(|card| (cards::catalogue_id(card), card.descriptor.icon))).collect()
}

/// 🔎️ A kind a catalogue drag may name: a frame tool, a card, a plain file or a native artifact.
pub fn catalogue_kind(kind: &str) -> Option<String> {
    let known = ["page", "rect", "text", "image", FILE_DROP_KIND].contains(&kind) || cards::from_catalogue_id(kind).is_some() || native_artifact_kind(kind).is_some();
    known.then(|| kind.to_string())
}
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_CATALOGUE_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_CATALOGUE_LABEL, "Katalog"),
        group: PanelGroup::Workbench,
        body_key: Some(LAYOUT_PLAY_BODY_CATALOGUE.into()),
        children: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
fn catalogue_tree_item(kind: &str, page_id: &str, label: impl Into<Label>, description: Option<String>, icon: &str) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let action = if kind == "page" { layout_action("addPage", Some(ui_value_map([("afterPageId", ui_value_text(page_id)?)])?))? } else { layout_action("addFrame", Some(ui_value_map([("kind", ui_value_text(kind)?), ("pageId", ui_value_text(page_id)?)])?))? };
    let item = tree_item_with_action(format!("layout-catalogue.{kind}"), label.into().as_str(), Some(description.unwrap_or_else(|| kind.into())), action)?;
    let payload = UiText::try_from_string(serde_json::json!({ "kind": kind }).to_string())
        .map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "layout catalogue kind drag payload admission failed"))?;
    catalogue_item_presentation(item, kind, icon, Some(payload))
}

fn catalogue_item_presentation(mut item: semio_plugin::BuiltNode, kind: &str, icon: &str, payload: Option<UiText>) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let semio_plugin::Component::TreeItem(props) = &mut item.component else { return Ok(item); };
    props.icon = Some(UiText::try_from_str(icon).ok_or_else(|| PluginAssemblyError::new("ui.fixed-capacity", "layout catalogue icon admission failed"))?);
    let Some(payload) = payload else { return Ok(item); };
    let mut drag_data = UiFixedMap::default();
    drag_data
        .try_push(UiText::try_from_str(LAYOUT_CATALOGUE_DRAG_MIME).ok_or_else(|| PluginAssemblyError::new("ui.fixed-capacity", "layout catalogue drag mime admission failed"))?, payload)
        .map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "layout catalogue drag entry admission failed"))?;
    drag_data
        .try_push(
            UiText::try_from_string(format!("{LAYOUT_CATALOGUE_KIND_MIME_PREFIX}{kind}")).map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "layout catalogue kind mime admission failed"))?,
            UiText::try_from_str("").ok_or_else(|| PluginAssemblyError::new("ui.fixed-capacity", "layout catalogue empty drag value admission failed"))?,
        )
        .map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "layout catalogue kind drag entry admission failed"))?;
    props.draggable = Some(true);
    props.drag_data = Some(drag_data);
    Ok(item)
}

fn linked_catalogue_item(link: &ImageLink, document_id: Option<&str>, position: usize) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let label = [&link.path, &link.artifact_ref, &link.id].into_iter().find(|label| !label.is_empty()).map_or("", String::as_str);
    let label = UiText::clipped(label);
    let id = crate::link_presentation_key("layout-catalogue", &link.id, position)?;
    let item = tree_item_desc(id.as_str(), ui_label(label.as_str())?, None)?;
    let payload = document_id
        .filter(|document_id| !document_id.is_empty() && !link.id.is_empty() && document_id.len() <= id.capacity() && link.id.len() <= id.capacity())
        .map(|document_id| serde_json::json!({ "kind": "image", "sourceDocumentId": document_id, "sourceLinkId": link.id }).to_string())
        .and_then(|data| UiText::try_from_string(data).ok());
    catalogue_item_presentation(item, "image", "image", payload)
}

pub fn render(links: &[ImageLink], document_id: Option<&str>, page_id: &str, labels: &LayoutLabels, windows: &TreeWindows<'_>) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let roster = roster();
    let mut budget = THUMBNAILS_PER_RENDER;
    let mut panel = PanelTreeBuilder::new(LAYOUT_CATALOGUE_ROOT)?
        .window_section(windows, LAYOUT_CATALOGUE_KINDS_SECTION, Some(semio_s_artifact_layout_layout_editor_commands::ui_label(FRAMEWORK_PANEL_TAB_CATALOGUE_LABEL)?), true, &roster, |(kind, icon)| {
            let card = cards::from_catalogue_id(kind);
            let label: Label = match card {
                Some(card) => Label::data(card_text(card.descriptor.label, labels)),
                None if kind == "page" => labels.catalogue_page.into(),
                None => Label::data(frame_word(kind, labels)),
            };
            let picture = match card {
                Some(card) => card_thumbnail(card.descriptor, &mut budget),
                None => kind_thumbnail(kind, &mut budget),
            };
            catalogue_tree_item(kind, page_id, label, card.map(|card| card_text(card.descriptor.description, labels).to_string()), picture.as_deref().unwrap_or(icon))
        })?;
    let linked_assets: Vec<_> = links.iter().enumerate().filter(|(_, link)| !link.artifact_ref.is_empty() || link.proxy_data_url.as_ref().is_some_and(|proxy| !proxy.is_empty())).collect();
    if !linked_assets.is_empty() {
        panel = panel.window_section(windows, LAYOUT_CATALOGUE_LINKS_SECTION, Some(semio_s_artifact_layout_layout_editor_commands::ui_label(labels.catalogue_linked_assets.as_str())?), true, &linked_assets, |(position, link)| {
            linked_catalogue_item(link, document_id, *position)
        })?;
    }
    panel.build()
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
