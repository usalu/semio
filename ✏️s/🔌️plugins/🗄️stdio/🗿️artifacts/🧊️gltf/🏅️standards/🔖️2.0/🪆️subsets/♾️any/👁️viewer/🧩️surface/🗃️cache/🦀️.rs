//! 🗃️ The assembled scene kept per document revision, so that hover, selection, camera and option changes do not assemble again.

use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::{self, GltfAssembly};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfSnapshot;
use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

const KEPT: usize = 4;

/// 🪪️ One document state: app instance, canonical revision and provisional generation.
pub type Revision = (u32, [u8; 32], u64);

static ASSEMBLIES: Mutex<Vec<(Revision, Arc<GltfAssembly>)>> = Mutex::new(Vec::new());

/// 🧾️ The scene lanes of one revision and hidden set, so that hover, selection and camera changes serialise nothing again.
#[derive(Clone)]
pub struct Lanes {
    pub meshes: String,
    pub instances: String,
    pub rig: String,
    pub content: semio_plugin::SceneContent,
}

type LaneKey = (Revision, BTreeSet<usize>);

static LANES: Mutex<Vec<(LaneKey, Arc<Lanes>)>> = Mutex::new(Vec::new());

/// ♻️ The lanes of `revision` with `hidden` left out, built by `build` once.
pub fn lanes<E>(revision: Option<Revision>, hidden: &BTreeSet<usize>, build: impl FnOnce() -> Result<Lanes, E>) -> Result<Arc<Lanes>, E> {
    let Some(revision) = revision else { return build().map(Arc::new) };
    let key = (revision, hidden.clone());
    let mut kept = LANES.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some((_, lanes)) = kept.iter().find(|(at, _)| *at == key) {
        return Ok(lanes.clone());
    }
    let lanes = Arc::new(build()?);
    if kept.len() == KEPT {
        kept.remove(0);
    }
    kept.push((key, lanes.clone()));
    Ok(lanes)
}

/// 🔖️ The revision of the rendered document, `None` when it has no identity to cache under.
pub fn revision(doc: &semio_plugin::ArtifactView<'_, GltfSnapshot>) -> Option<Revision> {
    doc.committed_render_operation().filter(|operation| operation.canonical_base_revision != [0; 32]).map(|operation| (operation.app_instance_id, operation.canonical_base_revision, doc.provisional_generation()))
}

/// ♻️ The assembly of `revision`, built once and then shared.
pub fn assembly(snapshot: &GltfSnapshot, revision: Option<Revision>) -> Arc<GltfAssembly> {
    let Some(revision) = revision else { return Arc::new(scene_assembly::assemble(snapshot, None)) };
    let mut kept = ASSEMBLIES.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some((_, assembly)) = kept.iter().find(|(key, _)| *key == revision) {
        return assembly.clone();
    }
    let assembly = Arc::new(scene_assembly::assemble(snapshot, None));
    if kept.len() == KEPT {
        kept.remove(0);
    }
    kept.push((revision, assembly.clone()));
    assembly
}
