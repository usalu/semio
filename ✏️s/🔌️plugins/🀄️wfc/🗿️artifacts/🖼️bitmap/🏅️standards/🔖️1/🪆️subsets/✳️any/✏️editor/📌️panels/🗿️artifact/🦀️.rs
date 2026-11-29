//! 📄️ WFC bitmap artifact panel — the artifact tree: the palette colours and the pinned output pixels.

use crate::schema::snapshot::{BitmapColor, BitmapPinnedPixel};
use crate::BitmapSnapshot;
use crate::protocol::{DomainTopology, InteractionTopology};
use semio_plugin::TopologyNode;
use semio_plugin::GranularityDefinition;
use semio_plugin::HierarchyProvider;
use semio_plugin::HoverSpec;
use semio_plugin::InteractionDefinition;
use semio_plugin::MergeMode;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::PluginAssemblyError;
use semio_plugin::SelectionMethod;
use semio_plugin::SelectionMode;
use semio_plugin::SelectionSpec;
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
pub const WFC_BITMAP_INTERACTION_ARTIFACT: &str = "artifact";
pub const WFC_BITMAP_GRANULARITY_COLOR: &str = "color";
pub const WFC_BITMAP_GRANULARITY_PIN: &str = "pin";
pub const WFC_BITMAP_TREE_NAMESPACE: &str = "wfc-bitmap-artifact";
pub const WFC_BITMAP_TREE_COLORS: &str = "wfc-bitmap-artifact.colors";
pub const WFC_BITMAP_TREE_PINS: &str = "wfc-bitmap-artifact.pins";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_ARTIFACT_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL, "Artefakt"),
        group: PanelGroup::Workbench,
        body_key: Some(WFC_BITMAP_BODY_ARTIFACT.into()),
        children: Vec::new(),
    }
}

/// 🕹️ The one domain this tree picks through: palette colours and pinned pixels, flat and non-transitive.
pub fn interaction() -> InteractionDefinition {
    InteractionDefinition {
        id: WFC_BITMAP_INTERACTION_ARTIFACT.into(),
        label: LocalizedLabel::native("Artifact", "Artefakt"),
        granularities: vec![
            GranularityDefinition { id: WFC_BITMAP_GRANULARITY_COLOR.into(), label: LocalizedLabel::native("Colour", "Farbe"), icon_id: "palette".into() },
            GranularityDefinition { id: WFC_BITMAP_GRANULARITY_PIN.into(), label: LocalizedLabel::native("Pin", "Anheftung"), icon_id: "pin".into() },
        ],
        hierarchy: HierarchyProvider::Flat,
        hover: HoverSpec::default(),
        selection: SelectionSpec { modes: vec![SelectionMode::Single, SelectionMode::Multiple], methods: vec![SelectionMethod::Pick], merges: vec![MergeMode::Replace], transitive: false, broadcast: false },
    }
}
//#endregion 🔖️Definition

//#region 🔖️Targets
pub fn color_target_id(index: usize) -> String {
    format!("color:{index}")
}

pub fn pin_target_id(pin: &BitmapPinnedPixel) -> String {
    format!("pin:{}:{}", pin.x, pin.y)
}

/// 🧭️ The addressable ids of the `artifact` domain, in tree order — the framework validates every selection write against them.
pub fn interaction_topology(snapshot: &BitmapSnapshot) -> InteractionTopology {
    let colors = (0..snapshot.input.palette.len()).map(|index| TopologyNode { id: color_target_id(index), granularity: WFC_BITMAP_GRANULARITY_COLOR.into(), parent: None });
    let pins = snapshot.pinned.iter().map(|pin| TopologyNode { id: pin_target_id(pin), granularity: WFC_BITMAP_GRANULARITY_PIN.into(), parent: None });
    InteractionTopology { domains: [(WFC_BITMAP_INTERACTION_ARTIFACT.to_string(), DomainTopology { ordered: colors.chain(pins).collect() })].into_iter().collect() }
}
//#endregion 🔖️Targets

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
    UiText::try_from_str(value).ok_or_else(|| PluginAssemblyError::new("ui.fixed-capacity", "wfc bitmap artifact tree text admission failed"))
}

fn pick_item(id: String, label: String, description: String, icon: &str, granularity: &str) -> UiAssemblyResult<semio_plugin::BuiltNode> {
    let mut node = semio_plugin::tree_item_desc(id, ui_label(label)?, Some(description))?;
    if let semio_plugin::Component::TreeItem(props) = &mut node.component {
        props.icon = Some(ui_text(icon)?);
        props.granularity = Some(ui_text(granularity)?);
    }
    Ok(node)
}

/// 🪟️ Both sections are windowed — the palette and the pin list are unbounded — and carry only entity rows; the tree root carries the single `interactionSelect`.
pub fn render(snapshot: &BitmapSnapshot, view: &ViewModel) -> UiAssemblyResult<semio_plugin::BuiltNode> {
    let locale = view.locale;
    let windows = TreeWindows::for_body(view, WFC_BITMAP_BODY_ARTIFACT);
    let colors: Vec<(usize, &BitmapColor)> = snapshot.input.palette.iter().enumerate().collect();
    PanelTreeBuilder::new(WFC_BITMAP_TREE_NAMESPACE)?
        .window_section_or_placeholder(
            &windows,
            WFC_BITMAP_TREE_COLORS,
            Some(ui_label(text(locale, "Palette", "Palette"))?),
            true,
            &colors,
            |(index, color)| pick_item(color_target_id(*index), format!("{} {index}", text(locale, "Colour", "Farbe")), format!("rgba({}, {}, {}, {})", color.r, color.g, color.b, color.a), "palette", WFC_BITMAP_GRANULARITY_COLOR),
            ui_label(text(locale, "No palette colours yet.", "Noch keine Palettenfarben."))?,
        )?
        .window_section(
            &windows,
            WFC_BITMAP_TREE_PINS,
            Some(ui_label(text(locale, "Pinned Pixels", "Angeheftete Pixel"))?),
            true,
            &snapshot.pinned,
            |pin| pick_item(pin_target_id(pin), format!("({}, {})", pin.x, pin.y), format!("{} {}", text(locale, "Colour", "Farbe"), pin.color), "pin", WFC_BITMAP_GRANULARITY_PIN),
        )?
        .interaction_domain(WFC_BITMAP_CONTROLLER_ID, WFC_BITMAP_INTERACTION_ARTIFACT)?
        .build()
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
