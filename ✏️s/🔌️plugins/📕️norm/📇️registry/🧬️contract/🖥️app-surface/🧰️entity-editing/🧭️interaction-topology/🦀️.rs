//! 🗺️ Interaction topology of the norm app surface: every id the interaction domain of an artifact can hold, so the framework's `selectAll` needs no payload (any scene size) and its stale-selection pruning keeps exactly what still exists. Owned independently of panel rendering and host routing.
//!
//! 🔗️ Seam: `ArtifactEditor::interaction_topology`; ids: [`entity_address`](crate::viewport3d::picking::entity_address), [`row_address`](crate::row_address) and the `check` granularity of [`GRANULARITY_CHECK`](crate::viewport3d::picking::GRANULARITY_CHECK).

extern crate semio_os_kernel as protocol;

pub use semio_s_plugin_norm_app_surface_viewport3d as viewport3d;
use semio_s_plugin_norm_compliance::CheckReport;

#[path = "🌲️rows/🦀️.rs"]
mod rows;
pub use rows::*;

#[path = "👁️visibility/🦀️.rs"]
mod visibility;
pub use visibility::*;
use crate::viewport3d::picking::{entity_address, granularity, GRANULARITY_CHECK};
use semio_plugin::{DomainTopology, InteractionTopology, TopologyNode};
use semio_framework_value::DslValue;
use semio_s_plugin_norm_structural_scene::StructuralScene;
use std::collections::{BTreeMap, HashSet};

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

/// 🧾️ The interaction address of check `id` (granularity `check`).
pub fn check_address(id: &str) -> Option<String> {
    crate::protocol::wire::encode_scoped_identity(&[GRANULARITY_CHECK, id]).ok()
}

/// 🗺️ The nodes of one domain in selection order (entities and rows narrowed to the ids `visible` admits when the outliner filter is active; checks always stay): the scene entities of the viewport (granularity of their kind, the nodes Select all picks), the rows of the outliner collections (granularity of the collection), each followed by the rows nested in it (granularity `members.actions`), and the check rows (`check`); all roots, each id once.
pub fn domain_topology(tree: &DslValue, scene: &StructuralScene, report: &CheckReport, visible: Option<&[String]>) -> DomainTopology {
    let admitted = |id: &str| visible.is_none_or(|ids| ids.iter().any(|visible| visible == id));
    let mut seen: HashSet<String> = HashSet::new();
    let entities = scene.entities.iter().filter(|scene_entity| admitted(&scene_entity.entity.id)).filter_map(|scene_entity| Some((entity_address(scene_entity.entity.kind, &scene_entity.entity.id)?, granularity(scene_entity.entity.kind).to_owned())));
    let rows = match tree {
        DslValue::Object(fields) => fields.iter().filter_map(|(name, value)| value.as_array().map(|items| (name, items))).filter(|(_, items)| is_entity_collection(items)).flat_map(|(name, items)| collection_rows(name, items, "")).filter(|row| admitted(&row.id)).flat_map(|row| { let nested = nested_rows(&row); std::iter::once((row.path.split('[').next().unwrap_or_default().to_owned(), row)).chain(nested) }).filter_map(|(collection, row)| Some((row_address(&row)?, collection))).collect::<Vec<_>>(),
        _ => Vec::new(),
    };
    let checks = report.checks.iter().filter_map(|check| Some((check_address(&check.id)?, GRANULARITY_CHECK.to_owned())));
    let ordered = entities.chain(rows).chain(checks).filter(|(id, _)| seen.insert(id.clone())).map(|(id, granularity)| TopologyNode { id, granularity, parent: None }).collect();
    DomainTopology { ordered }
}

/// 🗺️ The topology of an artifact: its one interaction `domain` over the document `tree`, the lowered `scene` and the settled `report`.
pub fn norm_interaction_topology(domain: &str, tree: &DslValue, scene: &StructuralScene, report: &CheckReport) -> InteractionTopology {
    norm_interaction_topology_filtered(domain, tree, scene, report, visible_rows(domain).as_deref())
}

/// 🧷️ [`norm_interaction_topology`] with the outliner filter stated by the caller (`None` admits every row) instead of read from the ephemeral per-domain store, so a caller that needs the whole topology does not depend on what a window rendered last.
pub fn norm_interaction_topology_filtered(domain: &str, tree: &DslValue, scene: &StructuralScene, report: &CheckReport, visible: Option<&[String]>) -> InteractionTopology {
    InteractionTopology { domains: BTreeMap::from([(domain.to_owned(), domain_topology(tree, scene, report, visible))]) }
}
