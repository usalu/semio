//! 🎨️ Picked edges of a solid: finding the edge a drawn line stands for, and what a fillet or chamfer of a set of edges
//! allows before it is built. The blend itself is [`BrepOperation::FilletEdges`] or [`BrepOperation::ChamferEdges`].

use super::*;
use semio_framework_3d_brep_offset::blend::{blend_allowance, borders_outline, drawn_distance, tangent_chain};
pub use semio_framework_3d_brep_offset::blend::{BlendReason, BlendShape, EdgeBlendAnalysis, EdgeBlendPoint, EdgeBlendRefusal};

impl Brep {
    /// 🔎️ The edge of `solid` that the drawn polyline `line` stands for: the nearest one, none beyond the drawing precision.
    pub fn drawn_edge_sync(&mut self, solid: &GeometryHandle, line: &[EVec3]) -> Result<Option<GeometryHandle>, BrepError> {
        let line: Vec<Pnt3> = line.iter().copied().map(pnt).collect();
        let mut best: Option<(f64, GeometryHandle)> = None;
        for handle in self.deconstruct_sync(solid)?.edges {
            let Some(apart) = drawn_distance(&self.native.body, self.native.edge_id(&handle)?, &line) else { continue };
            if best.as_ref().is_none_or(|(held, _)| apart < *held) {
                best = Some((apart, handle));
            }
        }
        Ok(best.map(|(_, handle)| handle))
    }

    /// 🔲️ The edges of `solid` that border the flat face drawn with the closed outline `ring`.
    pub fn edges_around_sync(&mut self, solid: &GeometryHandle, ring: &[EVec3]) -> Result<Vec<GeometryHandle>, BrepError> {
        let corners: Vec<Pnt3> = ring.iter().copied().map(pnt).collect();
        let mut around = Vec::new();
        for handle in self.deconstruct_sync(solid)?.edges {
            if borders_outline(&self.native.body, self.native.edge_id(&handle)?, &corners) {
                around.push(handle);
            }
        }
        Ok(around)
    }

    /// 🟨️ The face of `solid` whose every edge borders the flat closed outline `ring`.
    pub fn drawn_face_sync(&mut self, solid: &GeometryHandle, ring: &[EVec3]) -> Result<Option<GeometryHandle>, BrepError> {
        let around = self.edges_around_sync(solid, ring)?.iter().map(|edge| self.native.edge_id(edge)).collect::<Result<std::collections::HashSet<_>, _>>()?;
        for handle in self.deconstruct_sync(solid)?.faces {
            let body = &self.native.body;
            let edges: Vec<_> = body.face_coedges(self.native.face_id(&handle)?).into_iter().filter_map(|coedge| body.coedges.get(coedge).map(|coedge| coedge.edge)).collect();
            if !edges.is_empty() && edges.iter().all(|edge| around.contains(edge)) {
                return Ok(Some(handle));
            }
        }
        Ok(None)
    }

    /// 🔗️ `edges` of `solid` followed by every sharp edge that runs tangentially out of them.
    pub fn tangent_chain_sync(&mut self, solid: &GeometryHandle, edges: &[GeometryHandle]) -> Result<Vec<GeometryHandle>, BrepError> {
        let picked = edges.iter().map(|edge| self.native.edge_id(edge)).collect::<Result<Vec<_>, _>>()?;
        let (chain, added) = tangent_chain(&self.native.body, self.native.solid_id(solid)?, &picked).map_err(|error| BrepError::InvalidInput(error.to_string()))?;
        let mut out = edges.to_vec();
        if added > 0 {
            for handle in self.deconstruct_sync(solid)?.edges {
                let id = self.native.edge_id(&handle)?;
                if chain.contains(&id) && !picked.contains(&id) {
                    out.push(handle);
                }
            }
        }
        Ok(out)
    }

    /// 🧭️ What a blend of `edges` of `solid` allows, or why they cannot be blended. Nothing is built.
    pub fn edge_blend_sync(&self, solid: &GeometryHandle, edges: &[GeometryHandle], shape: BlendShape) -> Result<EdgeBlendAnalysis, EdgeBlendRefusal> {
        let gone = |edge| EdgeBlendRefusal { reason: BlendReason::EdgeGone, edge };
        let id = self.native.solid_id(solid).map_err(|_| gone(None))?;
        let ids = edges.iter().enumerate().map(|(index, edge)| self.native.edge_id(edge).map_err(|_| gone(Some(index)))).collect::<Result<Vec<_>, _>>()?;
        blend_allowance(&self.native.body, id, &ids, shape)
    }
}
