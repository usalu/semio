//! 🗃️ The assembled scene kept per document revision, so that hover, selection, camera and option changes do not assemble again.

use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::{self, GltfAssembly};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfSnapshot;
use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

const KEPT: usize = 4;

/// 🪪️ One document state: app instance, canonical revision and provisional generation.
pub type Revision = (u32, [u8; 32], u64);

type SceneKey = (Revision, Option<usize>);

static ASSEMBLIES: Mutex<Vec<(SceneKey, Arc<GltfAssembly>)>> = Mutex::new(Vec::new());

/// 🧾️ The scene lanes of one revision and hidden set, so that hover, selection and camera changes serialise nothing again.
#[derive(Clone)]
pub struct Lanes {
    pub meshes: String,
    pub instances: String,
    pub rig: String,
    pub content: semio_plugin::SceneContent,
}

type LaneKey = (SceneKey, BTreeSet<usize>, (Option<String>, Option<String>));

static LANES: Mutex<Vec<(LaneKey, Arc<Lanes>)>> = Mutex::new(Vec::new());

fn get_or_try_build<K, V, E>(
    cache: &Mutex<Vec<(K, Arc<V>)>>,
    same_key: impl Fn(&K) -> bool,
    new_key: impl FnOnce() -> K,
    build: impl FnOnce() -> Result<V, E>,
) -> Result<Arc<V>, E> {
    let hit = |kept: &[(K, Arc<V>)]| kept.iter().find(|(key, _)| same_key(key)).map(|(_, value)| Arc::clone(value));
    if let Some(value) = hit(&cache.lock().unwrap_or_else(std::sync::PoisonError::into_inner)) {
        return Ok(value);
    }
    let built = Arc::new(build()?);
    let key = new_key();
    let mut kept = cache.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(value) = hit(&kept) {
        return Ok(value);
    }
    let retired = (kept.len() == KEPT).then(|| kept.remove(0));
    kept.push((key, Arc::clone(&built)));
    drop(kept);
    drop(retired);
    Ok(built)
}

/// ♻️ The published lanes of a scene at `revision` with `hidden` left out.
pub fn lanes<E>(revision: Option<Revision>, scene: Option<usize>, hidden: &BTreeSet<usize>, lineage: (Option<&str>, Option<&str>), build: impl FnOnce() -> Result<Lanes, E>) -> Result<Arc<Lanes>, E> {
    let Some(revision) = revision else { return build().map(Arc::new) };
    get_or_try_build(&LANES,
        |(key, mask, (cameras, clips))| *key == (revision, scene) && mask == hidden && (cameras.as_deref(), clips.as_deref()) == lineage,
        || ((revision, scene), hidden.clone(), (lineage.0.map(str::to_owned), lineage.1.map(str::to_owned))),
        build)
}

/// 🔖️ The revision of the rendered document, `None` when it has no identity to cache under.
pub fn revision(doc: &semio_plugin::ArtifactView<'_, GltfSnapshot>) -> Option<Revision> {
    doc.committed_render_operation().filter(|operation| operation.canonical_base_revision != [0; 32]).map(|operation| (operation.app_instance_id, operation.canonical_base_revision, doc.provisional_generation()))
}

/// 🧱️ The published assembly of a scene at `revision`.
pub fn assembly(snapshot: &GltfSnapshot, revision: Option<Revision>, scene: Option<usize>) -> Arc<GltfAssembly> {
    let scene = scene.filter(|index| *index < snapshot.document.scenes.len()).or_else(|| scene_assembly::shown_scene(&snapshot.document));
    let Some(revision) = revision else { return Arc::new(scene_assembly::assemble(snapshot, scene)) };
    get_or_try_build(&ASSEMBLIES, |key| *key == (revision, scene), || (revision, scene), || Ok::<_, std::convert::Infallible>(scene_assembly::assemble(snapshot, scene))).unwrap()
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
