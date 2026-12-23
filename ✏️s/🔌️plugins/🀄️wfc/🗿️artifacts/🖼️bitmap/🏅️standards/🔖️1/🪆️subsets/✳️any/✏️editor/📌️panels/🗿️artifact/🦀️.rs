//! 📄️ WFC bitmap artifact panel — the artifact tree: the palette colours, the pinned and the restricted output pixels,
//! all addressed in the shared `cell` selection domain.

use crate::editor::bitmap::interaction;
use crate::schema::snapshot::BitmapColor;
use crate::BitmapSnapshot;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::PluginAssemblyError;
use semio_plugin::TreeWindows;
use semio_plugin::UiAssemblyResult;
use semio_plugin::UiText;
use semio_plugin::ViewModel;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL;
use semio_ui_contract::Label;
use semio_ui_locale::Locale;
use semio_ui_locale::LocalizedLabel;

//#region 🔖️Constants
pub const WFC_BITMAP_BODY_ARTIFACT: &str = "wfc.bitmap.artifact";
pub const WFC_BITMAP_CONTROLLER_ID: &str = "s.wfc.bitmap@1/*#editor";
pub const WFC_BITMAP_TREE_NAMESPACE: &str = "wfc-bitmap-artifact";
pub const WFC_BITMAP_TREE_COLORS: &str = "wfc-bitmap-artifact.colors";
pub const WFC_BITMAP_TREE_PINS: &str = "wfc-bitmap-artifact.pins";
pub const WFC_BITMAP_TREE_RESTRICTIONS: &str = "wfc-bitmap-artifact.restrictions";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_ARTIFACT_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL, "Dokument"),
        group: PanelGroup::Workbench,
        body_key: Some(WFC_BITMAP_BODY_ARTIFACT.into()),
        children: Vec::new(),
    }
}

//#endregion 🔖️Definition

//#region 🔖️Render
fn text(locale: Locale, en: &'static str, de: &'static str) -> &'static str {
    match locale {
        Locale::En => en,
        Locale::De => de,
    }
}

fn ui_label(value: impl AsRef<str>) -> UiAssemblyResult<Label> {
    Label::try_from(value.as_ref().to_string()).map_err(|error| PluginAssemblyError::new("ui.document", error))
}

fn ui_text(value: &str) -> UiAssemblyResult<UiText> {
    UiText::try_from_str(value).ok_or_else(|| PluginAssemblyError::new("ui.fixed-capacity", "wfc bitmap artifact tree text admission failed / Der Text des Bitmap-Artefaktbaums wurde nicht angenommen"))
}

fn pick_item(id: String, label: String, description: String, icon: &str, granularity: &str) -> UiAssemblyResult<semio_plugin::BuiltNode> {
    let mut node = semio_plugin::tree_item_desc(id, ui_label(label)?, Some(description))?;
    if let semio_plugin::Component::TreeItem(props) = &mut node.component {
        props.icon = Some(ui_text(icon)?);
        props.granularity = Some(ui_text(granularity)?);
    }
    Ok(node)
}

/// 🪟️ All sections are windowed — the palette and the pixel lists are unbounded — and carry only entity rows; the tree root carries the single `interactionSelect`.
pub fn render(snapshot: &BitmapSnapshot, view: &ViewModel) -> UiAssemblyResult<semio_plugin::BuiltNode> {
    let locale = view.locale;
    let windows = TreeWindows::for_body(view, WFC_BITMAP_BODY_ARTIFACT);
    let colors: Vec<(usize, &BitmapColor)> = snapshot.input.palette.iter().enumerate().collect();
    let mut restricted: Vec<(u32, u32, Vec<String>)> = Vec::new();
    for row in &snapshot.restricted {
        if snapshot.pinned.iter().any(|pin| pin.x == row.x && pin.y == row.y) {
            continue;
        }
        match restricted.last_mut().filter(|last| (last.0, last.1) == (row.x, row.y)) {
            Some(last) => last.2.push(row.color.to_string()),
            None => restricted.push((row.x, row.y, vec![row.color.to_string()])),
        }
    }
    PanelTreeBuilder::new(WFC_BITMAP_TREE_NAMESPACE)?
        .window_section_or_placeholder(
            &windows,
            WFC_BITMAP_TREE_COLORS,
            Some(ui_label(text(locale, "Palette", "Palette"))?),
            true,
            &colors,
            |(index, color)| pick_item(interaction::color_id(*index as u32), format!("{} {index}", text(locale, "Colour", "Farbe")), format!("rgba({}, {}, {}, {})", color.r, color.g, color.b, color.a), "palette", interaction::GRANULARITY_COLOR),
            ui_label(text(locale, "No palette colours yet.", "Noch keine Palettenfarben."))?,
        )?
        .window_section(
            &windows,
            WFC_BITMAP_TREE_PINS,
            Some(ui_label(text(locale, "Pinned Pixels", "Angeheftete Pixel"))?),
            true,
            &snapshot.pinned,
            |pin| pick_item(interaction::pixel_id(pin.x, pin.y), format!("({}, {})", pin.x, pin.y), format!("{} {}", text(locale, "Colour", "Farbe"), pin.color), "pin", interaction::GRANULARITY_PIXEL),
        )?
        .window_section(
            &windows,
            WFC_BITMAP_TREE_RESTRICTIONS,
            Some(ui_label(text(locale, "Restricted Pixels", "Eingeschränkte Pixel"))?),
            true,
            &restricted,
            |(x, y, allowed)| pick_item(interaction::pixel_id(*x, *y), format!("({x}, {y})"), format!("{} {}", text(locale, "Allowed colours", "Erlaubte Farben"), allowed.join(", ")), "filter", interaction::GRANULARITY_PIXEL),
        )?
        .interaction_domain(WFC_BITMAP_CONTROLLER_ID, interaction::DOMAIN)?
        .build()
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
