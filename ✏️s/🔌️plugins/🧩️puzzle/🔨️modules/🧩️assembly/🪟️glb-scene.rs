//! 🪟️ Traverses metadata for streamed triangle output without decoding the BIN chunk.
use super::{GlbTriangleCursor, TrianglePlacement};
use crate::{compose, multiply, Matrix, IDENTITY};
use crate::glb_ranges::{accessor_spans, read_bounded_metadata, GlbChunk, GlbRanges, MeshAccessorRange, MAXIMUM_GLB_METADATA_BYTES};
use std::ops::Range;
pub use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfDocument;

const MAXIMUM_NODE_DEPTH: usize = 256;

/// 📬️ Requests only the original file's framing headers and bounded JSON metadata.
pub struct GlbSceneScan {
    framing: GlbRanges,
    json: Option<GlbChunk>,
    bin: Option<GlbChunk>,
    complete: bool,
}

impl GlbSceneScan {
    /// 🌱️ Binds a scan to the admitted length of the original source.
    pub fn new(source_bytes: usize) -> Result<Self, &'static str> {
        Ok(Self { framing: GlbRanges::new(source_bytes)?, json: None, bin: None, complete: false })
    }

    /// 📏️ The exact original range to read next.
    pub fn next_range(&self) -> Option<Range<usize>> {
        if self.complete { return None; }
        self.framing.next_range().or_else(|| {
            self.json.and_then(|chunk| chunk.offset.checked_add(chunk.length).map(|end| chunk.offset..end))
        })
    }

    /// 🧾️ Transfers completed framing to a caller that owns the metadata receipt.
    pub fn take_layout(&mut self) -> Option<GlbSceneLayout> {
        if self.complete || self.framing.next_range().is_some() { return None; }
        let layout = GlbSceneLayout { metadata: self.json?, bin: self.bin? };
        self.complete = true;
        Some(layout)
    }

    /// 📥️ Accepts one exact receipt, producing a scene only after framing and metadata agree.
    pub fn accept(&mut self, offset: usize, bytes: &[u8]) -> Result<Option<GlbTriangleScene>, String> {
        let request = self.next_range().ok_or("glb-scene-scan-complete")?;
        if offset != request.start || bytes.len() != request.len() { return Err("invalid-glb-scene-receipt".into()); }
        if self.framing.next_range().is_some() {
            if let Some(chunk) = self.framing.accept(offset, bytes)? {
                match &chunk.kind {
                    b"JSON" if self.json.is_none() && (1..=MAXIMUM_GLB_METADATA_BYTES).contains(&chunk.length) => self.json = Some(chunk),
                    b"BIN\0" if self.bin.is_none() => self.bin = Some(chunk),
                    b"JSON" | b"BIN\0" => {
                        self.complete = true;
                        return Err("invalid-glb-scene-chunk-layout".into());
                    }
                    _ => {}
                }
            }
            if self.framing.next_range().is_none() && (self.json.is_none() || self.bin.is_none()) {
                self.complete = true;
                return Err("glb-scene-chunks-missing".into());
            }
            return Ok(None);
        }
        let bin = self.bin.ok_or("glb-scene-chunks-missing")?;
        self.complete = true;
        GlbTriangleScene::from_chunks(bytes, bin).map(Some)
    }
}

/// 📑️ The two admitted chunk spans required for triangle-scene planning.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub struct GlbSceneLayout { pub metadata: GlbChunk, pub bin: GlbChunk }

impl GlbSceneLayout {
    /// 📦️ Covers a needed BIN offset with one aligned, bounded source read.
    pub fn bin_page(&self, needed: Range<usize>, width: usize) -> Result<Range<usize>, &'static str> {
        let end = self.bin.offset.checked_add(self.bin.length).ok_or("invalid-glb-bin-extent")?;
        if width == 0 || needed.is_empty() || needed.start < self.bin.offset || needed.end > end {
            return Err("invalid-glb-bin-page-request");
        }
        let relative = needed.start - self.bin.offset;
        let start = needed.start - relative % width;
        Ok(start..start.saturating_add(width).min(end))
    }

    /// 📎️ Borrows just the available prefix of an accessor range from a received BIN page.
    pub fn page_prefix<'a>(&self, start: usize, bytes: &'a [u8], needed: Range<usize>) -> Result<&'a [u8], &'static str> {
        let end = self.bin.offset.checked_add(self.bin.length).ok_or("invalid-glb-bin-extent")?;
        let page_end = start.checked_add(bytes.len()).ok_or("invalid-glb-bin-page")?;
        if start < self.bin.offset || page_end > end || needed.is_empty() || needed.start < start
            || needed.start >= page_end || needed.end > end
        {
            return Err("invalid-glb-bin-page");
        }
        Ok(&bytes[needed.start - start..needed.end.min(page_end) - start])
    }
}

/// 📋️ Geometry summary for the selected glTF scene before assembly instancing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TriangleSceneSummary {
    pub faces: usize,
    pub non_surface_primitives: usize,
    pub has_materials: bool,
}

/// 🗂️ The selected scene's metadata and physical position/index spans.
/// Metadata is parsed once. The original BIN bytes stay in their document-owned source.
#[derive(semio_framework_value::RetireOwned)]
pub struct GlbTriangleScene {
    document: GltfDocument,
    spans: Vec<MeshAccessorRange>,
    roots: Vec<usize>,
    root_marks: Vec<u8>,
}

impl GlbTriangleScene {
    /// 📖️ Admits a JSON chunk and the BIN extent discovered in the same source.
    pub fn from_chunks(json: &[u8], bin: GlbChunk) -> Result<Self, String> {
        let document = read_bounded_metadata(json)?;
        let spans = accessor_spans(&document, bin, true)?;
        let roots = if let Some(scene) = document.scene.or_else(|| (!document.scenes.is_empty()).then_some(0)) {
            document.scenes.get(scene).ok_or("invalid-triangle-scene")?.nodes.clone()
        } else {
            let mut parentless = vec![true; document.nodes.len()];
            for node in &document.nodes {
                for child in &node.children {
                    *parentless.get_mut(*child).ok_or("invalid-triangle-scene-child")? = false;
                }
            }
            parentless.into_iter().enumerate().filter_map(|(index, root)| root.then_some(index)).collect()
        };
        if !document.nodes.is_empty() && roots.is_empty() && document.scenes.is_empty() {
            return Err("invalid-triangle-scene-roots".into());
        }
        Ok(Self { document, spans, roots, root_marks: Vec::new() })
    }

    /// 🧮️ Counts every emitted face in the same scene traversal the encoder will use.
    pub fn summary(&self) -> Result<TriangleSceneSummary, &'static str> {
        let mut reader = self.place([0.0; 3], [0.0, 0.0, 0.0, 1.0], [1.0; 3]);
        let mut faces = 0usize;
        while let Some(primitive) = reader.next_primitive()? {
            faces = faces.checked_add(primitive.triangle_count()).ok_or("triangle-scene-face-count-overflow")?;
        }
        Ok(TriangleSceneSummary {
            faces, non_surface_primitives: reader.state.non_surface_primitives, has_materials: !self.document.materials.is_empty(),
        })
    }

    /// 🧭️ Starts a fresh primitive traversal for one assembly pose.
    pub fn place(&self, translation: [f64; 3], rotation: [f64; 4], scale: [f64; 3]) -> SceneTriangles<'_> {
        SceneTriangles { scene: self, state: SceneTraversal::new(self.document.nodes.len(), translation, rotation, scale) }
    }

    /// 📦️ Moves the parsed scene into a traversal that can be retained across command turns.
    pub fn into_placed(self, translation: [f64; 3], rotation: [f64; 4], scale: [f64; 3]) -> OwnedSceneTriangles {
        let state = SceneTraversal::new(self.document.nodes.len(), translation, rotation, scale);
        OwnedSceneTriangles { scene: self, state, complete: false }
    }

    /// 📏️ Creates an empty workspace that can be prepared under a caller-owned Source effect.
    pub fn traversal_workspace(&self) -> SceneTraversalWorkspace { SceneTraversalWorkspace::new(self.document.nodes.len()) }

    /// 📦️ Moves this scene into a traversal using previously funded storage.
    pub fn into_placed_with_workspace(self, workspace: SceneTraversalWorkspace, translation: [f64; 3], rotation: [f64; 4], scale: [f64; 3]) -> Result<OwnedSceneTriangles, (Self, SceneTraversalWorkspace)> {
        if !workspace.is_ready() || workspace.nodes != self.document.nodes.len() { return Err((self, workspace)); }
        let SceneTraversalWorkspace { stack, visited, .. } = workspace;
        let state = SceneTraversal { translation, rotation, scale, roots_used: 0, implicit_meshes_used: 0, stack, visited, current: None, non_surface_primitives: 0 };
        Ok(OwnedSceneTriangles { scene: self, state, complete: false })
    }

    fn primitive_ranges(&self, mesh: usize, primitive: usize) -> &[MeshAccessorRange] {
        let key = (mesh, primitive);
        let start = self.spans.partition_point(|range| (range.mesh, range.primitive) < key);
        let count = self.spans[start..].partition_point(|range| (range.mesh, range.primitive) == key);
        &self.spans[start..start + count]
    }
}

#[derive(semio_framework_value::RetireOwned)]
struct NodeFrame { node: usize, world: Matrix, next_child: usize }

#[derive(semio_framework_value::RetireOwned)]
struct MeshInstance { index: usize, world: Matrix, next_primitive: usize }

/// ⏭️ One bounded traversal transition or one surface primitive.
pub enum SceneTriangleStep { Progress, Primitive(GlbTriangleCursor), Complete }

/// 🧺️ Separately funded DFS stack and visited-node storage, prepared before traversal.
#[derive(semio_framework_value::RetireOwned)]
pub struct SceneTraversalWorkspace { nodes: usize, phase: u8, stack: Vec<NodeFrame>, visited: Vec<u8> }

impl SceneTraversalWorkspace {
    fn new(nodes: usize) -> Self { Self { nodes, phase: 0, stack: Vec::new(), visited: Vec::new() } }
    /// 📏️ Quotes the fixed workspace slot before its empty owner is installed.
    pub fn birth_demand() -> semio_framework_value::RetirementDemand {
        semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<Option<Self>>(), depth: 1, ..Default::default() }
    }
    /// ✅️ Whether both bounded backing allocations and visited initialization are complete.
    pub fn is_ready(&self) -> bool { self.phase == 3 }

    /// 📏️ Quotes the next allocation or bounded initialization transition.
    pub fn next_demand(&self) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        use semio_framework_value::{RetirementDemand, ValueError};
        if self.is_ready() { return Ok(RetirementDemand::default()); }
        let metadata = std::mem::size_of::<usize>() + std::mem::size_of::<u8>();
        let capacity_bytes = match self.phase {
            0 => self.nodes,
            2 => self.nodes.min(MAXIMUM_NODE_DEPTH).checked_mul(std::mem::size_of::<NodeFrame>()).ok_or_else(|| ValueError::invariant("scene-workspace-capacity-overflow"))?,
            _ => 0,
        };
        Ok(RetirementDemand { copy_bytes: metadata + usize::from(self.phase == 1 && self.visited.len() < self.nodes), capacity_bytes, depth: 1, ..Default::default() })
    }

    /// ⏭️ Performs one paid allocation or a bounded visited initialization fragment.
    pub fn prepare_step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
        if self.is_ready() { return Ok(Default::default()); }
        let demand = self.next_demand()?;
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_depth < demand.depth || grant.maximum_copy_bytes < demand.copy_bytes || grant.maximum_capacity_bytes < demand.capacity_bytes { return Ok(Default::default()); }
        if !effect.performed(1)? { return Ok(Default::default()); }
        let metadata = std::mem::size_of::<usize>() + std::mem::size_of::<u8>();
        if self.phase == 1 {
            let count = (self.nodes - self.visited.len()).min(256).min(grant.maximum_copy_bytes - metadata);
            self.visited.resize(self.visited.len() + count, 0);
            if self.visited.len() == self.nodes { self.phase = 2; }
            return Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: metadata + count, ..Default::default() });
        }
        if demand.capacity_bytes != 0 && effect.actual().is_some() { return Err(ValueError::invariant("scene-workspace-allocation-marker-occupied")); }
        if demand.capacity_bytes != 0 { *effect.actual() = Some(0); }
        let actual = if self.phase == 0 {
            self.visited.try_reserve_exact(self.nodes).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "scene-visited-allocation"))?;
            self.phase = 1;
            self.visited.capacity()
        } else {
            self.stack.try_reserve_exact(self.nodes.min(MAXIMUM_NODE_DEPTH)).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "scene-stack-allocation"))?;
            self.phase = 3;
            self.stack.capacity().checked_mul(std::mem::size_of::<NodeFrame>()).ok_or_else(|| ValueError::invariant("scene-workspace-capacity-overflow"))?
        };
        if demand.capacity_bytes != 0 { *effect.actual() = Some(actual); }
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: metadata, retained_capacity_bytes: actual, ..Default::default() };
        if actual > grant.maximum_capacity_bytes { return Err(ValueError::invariant("scene-workspace-capacity-exceeded-grant").with_retained_progress(progress)); }
        Ok(progress)
    }
}

/// 🌲️ Iterates one borrowed scene depth first without collecting transformed geometry.
pub struct SceneTriangles<'a> { scene: &'a GlbTriangleScene, state: SceneTraversal }

impl SceneTriangles<'_> {
    /// 🔺️ Returns one surface primitive in scene order.
    pub fn next_primitive(&mut self) -> Result<Option<GlbTriangleCursor>, &'static str> {
        loop { match self.state.advance_one(self.scene)? { SceneTriangleStep::Progress => {}, SceneTriangleStep::Primitive(cursor) => return Ok(Some(cursor)), SceneTriangleStep::Complete => return Ok(None) } }
    }
}

/// 🧳️ An owned scene and resumable traversal that retire together.
#[derive(semio_framework_value::RetireOwned)]
pub struct OwnedSceneTriangles { scene: GlbTriangleScene, state: SceneTraversal, complete: bool }

/// ♻️ The completed traversal owner, to be retired by the initiating caller.
#[derive(semio_framework_value::RetireOwned)]
pub struct SceneTraversalRetirement { state: SceneTraversal }

impl OwnedSceneTriangles {
    /// 📏️ Quotes one node, stack, cursor or bookkeeping transition.
    pub fn advance_demand() -> semio_framework_value::RetirementDemand {
        semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<NodeFrame>() + std::mem::size_of::<Option<MeshInstance>>() + std::mem::size_of::<GlbTriangleCursor>() + 8 * std::mem::size_of::<usize>(), depth: 1, ..Default::default() }
    }

    /// 📦️ Quotes the fixed owner moves into or out of a prepared traversal.
    pub fn prepared_move_demand() -> semio_framework_value::RetirementDemand {
        semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<GlbTriangleScene>() + std::mem::size_of::<SceneTraversalWorkspace>() + std::mem::size_of::<Self>(), depth: 1, ..Default::default() }
    }

    /// ⏭️ Performs one node, primitive or completion transition.
    pub fn advance(&mut self) -> Result<SceneTriangleStep, &'static str> {
        if self.complete { return Ok(SceneTriangleStep::Complete); }
        let step = self.state.advance_one(&self.scene)?;
        if matches!(&step, SceneTriangleStep::Complete) { self.complete = true; }
        Ok(step)
    }

    /// 🔺️ Advances to one surface primitive in scene order.
    pub fn next_primitive(&mut self) -> Result<Option<GlbTriangleCursor>, &'static str> {
        loop { match self.advance()? { SceneTriangleStep::Progress => {}, SceneTriangleStep::Primitive(cursor) => return Ok(Some(cursor)), SceneTriangleStep::Complete => return Ok(None) } }
    }

    /// 📦️ Returns the scene and a separately owned traversal after complete iteration.
    pub fn finish(self) -> Result<(GlbTriangleScene, SceneTraversalRetirement), Self> {
        if !self.complete { return Err(self); }
        Ok((self.scene, SceneTraversalRetirement { state: self.state }))
    }
}

/// 🧮️ Counts one posed piece without discarding its reusable parsed scene.
#[derive(semio_framework_value::RetireOwned)]
pub struct OwnedPiecePreflight { traversal: OwnedSceneTriangles, faces: usize, pose_checked: bool }

impl OwnedPiecePreflight {
    /// 🌱️ Starts an owned traversal at the actual assembly pose.
    pub fn new(scene: GlbTriangleScene, translation: [f64; 3], rotation: [f64; 4], scale: [f64; 3]) -> Self {
        Self { traversal: scene.into_placed(translation, rotation, scale), faces: 0, pose_checked: false }
    }

    /// 📏️ Quotes the fixed owner moves into or out of a prepared preflight.
    pub fn prepared_move_demand() -> semio_framework_value::RetirementDemand {
        semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<GlbTriangleScene>() + std::mem::size_of::<SceneTraversalWorkspace>() + std::mem::size_of::<Self>(), depth: 1, ..Default::default() }
    }

    /// 🎟️ Starts preflight with storage already prepared by the caller.
    pub fn new_prepared(scene: GlbTriangleScene, workspace: SceneTraversalWorkspace, translation: [f64; 3], rotation: [f64; 4], scale: [f64; 3]) -> Result<Self, (GlbTriangleScene, SceneTraversalWorkspace)> {
        scene.into_placed_with_workspace(workspace, translation, rotation, scale).map(|traversal| Self { traversal, faces: 0, pose_checked: false })
    }

    /// 📏️ Quotes one traversal transition and its checked face-count update.
    pub fn advance_demand() -> semio_framework_value::RetirementDemand {
        let mut demand = OwnedSceneTriangles::advance_demand();
        demand.copy_bytes += std::mem::size_of::<usize>() + std::mem::size_of::<bool>();
        demand
    }

    /// ⏭️ Counts at most one primitive or advances one traversal transition.
    pub fn advance(&mut self) -> Result<bool, &'static str> {
        if !self.pose_checked {
            let state = &self.traversal.state;
            TrianglePlacement::new(IDENTITY, state.translation, state.rotation, state.scale)?;
            self.pose_checked = true;
            return Ok(false);
        }
        match self.traversal.advance()? {
            SceneTriangleStep::Progress => Ok(false),
            SceneTriangleStep::Primitive(cursor) => { self.faces = self.faces.checked_add(cursor.triangle_count()).ok_or("triangle-scene-face-count-overflow")?; Ok(false) },
            SceneTriangleStep::Complete => Ok(true),
        }
    }

    /// ✅️ Whether the scene traversal has reached its terminal state.
    pub fn is_complete(&self) -> bool { self.traversal.complete }

    /// 🧾️ Reads exact counts after the funded preflight has finished.
    pub fn summary(&self) -> Option<TriangleSceneSummary> {
        self.is_complete().then(|| TriangleSceneSummary {
            faces: self.faces,
            non_surface_primitives: self.traversal.state.non_surface_primitives,
            has_materials: !self.traversal.scene.document.materials.is_empty(),
        })
    }

    /// 📦️ Returns the reusable scene, exact piece summary and traversal retirement owner.
    pub fn finish(self) -> Result<(GlbTriangleScene, TriangleSceneSummary, SceneTraversalRetirement), Self> {
        if !self.is_complete() { return Err(self); }
        let summary = TriangleSceneSummary { faces: self.faces, non_surface_primitives: self.traversal.state.non_surface_primitives, has_materials: !self.traversal.scene.document.materials.is_empty() };
        let OwnedSceneTriangles { scene, state, .. } = self.traversal;
        Ok((scene, summary, SceneTraversalRetirement { state }))
    }
}

/// 🧾️ Exact face and loss counts across ordered assembly pieces.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StlAssemblyCount { pub pieces: usize, pub faces: u32, pub non_surface_primitives: usize, pub has_materials: bool }

impl StlAssemblyCount {
    /// ➕️ Adds one piece atomically, refusing counts outside binary STL capacity.
    pub fn add(&mut self, summary: TriangleSceneSummary) -> Result<(), &'static str> {
        let pieces = self.pieces.checked_add(1).ok_or("stl-piece-count-overflow")?;
        let faces = self.faces.checked_add(u32::try_from(summary.faces).map_err(|_| "stl-face-count-overflow")?).ok_or("stl-face-count-overflow")?;
        let non_surface = self.non_surface_primitives.checked_add(summary.non_surface_primitives).ok_or("stl-loss-count-overflow")?;
        *self = Self { pieces, faces, non_surface_primitives: non_surface, has_materials: self.has_materials || summary.has_materials };
        Ok(())
    }

    /// 📏️ Exact binary STL byte length for the accumulated faces.
    pub fn stl_bytes(&self) -> u64 { 84 + 50 * u64::from(self.faces) }
}

#[derive(semio_framework_value::RetireOwned)]
struct SceneTraversal {
    translation: [f64; 3],
    rotation: [f64; 4],
    scale: [f64; 3],
    roots_used: usize,
    implicit_meshes_used: usize,
    stack: Vec<NodeFrame>,
    visited: Vec<u8>,
    current: Option<MeshInstance>,
    non_surface_primitives: usize,
}

impl SceneTraversal {
    fn new(nodes: usize, translation: [f64; 3], rotation: [f64; 4], scale: [f64; 3]) -> Self {
        Self {
            translation, rotation, scale, roots_used: 0, implicit_meshes_used: 0,
            stack: Vec::with_capacity(nodes.min(MAXIMUM_NODE_DEPTH)), visited: vec![0; nodes], current: None, non_surface_primitives: 0,
        }
    }

    fn open_node(&mut self, scene: &GlbTriangleScene, index: usize, parent: Matrix) -> Result<Option<MeshInstance>, &'static str> {
        let visited = self.visited.get_mut(index).ok_or("invalid-triangle-scene-node")?;
        if *visited != 0 { return Err("triangle-scene-node-repeated"); }
        if self.stack.len() >= MAXIMUM_NODE_DEPTH { return Err("triangle-scene-depth-exceeded"); }
        let node = scene.document.nodes.get(index).ok_or("invalid-triangle-scene-node")?;
        let local = node.matrix.unwrap_or_else(|| compose(
            node.translation.unwrap_or_default(), node.rotation.unwrap_or([0.0, 0.0, 0.0, 1.0]), node.scale.unwrap_or([1.0; 3]),
        ));
        let world = multiply(&parent, &local);
        if !world.iter().all(|value| value.is_finite()) { return Err("invalid-triangle-scene-transform"); }
        if self.stack.len() == self.stack.capacity() { return Err("triangle-scene-stack-unprepared"); }
        self.stack.push(NodeFrame { node: index, world, next_child: 0 });
        *visited = 1;
        Ok(node.mesh.map(|index| MeshInstance { index, world, next_primitive: 0 }))
    }

    fn advance_one(&mut self, scene: &GlbTriangleScene) -> Result<SceneTriangleStep, &'static str> {
        if let Some(instance) = self.current.as_mut() {
            let mesh = scene.document.meshes.get(instance.index).ok_or("invalid-triangle-scene-mesh")?;
            let index = instance.next_primitive;
            let Some(primitive) = mesh.primitives.get(index) else { self.current = None; return Ok(SceneTriangleStep::Progress); };
            instance.next_primitive += 1;
            let mode = primitive.mode.unwrap_or(4);
            if mode == 2 || mode > 6 { return Err("unsupported-triangle-mode"); }
            if !matches!(mode, 4..=6) {
                self.non_surface_primitives = self.non_surface_primitives.checked_add(1).ok_or("triangle-scene-primitive-count-overflow")?;
                return Ok(SceneTriangleStep::Progress);
            }
            let ranges = scene.primitive_ranges(instance.index, index);
            let position = ranges.iter().find(|range| range.semantic == "POSITION").ok_or("invalid-triangle-scene-position")?;
            let indices = ranges.iter().find(|range| range.semantic == "INDICES");
            let placement = TrianglePlacement::new(instance.world, self.translation, self.rotation, self.scale)?;
            return GlbTriangleCursor::new(position, indices, mode as u32, placement).map(SceneTriangleStep::Primitive);
        }
        if scene.document.nodes.is_empty() {
            let index = self.implicit_meshes_used;
            if index >= scene.document.meshes.len() { return Ok(SceneTriangleStep::Complete); }
            self.implicit_meshes_used += 1;
            self.current = Some(MeshInstance { index, world: IDENTITY, next_primitive: 0 });
            return Ok(SceneTriangleStep::Progress);
        }
        let (index, parent) = if let Some(frame) = self.stack.last_mut() {
            let children = &scene.document.nodes[frame.node].children;
            let Some(child) = children.get(frame.next_child).copied() else { self.stack.pop(); return Ok(SceneTriangleStep::Progress); };
            frame.next_child += 1;
            (child, frame.world)
        } else {
            let Some(root) = scene.roots.get(self.roots_used).copied() else { return Ok(SceneTriangleStep::Complete); };
            self.roots_used += 1;
            (root, IDENTITY)
        };
        self.current = self.open_node(scene, index, parent)?;
        Ok(SceneTriangleStep::Progress)
    }

}


#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn point(row: &Value) -> [f64; 3] {
        std::array::from_fn(|axis| row[axis].as_f64().unwrap())
    }

    fn source(fixture: &Value) -> Vec<u8> {
        let mut json = serde_json::to_vec(&fixture["document"]).unwrap();
        let padded = json.len().next_multiple_of(4);
        json.resize(padded, b' ');
        let mut bin = Vec::new();
        for row in fixture["positions"].as_array().unwrap() {
            for axis in point(row) {
                bin.extend((axis as f32).to_le_bytes());
            }
        }
        for index in fixture["indices"].as_array().unwrap() {
            bin.extend((index.as_u64().unwrap() as u16).to_le_bytes());
        }
        bin.resize(bin.len().next_multiple_of(4), 0);
        let mut out = b"glTF".to_vec();
        out.extend(2u32.to_le_bytes());
        out.extend(((28 + json.len() + bin.len()) as u32).to_le_bytes());
        out.extend((json.len() as u32).to_le_bytes());
        out.extend(b"JSON");
        out.extend(json);
        out.extend((bin.len() as u32).to_le_bytes());
        out.extend(b"BIN\0");
        out.extend(bin);
        out
    }

    #[test]
    fn scene_pages_follow_default_scene_hierarchy_and_count_reused_meshes() {
        let fixture: Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/glb-triangle-scene.json")).unwrap();
        let bytes = source(&fixture);
        let mut scan = GlbSceneScan::new(bytes.len()).unwrap();
        let mut outcome = None;
        let mut requested = Vec::new();
        while let Some(range) = scan.next_range() {
            assert!(scan.accept(range.start + 1, &bytes[range.clone()]).is_err());
            outcome = scan.accept(range.start, &bytes[range.clone()]).unwrap();
            requested.push(range);
        }
        let scene = outcome.expect("complete metadata scan");
        assert_eq!(requested.len(), 4);
        assert!(requested.iter().all(|range| range.end <= bytes.len() - 44));
        let want = &fixture["summary"];
        assert_eq!(scene.summary().unwrap(), TriangleSceneSummary {
            faces: want["faces"].as_u64().unwrap() as usize,
            non_surface_primitives: want["non_surface_primitives"].as_u64().unwrap() as usize,
            has_materials: want["has_materials"].as_bool().unwrap(),
        });
        let mut reader = scene.place(point(&fixture["translation"]), [0.0, 0.0, 0.0, 1.0], [1.0; 3]);
        let mut actual = Vec::new();
        while let Some(mut cursor) = reader.next_primitive().unwrap() {
            while let Some(range) = cursor.next_range() {
                let stop = range.end.min(range.start + 1);
                let (_, face) = cursor.advance(range.start, &bytes[range.start..stop]).unwrap();
                actual.extend(face);
            }
        }
        let expected: Vec<[[f64; 3]; 3]> = fixture["faces"].as_array().unwrap().iter().map(|face| {
            std::array::from_fn(|index| point(&face[index]))
        }).collect::<Vec<_>>();
        assert_eq!(actual, expected);

        let mut reader = scene.into_placed(point(&fixture["translation"]), [0.0, 0.0, 0.0, 1.0], [1.0; 3]);
        let mut pump = crate::glb_stl_pump::StreamingStlPump::new(expected.len() as u32, 1000.0).unwrap();
        let mut stl = Vec::new();
        loop {
            if pump.has_output() {
                let mut page = [0; 17];
                let length = pump.drain(&mut page);
                stl.extend_from_slice(&page[..length]);
            } else if pump.needs_primitive() {
                let Some(primitive) = reader.next_primitive().unwrap() else { break; };
                pump.begin_primitive(primitive).unwrap();
            } else if let Some(range) = pump.next_range() {
                let stop = range.end.min(range.start + 2);
                pump.advance(range.start, &bytes[range.start..stop]).unwrap();
            } else {
                break;
            }
        }
        pump.finish().unwrap();
        let mesh = stl_io::read_stl(&mut std::io::Cursor::new(stl)).unwrap();
        assert_eq!(mesh.faces.len(), expected.len());
        for (face, expected) in mesh.faces.iter().zip(expected) {
            for (index, point) in face.vertices.iter().zip(expected) {
                let actual = mesh.vertices[*index];
                for axis in 0..3 {
                    assert_eq!(actual[axis], (point[axis] * 1000.0) as f32);
                }
            }
        }
    }
    #[test]
    fn workspace_prepares_under_source_and_returns_retirement_owner() {
        use semio_framework_job::{OriginalJobFixtureCaller, OperationId, Generation, close_original_effect_step};
        use semio_framework_value::{RetainedCloneGrant, retirement::controlled::ControlledRetirement};
        fn now() -> Option<u64> { Some(1000) }
        let stock = RetainedCloneGrant { maximum_items: 65536, maximum_copy_bytes: 134217728, maximum_capacity_bytes: 268435456, maximum_release_bytes: 536870912, maximum_depth: 4096 };
        let fixture: Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/glb-triangle-scene.json")).unwrap();
        let bytes = source(&fixture);
        let mut scan = GlbSceneScan::new(bytes.len()).unwrap();
        let mut scene = None;
        while let Some(range) = scan.next_range() { scene = scan.accept(range.start, &bytes[range.clone()]).unwrap(); }
        let scene = scene.unwrap();
        let mut workspace = scene.traversal_workspace();
        let mut parent = OriginalJobFixtureCaller::admit(OperationId(840), Generation(1), stock, now, 1500, 100000);
        let mut cx = parent.lend_context();
        let denied = RetainedCloneGrant { maximum_capacity_bytes: 0, ..cx.retained_grant() };
        let progress = cx.with_retained_loan(denied, |cx| {
            let grant = cx.retained_grant();
            let (result, work) = cx.with_original_source_effect(grant, |_, effect| workspace.prepare_step(effect))?.unwrap();
            cx.consume_work(work);
            let progress = result?;
            cx.consume_retained(progress)?;
            Ok::<_, semio_framework_job::OriginalTurnFailure>(progress)
        }).unwrap();
        assert_eq!(progress, Default::default());
        assert!(!workspace.is_ready());
        for _ in 0..65536 {
            if workspace.is_ready() { break; }
            let grant = cx.retained_grant();
            let (result, work) = cx.with_original_source_effect(grant, |_, effect| workspace.prepare_step(effect)).unwrap().unwrap();
            cx.consume_work(work);
            cx.consume_retained(result.unwrap()).unwrap();
        }
        assert!(workspace.is_ready());
        let mut plan = match OwnedPiecePreflight::new_prepared(scene, workspace, [0.0;3], [0.0,0.0,0.0,1.0], [1.0;3]) { Ok(plan) => plan, Err(_) => panic!("prepared workspace refused") };
        while !plan.is_complete() { plan.advance().unwrap(); }
        let (scene, summary, retired) = match plan.finish() { Ok(value) => value, Err(_) => panic!("preflight did not finish") };
        assert_eq!(summary.faces, 2);
        let mut owners = ControlledRetirement::new((scene, retired)).unwrap_or_else(|_| panic!("scene owners unsupported"));
        for _ in 0..65536 {
            if owners.terminal_is_empty() { break; }
            let body = cx.retained_grant().maximum_copy_bytes;
            let demand = owners.next_demand(body).unwrap();
            close_original_effect_step(&mut cx, demand, |effect| owners.step(body, effect)).unwrap();
        }
        assert!(owners.terminal_is_empty());
        drop(cx);
        parent.retire(stock);
    }

    #[test]
    fn owned_piece_plan_counts_and_returns_scene_for_each_pose() {
        let source_fixture: Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/glb-triangle-scene.json")).unwrap();
        let fixture: Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/stl-multi-piece-plan.json")).unwrap();
        let bytes = source(&source_fixture);
        let mut scan = GlbSceneScan::new(bytes.len()).unwrap();
        let mut scene = None;
        while let Some(range) = scan.next_range() { scene = scan.accept(range.start, &bytes[range.clone()]).unwrap(); }
        let mut scene = scene.unwrap();
        let (independent, _, _) = gltf::import_slice(&bytes).unwrap();
        let mut nodes: Vec<_> = independent.default_scene().unwrap().nodes().collect();
        let mut independent_faces = 0;
        let mut independent_non_surface = 0;
        while let Some(node) = nodes.pop() {
            nodes.extend(node.children());
            if let Some(mesh) = node.mesh() {
                for primitive in mesh.primitives() {
                    if primitive.mode() == gltf::mesh::Mode::Triangles {
                        independent_faces += primitive.indices().unwrap().count() / 3;
                    } else { independent_non_surface += 1; }
                }
            }
        }
        let mut total = StlAssemblyCount::default();
        for piece in fixture["pieces"].as_array().unwrap() {
            let translation = point(&piece["translation"]);
            let scale = point(&piece["scale"]);
            let rotation = std::array::from_fn(|i| piece["rotation"][i].as_f64().unwrap());
            let plan = OwnedPiecePreflight::new(scene, translation, rotation, scale);
            let mut plan = match plan.finish() { Err(plan) => plan, Ok(_) => panic!("unfinished preflight returned its scene") };
            while !plan.is_complete() { plan.advance().unwrap(); }
            let (recovered, summary, retired) = match plan.finish() { Ok(value) => value, Err(_) => panic!("completed preflight did not return scene") };
            assert_eq!(summary.faces, piece["faces"].as_u64().unwrap() as usize);
            assert_eq!((summary.faces, summary.non_surface_primitives), (independent_faces, independent_non_surface));
            assert_eq!(summary.non_surface_primitives, piece["nonSurface"].as_u64().unwrap() as usize);
            assert_eq!(summary.has_materials, piece["materials"].as_bool().unwrap());
            total.add(summary).unwrap();
            drop(retired);
            let mut traversal = recovered.into_placed(translation, rotation, scale);
            let mut faces = 0;
            while let Some(cursor) = traversal.next_primitive().unwrap() { faces += cursor.triangle_count(); }
            assert_eq!(faces, summary.faces);
            let (recovered, retired) = match traversal.finish() { Ok(value) => value, Err(_) => panic!("completed traversal did not return scene") };
            drop(retired);
            scene = recovered;
        }
        let expected = &fixture["total"];
        assert_eq!(total.pieces, expected["pieces"].as_u64().unwrap() as usize);
        assert_eq!(u64::from(total.faces), expected["faces"].as_u64().unwrap());
        assert_eq!(total.non_surface_primitives, expected["nonSurface"].as_u64().unwrap() as usize);
        assert_eq!(total.has_materials, expected["materials"].as_bool().unwrap());
        assert_eq!(total.stl_bytes(), expected["stlBytes"].as_u64().unwrap());
        let mut saturated = StlAssemblyCount { faces: u32::MAX, ..Default::default() };
        let before = saturated;
        assert!(saturated.add(TriangleSceneSummary { faces: 1, non_surface_primitives: 0, has_materials: true }).is_err());
        assert_eq!(saturated, before);
        let mut invalid_pose = OwnedPiecePreflight::new(scene, [f64::NAN, 0.0, 0.0], [0.0,0.0,0.0,1.0], [1.0;3]);
        assert!(invalid_pose.advance().is_err());
    }

}


#[cfg(test)]
#[test]
fn bin_page_windows_allow_component_fragments_without_reading_other_chunks() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/glb-bin-pages.json")).unwrap();
    let number = |value: &serde_json::Value| value.as_u64().unwrap() as usize;
    let layout = GlbSceneLayout {
        metadata: GlbChunk { kind: *b"JSON", offset: 20, length: 76 },
        bin: GlbChunk { kind: *b"BIN\0", offset: number(&law["binOffset"]), length: number(&law["binLength"]) },
    };
    for row in law["cases"].as_array().unwrap() {
        let at = number(&row["start"]);
        let need = at..at + number(&row["length"]);
        let page = layout.bin_page(need.clone(), number(&row["width"]));
        if row["pageStart"].is_null() {
            assert!(page.is_err(), "{row}");
            continue;
        }
        let page = page.unwrap();
        assert_eq!(page.start, number(&row["pageStart"]), "{row}");
        assert_eq!(page.end, number(&row["pageEnd"]), "{row}");
        let bytes = vec![0; page.len()];
        assert_eq!(layout.page_prefix(page.start, &bytes, need).unwrap().len(), number(&row["prefix"]), "{row}");
    }
}

#[path = "🧰️glb-scene-prepare.rs"]
pub mod prepare;
