//! 🗺️ One window's picture: the head records and one record group per root layer, re-encoded only for the roots a new
//! scene build replaced.

use semio_plugin::{CanvasManifest, CanvasRecordGroup, UiAssemblyResult};
use semio_framework_value::DslValue;
use semio_s_artifact_draw_drawing_scene::view::{canvas_record, view};
use semio_s_artifact_draw_drawing_scene::identity::SceneIdentity;
use semio_s_artifact_draw_drawing_scene_paint::scene::PreparedScene;
use semio_s_artifact_draw_drawing_scene::preparation::DocumentSceneContent;
use semio_s_artifact_draw_drawing_model::{snapshot::DrawingSnapshot, DrawingLayerNode};
use super::outline::OutlineIndex;

/// 🗺️ The manifest of one window, the scene build it shows and what is derived from each root layer. Group 0 holds the
/// head records, group 1 the selection record, one group per root layer follows.
#[derive(Default,semio_framework_value::RetireOwned)]
pub struct WindowPicture {
    pub manifest: CanvasManifest,
    build: Option<u64>,
    derived: Option<PictureState>,
    head: String,
    selected: Vec<String>,
    extents: RootExtents,
    pub index: OutlineIndex,
    pub memo: PictureMemo,
    /// 🧮️ Root layers measured so far.
    pub measured: u64,
}

const ROOTS: usize = 2;

#[derive(Default,semio_framework_value::RetireOwned)]
struct RootExtents(Vec<[f64; 2]>);

impl RootExtents {
    fn measure(roots: usize, mut measure: impl FnMut(usize) -> [f64; 2]) -> Self {
        let mut extents = Self(vec![[0.0; 2]; roots * 2]);
        for (root, extent) in extents.0[roots..].iter_mut().enumerate() { *extent = measure(root); }
        for parent in (1..roots).rev() { extents.merge(parent); }
        extents
    }

    fn roots(&self) -> usize { self.0.len() / 2 }

    fn corner(&self) -> [f64; 2] { self.0.get(1).copied().unwrap_or([0.0; 2]) }

    fn merge(&mut self, parent: usize) {
        let [left, right] = [self.0[2 * parent], self.0[2 * parent + 1]];
        self.0[parent] = [left[0].max(right[0]), left[1].max(right[1])];
    }

    fn replace(&mut self, root: usize, extent: [f64; 2]) {
        let mut node = self.roots() + root;
        self.0[node] = extent;
        while node > 1 {
            node /= 2;
            self.merge(node);
        }
    }
}

/// 🔁️ A scene's build, the build it patched and the roots that patch replaced.
pub type SceneChanges = (u64, Option<u64>, Vec<usize>);

/// 🔖️ The latest authored source and the geometry presentation used to project it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct PictureState {
    pub document: SceneIdentity,
    pub visual: Option<u64>,
    pub revision: u32,
    pub fresh: bool,
}

semio_framework_value::artifact_retire_leaf!(PictureState);

#[derive(semio_framework_value::RetireOwned)]
struct OutlineMemo {
    state: PictureState,
    words: [String; 2],
    selection: Vec<String>,
    points: Vec<String>,
    options: Vec<String>,
    outline: DslValue,
}

/// 📐️ The prepared bounds of editable handles and of the complete visible selection.
pub type SelectionExtents = (Option<[f64; 4]>, Option<[f64; 4]>);
const SELECTION_MEMO_LIMIT: usize = 256;

#[derive(semio_framework_value::RetireOwned)]
struct SelectionMemo {
    state: PictureState,
    selection: Vec<String>,
    extents: SelectionExtents,
}

#[derive(Default,semio_framework_value::RetireOwned)]
struct TextTargetsMemo {
    source: Option<SceneIdentity>,
    boxes: Vec<[f64; 4]>,
}

/// 🧠️ Keeps canvas metadata while its exact sources and interaction inputs remain current.
#[derive(Default,semio_framework_value::RetireOwned)]
pub struct PictureMemo {
    outline: Option<OutlineMemo>,
    selection: Option<SelectionMemo>,
    text_targets: TextTargetsMemo,
    /// 🧮️ Values computed so far.
    pub computed: u64,
}

impl PictureMemo {
    /// 🔤️ Keeps keyboard activation bounds for the exact authored document.
    pub fn text_targets(&mut self, source: Option<SceneIdentity>, document: &DrawingSnapshot) -> &[[f64; 4]] {
        if source.is_none() || self.text_targets.source != source {
            self.text_targets = TextTargetsMemo { source, boxes: text_boxes(document) };
        }
        &self.text_targets.boxes
    }

    /// 📐️ Reuses editable handles and visible selection bounds for the exact prepared view.
    pub fn selection_extents(&mut self, state: Option<PictureState>, selection: &[String], compute: impl FnOnce() -> UiAssemblyResult<SelectionExtents>) -> UiAssemblyResult<SelectionExtents> {
        if selection.is_empty() { return Ok((None, None)); }
        let state = state.filter(|state| state.visual.is_some() && selection.len() <= SELECTION_MEMO_LIMIT);
        if let (Some(state), Some(held)) = (state, &self.selection) {
            if held.state == state && held.selection == selection { return Ok(held.extents); }
        }
        let extents = compute()?;
        self.selection = state.map(|state| SelectionMemo { state, selection: selection.to_vec(), extents });
        Ok(extents)
    }

    /// ♿️ Returns the retained outline when its authored, visual and interaction inputs still match.
    pub fn kept_outline(&self, state: Option<PictureState>, words: [&str; 2], selection: &[String], points: &[String], options: &[String]) -> Option<&DslValue> {
        let held = self.outline.as_ref()?;
        (state == Some(held.state)
            && held.words.each_ref().map(String::as_str) == words
            && held.selection == selection
            && held.points == points
            && held.options == options).then_some(&held.outline)
    }

    /// ♿️ Resolves the outline for this snapshot, visual, words, and interaction inputs.
    pub fn outline(&mut self, state: Option<PictureState>, words: [&str; 2], selection: &[String], points: &[String], options: &[String], compute: impl FnOnce() -> DslValue) -> DslValue {
        if let Some(held) = self.kept_outline(state, words, selection, points, options) { return held.clone(); }
        self.computed += 1;
        let outline = compute();
        self.outline = state.map(|state| OutlineMemo {
            state,
            words: words.map(str::to_owned),
            selection: selection.to_vec(),
            points: points.to_vec(),
            options: options.to_vec(),
            outline: outline.clone(),
        });
        outline
    }
}

/// 🔤️ World boxes that let the host arm the keyboard while the program resolves a text hit.
fn text_boxes(document: &DrawingSnapshot) -> Vec<[f64; 4]> {
    use semio_s_artifact_draw_drawing_geometry::multiply;
    use semio_s_artifact_draw_drawing_model::{DrawingLayerNode, drawing_transform_to_matrix, layer_base};

    let identity = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
    let mut layers = document.layers.iter().map(|layer| (layer, identity)).collect::<Vec<_>>();
    let mut boxes = Vec::new();
    while let Some((layer, parent)) = layers.pop() {
        if boxes.len() == TEXT_BOX_LIMIT { break; }
        let base = layer_base(layer);
        if !base.visible || base.locked { continue; }
        let world = || multiply(parent, drawing_transform_to_matrix(&base.transform));
        match layer {
            DrawingLayerNode::Group(group) => {
                let matrix = world();
                layers.extend(group.children.iter().map(|child| (child, matrix)));
            }
            DrawingLayerNode::Text(text) => {
                let (mut widest, mut line, mut lines) = (0, 0, 1);
                for character in text.content.chars() {
                    if character == '\n' {
                        widest = widest.max(line);
                        line = 0;
                        lines += 1;
                    } else { line += 1; }
                }
                let reach = widest.max(line).max(1) as f64 * text.size * 0.7;
                let top = text.y - text.size * 1.2;
                let bottom = text.y + text.size * 1.2 * lines as f64;
                let matrix = world();
                let corners = [[text.x-reach,top],[text.x+reach,top],[text.x+reach,bottom],[text.x-reach,bottom]].map(|corner| crate::placed_point(matrix, corner));
                let edge = |axis:usize, compare:fn(f64,f64)->f64| corners.iter().map(|point| point[axis]).reduce(compare).unwrap_or_default();
                boxes.push([edge(0,f64::min),edge(1,f64::min),edge(0,f64::max),edge(1,f64::max)]);
            }
            _ => {}
        }
    }
    boxes
}

const TEXT_BOX_LIMIT: usize = 256;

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
    use semio_s_artifact_draw_drawing_geometry::multiply;
    use semio_s_artifact_draw_drawing_model::drawing_transform_to_matrix;

    let identity = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
    let mut stack = document.layers.get(root).into_iter().map(|layer| (layer, identity)).collect::<Vec<_>>();
    while let Some((layer, parent)) = stack.pop() {
        match layer {
            DrawingLayerNode::Group(group) => {
                let matrix = multiply(parent, drawing_transform_to_matrix(&group.base.transform));
                stack.extend(group.children.iter().map(|child| (child, matrix)));
            }
            DrawingLayerNode::Trace(_) | DrawingLayerNode::Boolean(_) => {}
            _ => {
                if let Some((x, y, width, height)) = semio_s_artifact_draw_drawing_geometry::drawing_layer_bounds_measured(layer, parent, &texts) {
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

    /// 🧠️ Updates authored outline identities and extents before updating the display manifest.
    pub fn derive(&mut self, scene: Option<&PreparedScene>, changes: Option<&SceneChanges>, document: &DrawingSnapshot, state: Option<PictureState>) {
        if state.is_some() && self.derived == state { return; }
        let roots = document.layers.len();
        let same_document = self.derived.zip(state).is_some_and(|(old, new)| old.document == new.document);
        let exact_handoff = self.derived.zip(state).is_some_and(|(old, new)| {
            old.fresh && new.fresh && old.document.instance == new.document.instance
                && old.visual.is_some() && new.visual.is_some() && old.visual == self.build
        });
        let changed = (same_document || exact_handoff).then(|| self.changed(changes, roots)).flatten();
        if !same_document {
            match &changed {
                Some(changed) if self.index.roots() == roots => self.index.patch(document, changed),
                _ => self.index.rebuild(document),
            }
        }
        let same_text_source = self.derived.zip(state).is_some_and(|(old, new)| old.fresh == new.fresh);
        self.derived = state;
        if authored_artboard(document).is_some() {
            self.extents.0.clear();
            return;
        }
        let scene = scene.filter(|_| state.is_none_or(|key| key.fresh));
        let measure = |root| root_extent(scene, document, root);
        match changed.filter(|_| same_text_source && self.extents.roots() == roots) {
            Some(changed) => {
                self.measured += changed.len() as u64;
                for root in changed { self.extents.replace(root, measure(root)); }
            }
            None => {
                self.extents = RootExtents::measure(roots, measure);
                self.measured += roots as u64;
            }
        }
    }

    /// 📐️ The authored artboard, else the far corner of the content.
    pub fn artboard(&self, document: &DrawingSnapshot) -> [f64; 2] {
        authored_artboard(document).unwrap_or_else(|| {
            let [width, height] = self.extents.corner();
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
        let next_head = head_changed.then(|| head_group.records.clone());
        let next_build = changes.map(|(build, _, _)| build);
        self.build = None;
        let selected = (selection_changed || patched.is_none()).then(|| selection_group(selection));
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
        }?;
        self.build = next_build;
        if let Some(head) = next_head { self.head = head; }
        if selection_changed { self.selected = selection.to_vec(); }
        Ok(())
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

#[cfg(test)]
#[path = "🧪️authority/🦀️.rs"]
mod authority_tests;
