//! 🏷️ The source layers a decoded mesh keeps, so a drawing can group its faces and authored edges by them.

/// 🧵️ A run of the mesh edge table with one source layer and one origin: `authored` edges are source line primitives, the others creases and borders the decoder derived from triangles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct World3dEdgeLayer {
    pub first_edge: u32,
    pub edge_count: u32,
    pub layer: u16,
    pub authored: bool,
}

impl World3dEdgeLayer {
    /// ➕️ Appends the next edge of the table to `ranges`, growing the last run when layer and origin match.
    pub fn record(ranges: &mut Vec<Self>, edge: u32, layer: u16, authored: bool) {
        match ranges.last_mut().filter(|range| range.layer == layer && range.authored == authored && range.first_edge + range.edge_count == edge) {
            Some(range) => range.edge_count += 1,
            None => ranges.push(Self { first_edge: edge, edge_count: 1, layer, authored }),
        }
    }
}

/// 🗂️ Distinct layer names in order of first appearance, one index and one node instance per primitive range and the edge runs ordered by first edge. The empty name is the unnamed layer.
#[derive(Clone, Debug, Default)]
pub struct World3dSourceLayers {
    pub names: Vec<String>,
    pub primitives: Vec<u16>,
    pub nodes: Vec<u16>,
    pub edges: Vec<World3dEdgeLayer>,
}

impl World3dSourceLayers {
    /// 🔤️ The name at a layer index, empty for the unnamed layer.
    pub fn name(&self, layer: u16) -> &str {
        self.names.get(usize::from(layer)).map_or("", String::as_str)
    }

    /// 🔺️ The layer name of the primitive range at `primitive`, empty for the unnamed layer.
    pub fn primitive_layer(&self, primitive: usize) -> &str {
        self.primitives.get(primitive).map_or("", |&layer| self.name(layer))
    }

    /// 🌳️ The node instance of the primitive range at `primitive`: ranges of one instance share their welded surface.
    pub fn primitive_node(&self, primitive: usize) -> u16 {
        self.nodes.get(primitive).copied().unwrap_or(0)
    }

    /// 🔎️ The run holding one edge of the mesh edge table, `None` when the decoder recorded none for it.
    pub fn edge_range(&self, edge: u32) -> Option<&World3dEdgeLayer> {
        let range = self.edges.get(self.edges.partition_point(|range| range.first_edge <= edge).checked_sub(1)?)?;
        (edge - range.first_edge < range.edge_count).then_some(range)
    }

    /// 📏️ The layer name of one edge of the mesh edge table, `None` when the decoder recorded no run for it.
    pub fn edge_layer(&self, edge: u32) -> Option<&str> {
        self.edge_range(edge).map(|range| self.name(range.layer))
    }

    /// ✒️ The runs of authored source line primitives, without derived creases.
    pub fn authored_edges(&self) -> impl Iterator<Item = &World3dEdgeLayer> {
        self.edges.iter().filter(|range| range.authored)
    }

    /// 🧹️ Releases one retained entry per call.
    pub fn close_step(&mut self) -> bool {
        self.names.pop().is_none() && self.primitives.pop().is_none() && self.nodes.pop().is_none() && self.edges.pop().is_none()
    }

    /// 🧾️ Exact terminal witness.
    pub fn is_empty(&self) -> bool {
        self.names.is_empty() && self.primitives.is_empty() && self.nodes.is_empty() && self.edges.is_empty()
    }
}

#[cfg(test)]
#[path = "../🧪️tests/🔬️source-layers/🦀️.rs"]
mod tests;
