//! 🗿️ The artifact panel: the tree of parts, containers, placed and waiting copies, and the one selection domain they share.

use crate::scene::{key_id, obstacle_key, selection_granularity, unplaced_for};
use crate::Nest3dSnapshot;
use protocol::{DomainTopology, InteractionTopology};
use semio_plugin::{ActionFactory, GranularityDefinition, HierarchyProvider, HoverSpec, InteractionDefinition, MergeMode, PanelGroup, PanelTabDefinition, PanelTabKind, PanelTreeBuilder, PluginAssemblyError, SelectionMethod, SelectionMode, SelectionSpec, TopologyNode, TreeWindows, UiAssemblyResult, UiText, ViewModel, FRAMEWORK_PANEL_TAB_ARTIFACT_ID, FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL};
use semio_ui_contract::Label;
use semio_ui_locale::LocalizedLabel;

/// 🧾️ The body key.
pub const BODY: &str = "nest.nest3d.artifact";
/// 🎛️ The editor's controller id.
pub const CONTROLLER_ID: &str = "s.nest.nest3d@1/*#editor";
/// 🕹️ The one selection domain: placed copies are `partId#copy`, parts `part:id`, containers `container:id`.
pub const DOMAIN: &str = "nest3d";
/// 🎯️ The granularities of the domain: `(id, English, German, icon)`.
pub const GRANULARITIES: [(&str, &str, &str, &str); 5] = [("instance", "Part copy", "Teilstück", "box"), ("part", "Part", "Teil", "puzzle"), ("container", "Container", "Behälter", "box"), ("target-copy", "Target copy", "Zielkopie", "box"), ("obstacle", "Obstacle", "Hindernis", "box")];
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

/// 🧭️ Every selectable id in tree order.
pub fn interaction_topology(document: &Nest3dSnapshot) -> InteractionTopology { interaction_topology_with_reveal(document, "") }

/// 🎯️ Includes one validated requested target copy in the selection universe.
pub fn interaction_topology_with_reveal(document: &Nest3dSnapshot, reveal: &str) -> InteractionTopology {
    let node = |id: String| TopologyNode { granularity: selection_granularity(&id).into(), id, parent: None };
    let placed: std::collections::BTreeSet<_> = document.placements.iter().map(|row| row.placement_key()).collect();
    let ordered = document.parts.iter().map(|part| node(format!("part:{}", part.id)))
        .chain(document.containers.iter().map(|container| node(format!("container:{}", container.id))))
        .chain(crate::scene::parse_target_copy(reveal).filter(|(id, copy)| document.container(id).is_some_and(|container| *copy < container.quantity)).map(|_| node(reveal.to_string())))
        .chain(document.containers.iter().flat_map(|container| container.obstacles.iter().map(move |obstacle| node(obstacle_key(&container.id, &obstacle.id)))))
        .chain(document.placements.iter().map(|row| node(key_id(&row.placement_key()))))
        .chain(document.parts.iter().flat_map(|part| (0..part.quantity).map(move |copy| crate::schema::snapshot::PlacementKey { part_id: part.id.clone(), copy })).take(semio_s_plugin_nest_spatial::problem::INSTANCE_LIMIT as usize).filter(|key| !placed.contains(key)).map(|key| node(key_id(&key))))
        .collect();
    InteractionTopology { domains: [(DOMAIN.to_string(), DomainTopology { ordered })].into_iter().collect() }
}

fn label(value: impl AsRef<str>) -> UiAssemblyResult<Label> {
    Label::try_from(value.as_ref().to_string()).map_err(|error| PluginAssemblyError::new("ui.document", error))
}

fn item(id: String, name: String, description: String, icon: &str) -> UiAssemblyResult<semio_plugin::BuiltNode> {
    let granularity = selection_granularity(&id);
    let mut node = semio_plugin::tree_item_desc(id, label(name)?, Some(description))?;
    if let semio_plugin::Component::TreeItem(props) = &mut node.component {
        let admit = |value: &str| UiText::try_from_str(value).ok_or_else(|| PluginAssemblyError::new("ui.fixed-capacity", "nest3d artifact tree text admission failed"));
        props.icon = Some(admit(icon)?);
        props.granularity = Some(admit(granularity)?);
    }
    Ok(node)
}

/// 🖼️ Windowed sections, so any number of parts and copies stays responsive.
pub fn render(document: &Nest3dSnapshot, rows: &[crate::schema::snapshot::Placement3d], view: &ViewModel) -> UiAssemblyResult<semio_plugin::BuiltNode> {
    let locale = view.locale;
    let say = |en: &'static str, de: &'static str| semio_plugin::surface_name(locale, en, de);
    let windows = TreeWindows::for_body(view, BODY);
    let waiting = unplaced_for(document, rows, semio_s_plugin_nest_spatial::problem::INSTANCE_LIMIT as usize);
    let obstacles: Vec<_> = document.containers.iter().flat_map(|container| container.obstacles.iter().map(move |obstacle| (container, obstacle))).collect();
    let actions = semio_plugin::ui_node_list([
        semio_plugin::tree_item_with_action("nest-nest3d-artifact.add-part", label(say("Add part", "Teil hinzufügen"))?, None, ActionFactory::new(CONTROLLER_ID).action("add-part", None)?),
        semio_plugin::tree_item_with_action("nest-nest3d-artifact.add-container", label(say("Add container", "Behälter hinzufügen"))?, None, ActionFactory::new(CONTROLLER_ID).action("add-container", None)?),
    ].into_iter())?;
    PanelTreeBuilder::new(NAMESPACE)?
        .section("nest-nest3d-artifact.actions", Some(label(say("Add", "Hinzufügen"))?), true, actions)?
        .window_section_or_placeholder(&windows, "nest-nest3d-artifact.parts", Some(label(say("Parts", "Teile"))?), true, &document.parts, |part| item(format!("part:{}", part.id), part.label.clone().unwrap_or_else(|| part.id.clone()), format!("{} ×", part.quantity), "puzzle"), label(say("No parts yet.", "Noch keine Teile."))?)?
        .window_section_or_placeholder(&windows, "nest-nest3d-artifact.containers", Some(label(say("Containers", "Behälter"))?), true, &document.containers, |container| item(format!("container:{}", container.id), container.label.clone().unwrap_or_else(|| container.id.clone()), format!("{} ×", container.quantity), "box"), label(say("No containers yet.", "Noch keine Behälter."))?)?
        .window_section(&windows, "nest-nest3d-artifact.obstacles", Some(label(say("Obstacles", "Hindernisse"))?), true, &obstacles, |(container, obstacle)| item(obstacle_key(&container.id, &obstacle.id), obstacle.id.clone(), container.label.clone().unwrap_or_else(|| container.id.clone()), "box"))?
        .window_section(&windows, "nest-nest3d-artifact.placements", Some(label(say("Placed copies", "Platzierte Stücke"))?), true, rows, |row| item(key_id(&row.placement_key()), crate::scene::copy_label(&row.placement_key()), format!("{} #{}{}", row.container_id, row.container_copy + 1, if row.pinned { say(" · pinned [P]", " · fixiert [P]") } else { "" }), if row.pinned { "pin" } else { "box" }))?
        .window_section(&windows, "nest-nest3d-artifact.waiting", Some(label(say("Waiting copies", "Wartende Stücke"))?), false, &waiting, |key| item(key_id(key), crate::scene::copy_label(key), if document.is_waiting_reserved(key) { say("waiting · pinned", "wartend · fixiert").to_string() } else { say("not placed", "nicht platziert").to_string() }, if document.is_waiting_reserved(key) { "pin" } else { "puzzle" }))?
        .interaction_domain(CONTROLLER_ID, DOMAIN)?
        .build()
}

#[cfg(test)]
mod obstacle_tests {
    use super::*;

    #[test]
    fn obstacles_are_windowed_and_all_remain_selectable() {
        use crate::schema::snapshot::{Container3d, Obstacle};
        fn find<'a>(node: &'a semio_plugin::BuiltNode, key: &str) -> Option<&'a semio_plugin::BuiltNode> {
            if node.key.as_str() == key { Some(node) } else { node.children.iter().find_map(|child| find(child, key)) }
        }
        let _ui_arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/obstacle-editor.json")).unwrap();
        let window = &fixture["window"];
        let count = window["count"].as_u64().unwrap() as u32;
        let offset = window["offset"].as_u64().unwrap() as u32;
        let rows = window["rows"].as_u64().unwrap() as u32;
        let mut document = Nest3dSnapshot::default();
        document.containers.push(Container3d { id: "target".into(), obstacles: (0..count).map(|i| Obstacle { id: format!("obstacle-{i}"), x: 0.0, y: 0.0, z: 0.0, width: 1.0, depth: 1.0, height: 1.0 }).collect(), ..Default::default() });
        let section = "nest-nest3d-artifact.obstacles";
        let view = ViewModel { tree_windows: vec![semio_plugin::TreeWindowRequest { body_key: BODY.into(), node_key: section.into(), open: Some(true), offset, rows }], ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
        let tree = render(&document, &[], &view).unwrap();
        let section = find(&tree, section).unwrap();
        assert_eq!(section.children.len(), rows as usize);
        assert_eq!(section.children.get(0).unwrap().key.as_str(), obstacle_key("target", &format!("obstacle-{offset}")));
        let topology = interaction_topology(&document);
        assert!(topology.domains[DOMAIN].ordered.iter().any(|node| node.id == obstacle_key("target", &format!("obstacle-{}", count - 1))));
        semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::ComponentTree::new(tree)).unwrap();
    }
}
