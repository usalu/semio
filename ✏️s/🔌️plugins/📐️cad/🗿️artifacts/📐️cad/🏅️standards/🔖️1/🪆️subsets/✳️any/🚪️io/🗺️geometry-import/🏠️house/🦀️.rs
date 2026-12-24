//! 🏠️ The genesis scene of the bundled house example: a slab, walls with a door and a window opening, a porch and a roof, each on a layer of its document.

use semio_s_artifact_cad_cad_model::geometry::{CadObject, CadObjectName, CadStyling};
use semio_s_artifact_cad_cad_model::snapshot::{CadPaneId, CadWorkingScene};
use std::sync::{Arc, OnceLock};

/// 🪪️ The document id of the house example; its pane children are named after it.
pub const CAD_HOUSE_DOCUMENT_ID: &str = "house";

const SLAB: (&str, &str) = ("building.building.slab", "layer-slab");
const WALL: (&str, &str) = ("building.building.wall", "layer-walls");
const ROOF: (&str, &str) = ("building.building.slab", "layer-roof");
const POST: (&str, &str) = ("building.building.column", "layer-posts");

/// 📦️ Every part as its kind, origin and extent in metres: the minimum corner of a box, the base centre of a round post.
const PARTS: [((&str, &str), [f64; 3], [f64; 3]); 15] = [
    (SLAB, [0.0, 0.0, -0.25], [6.0, 4.0, 0.25]),
    (SLAB, [0.0, -1.4, -0.25], [6.0, 1.4, 0.25]),
    (WALL, [0.0, 0.0, 0.0], [1.2, 0.25, 2.8]),
    (WALL, [2.2, 0.0, 0.0], [3.8, 0.25, 2.8]),
    (WALL, [1.2, 0.0, 2.1], [1.0, 0.25, 0.7]),
    (WALL, [0.0, 3.75, 0.0], [6.0, 0.25, 2.8]),
    (WALL, [0.0, 0.25, 0.0], [0.25, 3.5, 2.8]),
    (WALL, [5.75, 0.25, 0.0], [0.25, 0.95, 2.8]),
    (WALL, [5.75, 2.8, 0.0], [0.25, 0.95, 2.8]),
    (WALL, [5.75, 1.2, 0.0], [0.25, 1.6, 0.9]),
    (WALL, [5.75, 1.2, 2.1], [0.25, 1.6, 0.7]),
    (POST, [0.2, -1.2, 0.0], [0.15, 0.15, 2.8]),
    (POST, [3.0, -1.2, 0.0], [0.15, 0.15, 2.8]),
    (POST, [5.8, -1.2, 0.0], [0.15, 0.15, 2.8]),
    (ROOF, [-0.3, -1.5, 2.8], [6.6, 5.8, 0.2]),
];

fn parts(pane_slug: &str, keep: impl Fn(&str) -> bool) -> Vec<CadObject> {
    let mut ordinals = std::collections::BTreeMap::<&str, u32>::new();
    PARTS
        .iter()
        .filter(|((typology, _), _, _)| keep(typology))
        .enumerate()
        .map(|(index, ((typology, layer), origin, extent))| {
            let ordinal = ordinals.entry(*typology).or_default();
            *ordinal += 1;
            CadObject {
                id: format!("object-house-{pane_slug}-{}", index + 1),
                label: CadObjectName::Typology { ordinal: Some(*ordinal) },
                typology: (*typology).into(),
                visible: true,
                locked: false,
                origin: *origin,
                orientation: Some([0.0, 0.0, 0.0, 1.0]),
                scale: None,
                mesh_url: None,
                extent: Some(*extent),
                solid_handle: None,
                primitives: Vec::new(),
                styling: CadStyling { layer: Some((*layer).into()), ..Default::default() },
            }
        })
        .collect()
}

/// 🏠️ The house's objects of `pane`: the whole house in the shape and building panes, the load-bearing slabs and posts in the structure pane, nothing in the energy pane.
pub fn house_pane_scene(pane: CadPaneId) -> Arc<CadWorkingScene> {
    static SCENES: OnceLock<[Arc<CadWorkingScene>; 4]> = OnceLock::new();
    SCENES
        .get_or_init(|| {
            CadPaneId::all().map(|pane| {
                Arc::new(match pane {
                    CadPaneId::Shape => CadWorkingScene { objects: parts("shape", |_| true), ..Default::default() },
                    CadPaneId::Building => CadWorkingScene { building_objects: parts("building", |_| true), ..Default::default() },
                    CadPaneId::Energy => CadWorkingScene::default(),
                    CadPaneId::StructureClassic => CadWorkingScene { structure_classic_objects: parts("structure", |typology| typology != "building.building.wall"), ..Default::default() },
                })
            })
        })[pane.index()]
    .clone()
}
