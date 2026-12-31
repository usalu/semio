//! 🕹️ BIM interaction: two framework-owned domains. `elements` carries every placed entity (site to space) as one hierarchy, so the outliner tree, the plan, the section and
//! the 3D window select and hover the same ids; `library` carries the materials and the seven type families as a flat list.

use semio_s_artifact_bim_model_authored::editor::bim::entities::field_codecs::ordered_storeys;
use semio_s_artifact_bim_model_entities::editor::bim::entities::ENTITIES;
use semio_s_artifact_bim_model_tests::editor::bim::terminology::BimLabels;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_plugin::DomainTopology;
use semio_plugin::GranularityDefinition;
use semio_plugin::HierarchyProvider;
use semio_plugin::HoverSpec;
use semio_plugin::InteractionDefinition;
use semio_plugin::InteractionTopology;
use semio_plugin::MergeMode;
use semio_plugin::SelectionMethod;
use semio_plugin::SelectionMode;
use semio_plugin::SelectionSpec;
use semio_plugin::TopologyNode;

#[path = "🌳️canvas-outline/🦀️.rs"]
pub mod outline;

//#region 🔖️Constants
pub const BIM_ELEMENT_DOMAIN: &str = "elements";
pub const BIM_LIBRARY_DOMAIN: &str = "library";
/// 🗂️ The granularity of a row of the entry table of a classification system in the `library` domain; its id is `system:code`.
pub const CLASSIFICATION_ENTRY: &str = "classification-entry";
//#endregion 🔖️Constants

fn selection() -> SelectionSpec {
    SelectionSpec {
        modes: vec![SelectionMode::Multiple, SelectionMode::Single],
        methods: vec![SelectionMethod::Pick, SelectionMethod::Rectangle],
        merges: vec![MergeMode::Replace, MergeMode::Additive, MergeMode::Subtractive, MergeMode::Invertive],
        transitive: false,
        broadcast: true,
    }
}

//#region 🔖️Definitions
/// 🕹️ The two interaction domains of the manifest, one granularity per entity kind.
pub fn definitions() -> Vec<InteractionDefinition> {
    let granularities = |library: bool| -> Vec<GranularityDefinition> {
        let mut found: Vec<GranularityDefinition> = ENTITIES.iter().filter(|row| row.library == library).map(|row| GranularityDefinition { id: row.kind.into(), label: BimLabels::localized(row.label), icon_id: row.icon.into() }).collect();
        if library {
            found.push(GranularityDefinition { id: CLASSIFICATION_ENTRY.into(), label: BimLabels::localized(|labels| labels.kind_classification_entry), icon_id: "list-tree".into() });
        }
        found
    };
    vec![
        InteractionDefinition {
            id: BIM_ELEMENT_DOMAIN.into(),
            label: BimLabels::localized(|labels| labels.domain_elements),
            granularities: granularities(false),
            hierarchy: HierarchyProvider::Topology,
            hover: HoverSpec::default(),
            selection: selection(),
        },
        InteractionDefinition {
            id: BIM_LIBRARY_DOMAIN.into(),
            label: BimLabels::localized(|labels| labels.domain_library),
            granularities: granularities(true),
            hierarchy: HierarchyProvider::Topology,
            hover: HoverSpec::default(),
            selection: selection(),
        },
    ]
}
//#endregion 🔖️Definitions

//#region 🔖️Topology
/// 🌳️ The `elements` domain in tree order: every site, its buildings, their storeys by level, and each storey's elements with the openings under their host.
pub fn element_topology(snapshot: &ModelSnapshot) -> DomainTopology {
    walked_element_topology(snapshot).0
}

/// 🧮️ [`element_topology`] with the number of element and hosted rows it read. Each is read once, however many storeys and hosts there are: the rows are grouped by parent first.
pub fn walked_element_topology(snapshot: &ModelSnapshot) -> (DomainTopology, usize) {
    let node = |kind: &str, id: &str, parent: Option<&str>| TopologyNode { id: id.to_string(), granularity: kind.into(), parent: parent.map(str::to_string) };
    let mut read = 0;
    let mut on_storey = std::collections::BTreeMap::<String, Vec<(&'static str, String)>>::new();
    for placed in ENTITIES.iter().filter(|row| !row.library && !matches!(row.kind, "site" | "building" | "storey" | "grid" | "opening" | "curtain-panel-override" | "component-override")) {
        for id in (placed.ids)(snapshot) {
            read += 1;
            if let Some(parent) = (placed.parent)(snapshot, &id) {
                on_storey.entry(parent).or_default().push((placed.kind, id));
            }
        }
    }
    let mut on_host = std::collections::BTreeMap::<&str, Vec<(&'static str, &str)>>::new();
    let hosted = snapshot.openings.iter().map(|(id, row)| (row.host.as_str(), "opening", id.as_str()));
    let hosted = hosted.chain(snapshot.wall_sweeps.iter().map(|(id, row)| (row.host.as_str(), "wall-sweep", id.as_str())));
    let hosted = hosted.chain(snapshot.curtain_panel_overrides.iter().map(|(id, row)| (row.curtain.as_str(), "curtain-panel-override", id.as_str())));
    for (host, kind, id) in hosted.chain(snapshot.component_overrides.iter().map(|(id, row)| (row.component.as_str(), "component-override", id.as_str()))) {
        read += 1;
        on_host.entry(host).or_default().push((kind, id));
    }
    let mut ordered = Vec::new();
    for site in snapshot.sites.keys() {
        ordered.push(node("site", site, None));
        for building in snapshot.buildings.iter().filter(|(_, row)| &row.site == site).map(|(id, _)| id) {
            ordered.push(node("building", building, Some(site)));
            for grid in snapshot.grids.iter().filter(|(_, row)| &row.building == building).map(|(id, _)| id) {
                ordered.push(node("grid", grid, Some(building)));
            }
            for storey in ordered_storeys(snapshot, building) {
                ordered.push(node("storey", &storey, Some(building)));
                for (kind, id) in on_storey.get(&storey).into_iter().flatten() {
                    ordered.push(node(kind, id, Some(&storey)));
                    ordered.extend(on_host.get(id.as_str()).into_iter().flatten().map(|(kind, hosted)| node(kind, hosted, Some(id))));
                }
            }
        }
    }
    ordered.extend(snapshot.groups.keys().map(|id| node("group", id, None)));
    (DomainTopology { ordered }, read)
}

/// 📚️ The `library` domain: materials then each type family, flat, then the rows of the entry table of each classification system (the nodes a search of the classification browser selects).
pub fn library_topology(snapshot: &ModelSnapshot) -> DomainTopology {
    let mut ordered: Vec<TopologyNode> = ENTITIES.iter().filter(|row| row.library).flat_map(|row| (row.ids)(snapshot).into_iter().map(|id| TopologyNode { id, granularity: row.kind.into(), parent: None })).collect();
    ordered.extend(snapshot.classification_systems.iter().flat_map(|(system, row)| row.entries.iter().map(move |entry| TopologyNode { id: format!("{system}:{}", entry.code), granularity: CLASSIFICATION_ENTRY.into(), parent: None })));
    DomainTopology { ordered }
}

/// 🕹️ Both domains for the framework's pick revalidation: without them every pick is dropped.
pub fn topology(snapshot: &ModelSnapshot) -> InteractionTopology {
    InteractionTopology { domains: std::collections::BTreeMap::from([(BIM_ELEMENT_DOMAIN.into(), element_topology(snapshot)), (BIM_LIBRARY_DOMAIN.into(), library_topology(snapshot))]) }
}
//#endregion 🔖️Topology

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
