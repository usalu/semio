//! 🗺️ One window's picture: the head records and one record group per root layer, re-encoded only for the roots a new
//! scene build replaced.

use semio_plugin::{CanvasManifest, CanvasRecordGroup, UiAssemblyResult};
use semio_framework_value::DslValue;
use semio_s_artifact_draw_drawing_scene::view::{canvas_record, view};
use semio_s_artifact_draw_drawing_scene_paint::scene::PreparedScene;
use semio_s_artifact_draw_drawing_scene::preparation::DocumentSceneContent;
use semio_s_artifact_draw_drawing_model::{snapshot::DrawingSnapshot, DrawingLayerNode};
use super::outline::OutlineIndex;

/// 🗺️ The manifest of one window, the scene build it shows and what is derived from each root layer. Group 0 holds the
/// head records, group 1 the selection record, one group per root layer follows.
#[derive(Default)]
pub struct WindowPicture {
    pub manifest: CanvasManifest,
    build: Option<u64>,
    head: String,
    selected: Vec<String>,
    extents: Vec<[f64; 2]>,
    pub index: OutlineIndex,
    pub memo: PictureMemo,
    /// 🧮️ Root layers measured so far.
    pub measured: u64,
}

const ROOTS: usize = 2;

/// 🔁️ A scene's build, the build it patched and the roots that patch replaced.
pub type SceneChanges = (u64, Option<u64>, Vec<usize>);

/// 🔖️ The document revision and scene build a derived value was computed for; `None` computes it every time.
pub type PictureState = Option<(u32, u64)>;

/// 🧠️ The document-sized values a repaint needs, kept until the document, its scene or what they name changes, so a
/// camera move and a drag compute none of them.
#[derive(Default)]
pub struct PictureMemo {
    outline: Option<((u32, u64), Vec<String>, DslValue)>,
    /// 🧮️ Values computed so far.
    pub computed: u64,
}

impl PictureMemo {
    /// ♿️ The outline of the meta record for these words, selections and points.
    pub fn outline(&mut self, state: PictureState, words: [&str; 2], selection: &[String], points: &[String], compute: impl FnOnce() -> DslValue) -> DslValue {
        let asked = words.into_iter().map(str::to_owned).chain(std::iter::once(selection.len().to_string())).chain(selection.iter().cloned()).chain(points.iter().cloned()).collect::<Vec<_>>();
        if let (Some(state), Some((held, key, outline))) = (state, &self.outline) {
            if *held == state && *key == asked { return outline.clone(); }
        }
        self.computed += 1;
        let outline = compute();
        self.outline = state.map(|state| (state, asked, outline.clone()));
        outline
    }
}

fn root_of(path: &[u16]) -> usize { path.first().map_or(0, |root| usize::from(*root)) }

/// 🧱️ The records of one root, found by binary search so no other root is viewed.
fn root_group(scene: Option<&PreparedScene>, root: usize) -> UiAssemblyResult<CanvasRecordGroup> {
    let mut group = CanvasRecordGroup { name: format!("root-{root}"), records: String::new(), count: 0 };
    let Some(scene) = scene else { return Ok(group) };
    let nodes = &scene.plan.nodes;
    let start = nodes.partition_point(|node| root_of(&node.source_path) < root);
    for (at, source) in nodes[start..].iter().take_while(|node| root_of(&node.source_path) == root).enumerate() {
        if at == 0 { group.name = source.id.clone(); }
        let Some(node) = view(&scene.plan, source).map_err(|error| semio_plugin::PluginAssemblyError::new("drawing.geometry.canvas", error.to_string()))? else { continue };
        if !group.records.is_empty() { group.records.push(','); }
        group.records.push_str(&semio_framework_pack_json::to_json_string(&canvas_record(&node)));
        group.count += 1;
    }
    Ok(group)
}

/// 📏️ The far corner of the measured leaves under one root.
fn root_extent(scene: Option<&PreparedScene>, document: &DrawingSnapshot, root: usize) -> [f64; 2] {
    let mut texts = std::collections::BTreeMap::new();
    if let Some(scene) = scene {
        let nodes = &scene.plan.nodes;
        let start = nodes.partition_point(|node| root_of(&node.source_path) < root);
        for node in nodes[start..].iter().take_while(|node| root_of(&node.source_path) == root) {
            let DocumentSceneContent::Glyphs { segments, .. } = &node.content else { continue };
            if let Some((x, y, width, height)) = semio_s_artifact_draw_drawing_geometry::path_segments_bounds_with_matrix(segments, [1.0, 0.0, 0.0, 1.0, 0.0, 0.0]) { texts.insert(node.id.clone(), [x, y, width, height]); }
        }
    }
    let mut extent = [0.0_f64; 2];
    let mut stack = document.layers.get(root).into_iter().collect::<Vec<_>>();
    while let Some(layer) = stack.pop() {
        match layer {
            DrawingLayerNode::Group(group) => stack.extend(group.children.iter()),
            DrawingLayerNode::Trace(_) | DrawingLayerNode::Boolean(_) => {}
            _ => {
                if let Some((x, y, width, height)) = semio_s_artifact_draw_drawing_geometry::drawing_layer_bounds_measured(layer, [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], &texts) {
                    extent = [extent[0].max(x + width), extent[1].max(y + height)];
                }
            }
        }
    }
    extent
}

fn authored_artboard(document: &DrawingSnapshot) -> Option<[f64; 2]> {
    document.artboard.as_ref().filter(|artboard| artboard.width > 0.0 && artboard.height > 0.0).map(|artboard| [artboard.width, artboard.height])
}

impl WindowPicture {
    /// 🩹️ The roots to take in again when `changes` patches what is shown, `None` when every root is.
    fn changed(&self, changes: Option<&SceneChanges>, roots: usize) -> Option<Vec<usize>> {
        let (build, basis, changed) = changes?;
        if self.build == Some(*build) { return Some(Vec::new()); }
        (basis.is_some() && self.build == *basis && changed.iter().all(|root| *root < roots)).then(|| changed.clone())
    }

    /// 🧠️ Brings the outline index and the root extents to the document of `changes`, before [`Self::update`].
    pub fn derive(&mut self, scene: Option<&PreparedScene>, changes: Option<&SceneChanges>, document: &DrawingSnapshot) {
        let roots = document.layers.len();
        let changed = self.changed(changes, roots);
        match &changed {
            Some(changed) if self.index.roots() == roots => self.index.patch(document, changed),
            _ => self.index.rebuild(document),
        }
        if authored_artboard(document).is_some() {
            self.extents.clear();
            return;
        }
        let measure = match changed {
            Some(changed) if self.extents.len() == roots => changed,
            _ => {
                self.extents = vec![[0.0; 2]; roots];
                (0..roots).collect()
            }
        };
        for root in measure {
            self.extents[root] = root_extent(scene, document, root);
            self.measured += 1;
        }
    }

    /// 📐️ The authored artboard, else the far corner of the content.
    pub fn artboard(&self, document: &DrawingSnapshot) -> [f64; 2] {
        authored_artboard(document).unwrap_or_else(|| {
            let [width, height] = self.extents.iter().fold([0.0_f64; 2], |far, extent| [far[0].max(extent[0]), far[1].max(extent[1])]);
            if width > 0.0 && height > 0.0 { [width, height] } else { [1024.0, 1024.0] }
        })
    }

    /// 🔁️ Brings the manifest to `scene`, the head records and the selection. Without `changes`, or after a build was
    /// skipped, every root is taken in again. The selection is serialised only when it changed.
    pub fn update(&mut self, scene: Option<&PreparedScene>, changes: Option<SceneChanges>, layers: usize, head: &[DslValue], selection: &[String]) -> UiAssemblyResult<()> {
        let records = head.iter().map(semio_framework_pack_json::to_json_string).collect::<Vec<_>>();
        let head_group = CanvasRecordGroup { name: "meta:head".to_owned(), count: records.len(), records: records.join(",") };
        let head_changed = head_group.records != self.head;
        let selection_changed = self.selected != selection || self.manifest.groups() == 0;
        let roots = scene.and_then(|scene| scene.plan.nodes.last()).map_or(0, |node| root_of(&node.source_path) + 1).max(layers);
        let patched = self.changed(changes.as_ref(), roots).filter(|_| self.manifest.groups() == roots + ROOTS);
        self.build = changes.map(|(build, _, _)| build);
        if head_changed { self.head.clone_from(&head_group.records); }
        if selection_changed { self.selected = selection.to_vec(); }
        let selected = (selection_changed || patched.is_none()).then(|| selection_group(&self.selected));
        match patched {
            Some(changed) => {
                let mut groups = Vec::with_capacity(changed.len() + ROOTS);
                if head_changed { groups.push((0, head_group)); }
                groups.extend(selected.map(|group| (1, group)));
                for root in changed { groups.push((root + ROOTS, root_group(scene, root)?)); }
                self.manifest.patch(groups)
            }
            None => {
                let mut groups = Vec::with_capacity(roots + ROOTS);
                groups.push(head_group);
                groups.extend(selected);
                for root in 0..roots { groups.push(root_group(scene, root)?); }
                self.manifest.rebuild(groups)
            }
        }
    }
}

/// 🎯️ The record naming the selected ids, empty when nothing is selected.
fn selection_group(selection: &[String]) -> CanvasRecordGroup {
    let records = if selection.is_empty() {
        String::new()
    } else {
        semio_framework_pack_json::to_json_string(&DslValue::object([
            ("id".to_string(), DslValue::String("meta:selection".to_string())),
            ("role".to_string(), DslValue::String("meta".to_string())),
            ("selectionIds".to_string(), DslValue::Array(selection.iter().cloned().map(DslValue::String).collect())),
        ]))
    };
    CanvasRecordGroup { name: "meta:selection".to_owned(), count: usize::from(!records.is_empty()), records }
}
