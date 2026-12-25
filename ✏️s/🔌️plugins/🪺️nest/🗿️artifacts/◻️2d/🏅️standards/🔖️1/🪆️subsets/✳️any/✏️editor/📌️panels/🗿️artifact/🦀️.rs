//! 🗿️ The artifact panel: the tree of parts, stock and placed copies, and the one selection domain they share.

use crate::Nest2dSnapshot;
use protocol::{DomainTopology, InteractionTopology};
use semio_plugin::{GranularityDefinition, HierarchyProvider, HoverSpec, InteractionDefinition, MergeMode, PanelGroup, PanelTabDefinition, PanelTabKind, PanelTreeBuilder, PluginAssemblyError, SelectionMethod, SelectionMode, SelectionSpec, TopologyNode, TreeWindows, UiAssemblyResult, UiText, ViewModel, FRAMEWORK_PANEL_TAB_ARTIFACT_ID, FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL};
use semio_ui_contract::Label;
use semio_ui_locale::LocalizedLabel;

/// 🧾️ The body key.
pub const BODY: &str = "nest.nest2d.artifact";
/// 🎛️ The editor's controller id.
pub const CONTROLLER_ID: &str = "s.nest.nest2d@1/*#editor";
/// 🕹️ The one selection domain: placed copies are `partId#copy`, parts `part:id`, stock `stock:id`.
pub const DOMAIN: &str = "nest2d";
/// 🎯️ The granularities of the domain: `(id, English, German, icon)`.
pub const GRANULARITIES: [(&str, &str, &str, &str); 3] = [("instance", "Placed copy", "Platziertes Stück", "box"), ("part", "Part", "Teil", "puzzle"), ("stock", "Stock", "Material", "square")];
const NAMESPACE: &str = "nest-nest2d-artifact";

/// 🧱️ The panel tab.
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition { kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_ARTIFACT_ID.into()), label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL, "Dokument"), group: PanelGroup::Workbench, body_key: Some(BODY.into()), children: Vec::new() }
}

/// 🕹️ Flat, multi-select, shared by the canvas, the tables and the tree.
pub fn interaction() -> InteractionDefinition {
    InteractionDefinition {
        id: DOMAIN.into(),
        label: LocalizedLabel::native("Nesting", "Verschachtelung"),
        granularities: GRANULARITIES.iter().map(|(id, en, de, icon)| GranularityDefinition { id: (*id).into(), label: LocalizedLabel::native(en, de), icon_id: (*icon).into() }).collect(),
        hierarchy: HierarchyProvider::Flat,
        hover: HoverSpec::default(),
        selection: SelectionSpec { modes: vec![SelectionMode::Multiple, SelectionMode::Single], methods: vec![SelectionMethod::Pick], merges: vec![MergeMode::Replace, MergeMode::Additive, MergeMode::Subtractive, MergeMode::Invertive], transitive: false, broadcast: false },
    }
}

/// 🎯️ The granularity of one selection id.
pub fn granularity(id: &str) -> &'static str {
    if id.starts_with("part:") {
        "part"
    } else if id.starts_with("stock:") {
        "stock"
    } else {
        "instance"
    }
}

/// 🧭️ Every selectable id in tree order.
pub fn interaction_topology(document: &Nest2dSnapshot) -> InteractionTopology {
    let node = |id: String| TopologyNode { granularity: granularity(&id).into(), id, parent: None };
    let ordered = document.parts.iter().map(|part| node(format!("part:{}", part.id)))
        .chain(document.stock.iter().map(|stock| node(format!("stock:{}", stock.id))))
        .chain(document.placements.iter().map(|placement| node(placement.key().to_string())))
        .collect();
    InteractionTopology { domains: [(DOMAIN.to_string(), DomainTopology { ordered })].into_iter().collect() }
}

fn label(value: impl AsRef<str>) -> UiAssemblyResult<Label> {
    Label::try_from(value.as_ref().to_string()).map_err(|error| PluginAssemblyError::new("ui.document", error))
}

fn item(id: String, name: String, description: String, icon: &str) -> UiAssemblyResult<semio_plugin::BuiltNode> {
    let granularity = granularity(&id);
    let mut node = semio_plugin::tree_item_desc(id, label(name)?, Some(description))?;
    if let semio_plugin::Component::TreeItem(props) = &mut node.component {
        let admit = |value: &str| UiText::try_from_str(value).ok_or_else(|| PluginAssemblyError::new("ui.fixed-capacity", "nest2d artifact tree text admission failed"));
        props.icon = Some(admit(icon)?);
        props.granularity = Some(admit(granularity)?);
    }
    Ok(node)
}

/// 🖼️ Windowed sections, so any number of parts and copies stays responsive.
pub fn render(document: &Nest2dSnapshot, view: &ViewModel) -> UiAssemblyResult<semio_plugin::BuiltNode> {
    let locale = view.locale;
    let say = |en: &'static str, de: &'static str| semio_plugin::surface_name(locale, en, de);
    let windows = TreeWindows::for_body(view, BODY);
    PanelTreeBuilder::new(NAMESPACE)?
        .window_section_or_placeholder(&windows, "nest-nest2d-artifact.parts", Some(label(say("Parts", "Teile"))?), true, &document.parts, |part| item(format!("part:{}", part.id), part.label.clone().unwrap_or_else(|| part.id.clone()), format!("{} ×", part.quantity), "puzzle"), label(say("No parts yet.", "Noch keine Teile."))?)?
        .window_section_or_placeholder(&windows, "nest-nest2d-artifact.stock", Some(label(say("Stock", "Material"))?), true, &document.stock, |stock| item(format!("stock:{}", stock.id), stock.label.clone().filter(|label| !label.is_empty()).unwrap_or_else(|| stock.id.clone()), format!("{} ×", stock.quantity), "square"), label(say("No stock yet.", "Noch kein Material."))?)?
        .window_section(&windows, "nest-nest2d-artifact.placements", Some(label(say("Placed copies", "Platzierte Stücke"))?), true, &document.placements, |placement| item(placement.key().to_string(), placement.key().to_string(), format!("{} #{}{}", placement.stock_id, placement.stock_copy + 1, if placement.pinned { say(" · pinned", " · fixiert") } else { "" }), if placement.pinned { "pin" } else { "box" }))?
        .interaction_domain(CONTROLLER_ID, DOMAIN)?
        .build()
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
