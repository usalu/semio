//! 🌐️ snapshot every render reads, the entity-kind and model-point lookups the panels and the camera
//! 🕹️ Fem3d play app — the framework-owned interaction domain: its definition, the selection/hover
//! share, the `World3d` selection record the host paints and arms its gumball from, and the
//! `interactionSelect` request a panel row emits. The viewport itself never hit-tests here: the
//! `World3dHost` raycasts the scene's instances and dispatches `interactionSelect`/`interactionHover`
//! with the instance's own id and `interactionGranularityId`, which is why every scene instance is
//! keyed by the RAW entity id (`🎬️scene`).

use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::element_id;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::load_id;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemLoad;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshot;
use semio_framework::kernel::Effect;
use semio_plugin::app::InteractionView;
use semio_plugin::GranularityDefinition;
use semio_plugin::HierarchyProvider;
use semio_plugin::HoverSpec;
use semio_plugin::InteractionDefinition;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::MergeMode;
use semio_plugin::SelectionMethod;
use semio_plugin::SelectionMode;
use semio_plugin::SelectionSpec;
use semio_plugin::ViewModel;

//#region 🔖️Constants
pub use semio_s_artifact_fem_3d_scene::standards::v1::subsets::any::scene::fem3d_element_endpoints;
pub use semio_s_artifact_fem_3d_scene::standards::v1::subsets::any::scene::fem3d_entity_target;
pub use semio_s_artifact_fem_3d_scene::standards::v1::subsets::any::scene::fem3d_load_target;
pub use semio_s_artifact_fem_3d_scene::standards::v1::subsets::any::scene::fem3d_node_point;
pub use semio_s_artifact_fem_3d_scene::standards::v1::subsets::any::scene::fem3d_solid_centroid;
pub use semio_s_artifact_fem_3d_scene::standards::v1::subsets::any::scene::fem3d_solid_top_point;
pub use semio_s_artifact_fem_3d_scene::standards::v1::subsets::any::scene::fem3d_solid_face_point;
pub use semio_s_artifact_fem_3d_scene::standards::v1::subsets::any::scene::FEM3D_GRANULARITY_COMBINATION;
pub use semio_s_artifact_fem_3d_scene::standards::v1::subsets::any::scene::FEM3D_GRANULARITY_ELEMENT;
pub use semio_s_artifact_fem_3d_scene::standards::v1::subsets::any::scene::FEM3D_GRANULARITY_LOAD;
pub use semio_s_artifact_fem_3d_scene::standards::v1::subsets::any::scene::FEM3D_GRANULARITY_LOAD_CASE;
pub use semio_s_artifact_fem_3d_scene::standards::v1::subsets::any::scene::FEM3D_GRANULARITY_MATERIAL;
pub use semio_s_artifact_fem_3d_scene::standards::v1::subsets::any::scene::FEM3D_GRANULARITY_NODE;
pub use semio_s_artifact_fem_3d_scene::standards::v1::subsets::any::scene::FEM3D_GRANULARITY_SECTION;
pub use semio_s_artifact_fem_3d_scene::standards::v1::subsets::any::scene::FEM3D_GRANULARITY_SOLID;
pub use semio_s_artifact_fem_3d_scene::standards::v1::subsets::any::scene::FEM3D_GRANULARITY_SUPPORT;
pub use semio_s_artifact_fem_3d_scene::standards::v1::subsets::any::scene::FEM3D_INTERACTION_DOMAIN;
pub const FEM3D_POINTER_CHANNEL: &str = "pointer";
/// 🧰️ The one window utility fem3d declares: the host's transform gumball over the live selection.
pub const FEM3D_UTILITY_TRANSFORM: &str = "transform";
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🕹️ The one fem3d interaction domain: every document entity kind is a granularity and a target id
/// is the raw entity id, so a tree row, a viewport pick and the inspector all agree on one vocabulary.
pub fn fem3d_interaction_definition() -> InteractionDefinition {
    let granularity = |id: &str, en: &str, de: &str, icon: &str| GranularityDefinition { id: id.into(), label: LocalizedLabel::native(en, de), icon_id: icon.into() };
    InteractionDefinition {
        id: FEM3D_INTERACTION_DOMAIN.into(),
        label: LocalizedLabel::native("Structure", "Tragwerk"),
        granularities: vec![
            granularity(FEM3D_GRANULARITY_ELEMENT, "Element", "Element", "minus"),
            granularity(FEM3D_GRANULARITY_NODE, "Node", "Knoten", "circle-dot"),
            granularity(FEM3D_GRANULARITY_SOLID, "Solid", "Volumenkörper", "box"),
            granularity(FEM3D_GRANULARITY_SUPPORT, "Support", "Lager", "triangle"),
            granularity(FEM3D_GRANULARITY_LOAD, "Load", "Last", "arrow-down"),
            granularity(FEM3D_GRANULARITY_MATERIAL, "Material", "Material", "layers"),
            granularity(FEM3D_GRANULARITY_SECTION, "Section", "Querschnitt", "beam"),
            granularity(FEM3D_GRANULARITY_LOAD_CASE, "Load Case", "Lastfall", "list"),
            granularity(FEM3D_GRANULARITY_COMBINATION, "Combination", "Kombination", "link"),
        ],
        hierarchy: HierarchyProvider::Topology,
        hover: HoverSpec { enabled: true, transitive: false, channels: vec![FEM3D_POINTER_CHANNEL.into()], broadcast: true },
        selection: SelectionSpec {
            modes: vec![SelectionMode::Multiple, SelectionMode::Single],
            methods: vec![SelectionMethod::Pick, SelectionMethod::Rectangle],
            merges: vec![MergeMode::Replace, MergeMode::Additive, MergeMode::Subtractive, MergeMode::Invertive],
            transitive: false,
            broadcast: true,
        },
    }
}

/// 🌳️ Every selectable entity of one document as a flat topology in granularity order (elements first, the default Select All scope) — the universe `selectAll` and range selection walk, and the ids revalidation keeps.
pub fn fem3d_interaction_topology(doc: &Fem3dSnapshot) -> semio_framework::InteractionTopology {
    let node = |granularity: &str, identity: Result<String, protocol::wire::ScopedIdentityError>| identity.ok().map(|id| semio_framework::TopologyNode { id, granularity: granularity.into(), parent: None });
    let target = |granularity: &str, id: &str| node(granularity, fem3d_entity_target(granularity, id));
    let ordered = doc.elements.iter().filter_map(|element| target(FEM3D_GRANULARITY_ELEMENT, &element_id(element)))
        .chain(doc.nodes.iter().filter_map(|item| target(FEM3D_GRANULARITY_NODE, item.id.as_str())))
        .chain(doc.solids.iter().filter_map(|item| target(FEM3D_GRANULARITY_SOLID, &item.id)))
        .chain(doc.supports.iter().filter_map(|item| target(FEM3D_GRANULARITY_SUPPORT, &item.id)))
        .chain(doc.load_cases.iter().flat_map(|case| case.loads.iter().filter_map(|load| node(FEM3D_GRANULARITY_LOAD, fem3d_load_target(&case.id, &load_id(load))))))
        .chain(doc.materials.iter().filter_map(|item| target(FEM3D_GRANULARITY_MATERIAL, item.id.as_str())))
        .chain(doc.sections.iter().filter_map(|item| target(FEM3D_GRANULARITY_SECTION, &item.id)))
        .chain(doc.load_cases.iter().filter_map(|item| target(FEM3D_GRANULARITY_LOAD_CASE, &item.id)))
        .chain(doc.combinations.iter().filter_map(|item| target(FEM3D_GRANULARITY_COMBINATION, &item.id)))
        .collect();
    semio_framework::InteractionTopology { domains: std::collections::BTreeMap::from([(FEM3D_INTERACTION_DOMAIN.to_string(), semio_framework::DomainTopology { ordered })]) }
}
//#endregion 🔖️Definition

//#region 🔖️Snapshot
/// 🕹️ The immutable interaction snapshot one render reads: selected and pointer-hovered entity ids.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Fem3dInteractionSnapshot {
    pub selected_ids: Vec<String>,
    pub hovered_ids: Vec<String>,
}

impl Fem3dInteractionSnapshot {
    pub fn from_interaction(interaction: &InteractionView<'_>) -> Self {
        Self { selected_ids: interaction.selection(FEM3D_INTERACTION_DOMAIN).ids.clone(), hovered_ids: interaction.hover(FEM3D_INTERACTION_DOMAIN, FEM3D_POINTER_CHANNEL).ids.clone() }
    }

    /// 🧪️ A snapshot selecting exactly `ids`, for tests and for a render outside any request context.
    pub fn selecting(ids: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self { selected_ids: ids.into_iter().map(Into::into).collect(), hovered_ids: Vec::new() }
    }
}
//#endregion 🔖️Snapshot

//#region 🔖️Utility
/// 🧰️ The shared window owner resolves the addressed pane's utility; an unarmed pane uses selection.
pub fn fem3d_active_utility(view: &ViewModel) -> &str {
    view.window_utility(None).unwrap_or("")
}

/// 🧭️ Whether the addressed window has the transform gumball armed.
pub fn fem3d_transform_armed(view: &ViewModel) -> bool {
    fem3d_active_utility(view) == FEM3D_UTILITY_TRANSFORM
}
//#endregion 🔖️Utility

//#region 🔖️Geometry
/// 🪪️ The granularity one raw document id belongs to, searched in the same precedence the viewport
/// picks with — the artifact tree and the inspector resolve a selected id through this one lookup.
pub fn fem3d_entity_kind(doc: &Fem3dSnapshot, identity: &str) -> Option<&'static str> {
    let segments = protocol::wire::decode_scoped_identity(identity).ok()?;
    if matches!(segments.as_slice(), [FEM3D_GRANULARITY_LOAD, _, _]) { return fem3d_load_owner(doc, identity).map(|_| FEM3D_GRANULARITY_LOAD); }
    let [kind, id] = segments.as_slice() else { return None };
    if *kind == FEM3D_GRANULARITY_NODE && doc.nodes.iter().any(|node| node.id.as_str() == *id) {
        return Some(FEM3D_GRANULARITY_NODE);
    }
    if *kind == FEM3D_GRANULARITY_ELEMENT && doc.elements.iter().any(|element| element_id(element) == *id) {
        return Some(FEM3D_GRANULARITY_ELEMENT);
    }
    if *kind == FEM3D_GRANULARITY_SOLID && doc.solids.iter().any(|solid| solid.id == *id) {
        return Some(FEM3D_GRANULARITY_SOLID);
    }
    if *kind == FEM3D_GRANULARITY_SUPPORT && doc.supports.iter().any(|support| support.id == *id) {
        return Some(FEM3D_GRANULARITY_SUPPORT);
    }
    if *kind == FEM3D_GRANULARITY_MATERIAL && doc.materials.iter().any(|material| material.id.as_str() == *id) {
        return Some(FEM3D_GRANULARITY_MATERIAL);
    }
    if *kind == FEM3D_GRANULARITY_SECTION && doc.sections.iter().any(|section| section.id == *id) {
        return Some(FEM3D_GRANULARITY_SECTION);
    }
    if *kind == FEM3D_GRANULARITY_LOAD_CASE && doc.load_cases.iter().any(|case| case.id == *id) {
        return Some(FEM3D_GRANULARITY_LOAD_CASE);
    }
    if *kind == FEM3D_GRANULARITY_COMBINATION && doc.combinations.iter().any(|combination| combination.id == *id) {
        return Some(FEM3D_GRANULARITY_COMBINATION);
    }
    None
}

/// 🏋️ The load case owning one load id, plus the load itself — a load target carries only the raw
/// load id, so every consumer (inspector patch, focus, highlight) resolves its case through here.
pub fn fem3d_load_owner<'a>(doc: &'a Fem3dSnapshot, identity: &str) -> Option<(&'a str, &'a FemLoad)> {
    let segments = protocol::wire::decode_scoped_identity(identity).ok()?;
    let [FEM3D_GRANULARITY_LOAD, owner, load] = segments.as_slice() else { return None };
    let case = doc.load_cases.iter().find(|case| case.id == *owner)?;
    case.loads.iter().find(|candidate| load_id(candidate) == *load).map(|found| (case.id.as_str(), found))
}

/// 🔎️ Extracts an entity's semantic ID from an admitted canonical interaction address.
pub fn fem3d_entity_id(identity: &str) -> Option<&str> {
    let segments = protocol::wire::decode_scoped_identity(identity).ok()?;
    match segments.as_slice() {
        [FEM3D_GRANULARITY_NODE | FEM3D_GRANULARITY_ELEMENT | FEM3D_GRANULARITY_SOLID | FEM3D_GRANULARITY_SUPPORT | FEM3D_GRANULARITY_MATERIAL | FEM3D_GRANULARITY_SECTION | FEM3D_GRANULARITY_LOAD_CASE | FEM3D_GRANULARITY_COMBINATION, id] | [FEM3D_GRANULARITY_LOAD, _, id] => Some(*id),
        _ => None,
    }
}

/// 🎯️ The world point one entity is framed on — a node's position, a member's midpoint, a solid's
/// centroid, the carrying node for a support or a nodal load, the member midpoint for a member
/// load, the top of the solid for a surface load.
pub fn fem3d_entity_point(doc: &Fem3dSnapshot, identity: &str) -> Option<[f64; 3]> {
    let kind = fem3d_entity_kind(doc, identity)?;
    let id = fem3d_entity_id(identity)?;
    if kind == FEM3D_GRANULARITY_NODE {
        return fem3d_node_point(doc, id);
    }
    if let Some(element) = doc.elements.iter().find(|element| kind == FEM3D_GRANULARITY_ELEMENT && element_id(element) == id) {
        let (start, end) = fem3d_element_endpoints(element);
        let (a, b) = (fem3d_node_point(doc, start)?, fem3d_node_point(doc, end)?);
        return Some([(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5, (a[2] + b[2]) * 0.5]);
    }
    if let Some(solid) = doc.solids.iter().find(|solid| kind == FEM3D_GRANULARITY_SOLID && solid.id == id) {
        return fem3d_solid_centroid(solid);
    }
    if let Some(support) = doc.supports.iter().find(|support| kind == FEM3D_GRANULARITY_SUPPORT && support.id == id) {
        if support.face.is_none() {
            return fem3d_node_point(doc, &support.node_id);
        }
        return doc.solids.iter().find(|solid| solid.id == support.face.solid_id).and_then(|solid| fem3d_solid_face_point(solid, support.face.index));
    }
    if let Some((_, load)) = fem3d_load_owner(doc, identity) {
        return match load {
            FemLoad::Nodal { node_id, .. } | FemLoad::Prescribed { node_id, .. } => fem3d_node_point(doc, node_id),
            FemLoad::Face { solid_id, face, .. } => doc.solids.iter().find(|solid| &solid.id == solid_id).and_then(|solid| fem3d_solid_face_point(solid, *face)),
            FemLoad::Point { x, y, z, .. } => Some([*x, *y, *z]),
            FemLoad::MemberUdl { element_id: target, .. } | FemLoad::MemberThermal { element_id: target, .. } => fem3d_entity_target(FEM3D_GRANULARITY_ELEMENT, target).ok().and_then(|target| fem3d_entity_point(doc, &target)),
            FemLoad::Area { solid_id, .. } | FemLoad::Thermal { solid_id, .. } => doc.solids.iter().find(|solid| &solid.id == solid_id).and_then(fem3d_solid_top_point),
        };
    }
    None
}
//#endregion 🔖️Geometry

//#region 🔖️Effects
fn targets_json<G: AsRef<str>, I: AsRef<str>>(targets: &[(G, I)]) -> String {
    let items: Vec<semio_framework_pack_json::Value> = targets.iter().map(|(granularity, id)| semio_framework_pack_json::json!({ "granularity": granularity.as_ref(), "id": id.as_ref() })).collect();
    semio_framework_pack_json::to_string(&semio_framework_pack_json::Value::Array(items))
}

/// 🕹️ Asks the shell to redispatch `interactionSelect` for these targets — selection is
/// framework-owned state, so an app never writes it, it only reports WHICH ids to select.
pub fn interaction_select_effect<G: AsRef<str>, I: AsRef<str>>(targets: &[(G, I)], merge: &str, method: &str) -> Result<Effect, semio_plugin::Fault> {
    for (kind, identity) in targets {
        let segments = protocol::wire::decode_scoped_identity(identity.as_ref()).map_err(|_| semio_plugin::Fault::from("fem3d.interaction.identity-refused"))?;
        if segments.first().copied() != Some(kind.as_ref()) || fem3d_entity_id(identity.as_ref()).is_none() { return Err(semio_plugin::Fault::from("fem3d.interaction.identity-refused")); }
    }
    Ok(Effect::ReplayShellCommand {
        action_id: semio_framework::INTERACTION_SELECT_ACTION_ID.into(),
        args: Some(semio_framework_value::DslValue::object([
            ("domainId".to_string(), semio_framework_value::DslValue::String(FEM3D_INTERACTION_DOMAIN.to_string())),
            ("targets".to_string(), semio_framework_value::DslValue::String(targets_json(targets))),
            ("merge".to_string(), semio_framework_value::DslValue::String(merge.to_string())),
            ("method".to_string(), semio_framework_value::DslValue::String(method.to_string())),
        ])),
    })
}
//#endregion 🔖️Effects

#[path = "🧭️gumball/🦀️.rs"]
pub mod gumball;

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/♻️retiring/🦀️.rs"]
mod retiring;

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

#[cfg(test)]
#[path = "🧪️tests/👥️identity/🦀️.rs"]
mod scoped_tests;
//#endregion 🧪️Tests
