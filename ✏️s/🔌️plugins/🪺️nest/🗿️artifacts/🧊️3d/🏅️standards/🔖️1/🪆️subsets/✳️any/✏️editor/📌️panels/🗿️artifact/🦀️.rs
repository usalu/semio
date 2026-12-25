//! 🗿️ The artifact panel: the tree of parts, containers, placed and waiting copies, and the one selection domain they share.

use crate::scene::{key_id, unplaced, STAGE_SHOWN};
use crate::Nest3dSnapshot;
use protocol::{DomainTopology, InteractionTopology};
use semio_plugin::{GranularityDefinition, HierarchyProvider, HoverSpec, InteractionDefinition, MergeMode, PanelGroup, PanelTabDefinition, PanelTabKind, PanelTreeBuilder, PluginAssemblyError, SelectionMethod, SelectionMode, SelectionSpec, TopologyNode, TreeWindows, UiAssemblyResult, UiText, ViewModel, FRAMEWORK_PANEL_TAB_ARTIFACT_ID, FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL};
use semio_ui_contract::Label;
use semio_ui_locale::LocalizedLabel;

/// 🧾️ The body key.
pub const BODY: &str = "nest.nest3d.artifact";
/// 🎛️ The editor's controller id.
pub const CONTROLLER_ID: &str = "s.nest.nest3d@1/*#editor";
/// 🕹️ The one selection domain: placed copies are `partId#copy`, parts `part:id`, containers `container:id`.
pub const DOMAIN: &str = "nest3d";
/// 🎯️ The granularities of the domain: `(id, English, German, icon)`.
pub const GRANULARITIES: [(&str, &str, &str, &str); 3] = [("instance", "Placed copy", "Platziertes Stück", "box"), ("part", "Part", "Teil", "puzzle"), ("container", "Container", "Behälter", "box")];
const NAMESPACE: &str = "nest-nest3d-artifact";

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
    } else if id.starts_with("container:") {
        "container"
    } else {
        "instance"
    }
}

/// 🧭️ Every selectable id in tree order.
pub fn interaction_topology(document: &Nest3dSnapshot) -> InteractionTopology {
    let node = |id: String| TopologyNode { granularity: granularity(&id).into(), id, parent: None };
    let ordered = document.parts.iter().map(|part| node(format!("part:{}", part.id)))
        .chain(document.containers.iter().map(|container| node(format!("container:{}", container.id))))
        .chain(document.placements.iter().map(|row| node(key_id(&row.placement_key()))))
        .chain(unplaced(document, STAGE_SHOWN).iter().map(|key| node(key_id(key))))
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
        let admit = |value: &str| UiText::try_from_str(value).ok_or_else(|| PluginAssemblyError::new("ui.fixed-capacity", "nest3d artifact tree text admission failed"));
        props.icon = Some(admit(icon)?);
        props.granularity = Some(admit(granularity)?);
    }
    Ok(node)
}

/// 🖼️ Windowed sections, so any number of parts and copies stays responsive.
pub fn render(document: &Nest3dSnapshot, view: &ViewModel) -> UiAssemblyResult<semio_plugin::BuiltNode> {
    let locale = view.locale;
    let say = |en: &'static str, de: &'static str| semio_plugin::surface_name(locale, en, de);
    let windows = TreeWindows::for_body(view, BODY);
    let waiting = unplaced(document, STAGE_SHOWN);
    PanelTreeBuilder::new(NAMESPACE)?
        .window_section_or_placeholder(&windows, "nest-nest3d-artifact.parts", Some(label(say("Parts", "Teile"))?), true, &document.parts, |part| item(format!("part:{}", part.id), part.label.clone().unwrap_or_else(|| part.id.clone()), format!("{} ×", part.quantity), "puzzle"), label(say("No parts yet.", "Noch keine Teile."))?)?
        .window_section_or_placeholder(&windows, "nest-nest3d-artifact.containers", Some(label(say("Containers", "Behälter"))?), true, &document.containers, |container| item(format!("container:{}", container.id), container.label.clone().unwrap_or_else(|| container.id.clone()), format!("{} ×", container.quantity), "box"), label(say("No containers yet.", "Noch keine Behälter."))?)?
        .window_section(&windows, "nest-nest3d-artifact.placements", Some(label(say("Placed copies", "Platzierte Stücke"))?), true, &document.placements, |row| item(key_id(&row.placement_key()), key_id(&row.placement_key()), format!("{} #{}{}", row.container_id, row.container_copy + 1, if row.pinned { say(" · pinned [P]", " · fixiert [P]") } else { "" }), if row.pinned { "pin" } else { "box" }))?
        .window_section(&windows, "nest-nest3d-artifact.waiting", Some(label(say("Waiting copies", "Wartende Stücke"))?), false, &waiting, |key| item(key_id(key), key_id(key), say("not placed", "nicht platziert").to_string(), "puzzle"))?
        .interaction_domain(CONTROLLER_ID, DOMAIN)?
        .build()
}
