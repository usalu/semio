//! 🔒️ Face support stages: the supports that act on one face of a solid walk the boundary triangles of the meshed face, restrain every node on it and lump the distributed spring onto the nodes. See [`super`].

use super::load_application_stages::FaceWalk;
use super::*;

impl Fem3dNumericalChild {
    /// 🔎️ Finds the meshed solid of the face support and refuses a face the solid does not have.
    pub(super) fn step_support_face_solid(&mut self, doc: &Fem3dSnapshot) -> Result<bool, Fem3dNumericalFailure> {
        let support = doc.supports.get(self.support_cursor).ok_or_else(|| b"fem3d.numerical-support".to_vec())?;
        let meshed = self.meshed_solids.get(self.load_solid_cursor).ok_or_else(|| b"fem3d.numerical-face-support-solid".to_vec())?;
        let Some(solid) = doc.solids.get(meshed.solid_index).filter(|solid| solid.id == support.face.solid_id) else {
            self.load_solid_cursor += 1;
            return Ok(false);
        };
        if support.fixed.len() > 6 {
            return Err((b"fem3d.numerical-support-dof-capacity".to_vec()).into());
        }
        if support.face.index >= 2 + semio_s_artifact_fem_3d_engine::fem3d_engine::meshing::solid_footprint_edges(solid).len() {
            return Err((b"fem3d.numerical-face-support-face".to_vec()).into());
        }
        self.stage = Fem3dNumericalStage::SupportFaceCount;
        Ok(false)
    }

    /// 📏️ First pass over the face: the area every node of it represents, a third of each adjacent boundary triangle.
    pub(super) fn step_support_face_count(&mut self, doc: &Fem3dSnapshot) -> Result<bool, Fem3dNumericalFailure> {
        let support = doc.supports.get(self.support_cursor).ok_or_else(|| b"fem3d.numerical-support".to_vec())?;
        let stamp = self.support_cursor as u32 + 1;
        match self.walk_face(doc, support.face.index)? {
            FaceWalk::Done => {
                if self.face_nodes == 0 {
                    return Err((b"fem3d.numerical-face-support-face".to_vec()).into());
                }
                self.stage = Fem3dNumericalStage::SupportFaceAdmit;
            }
            FaceWalk::Moved => {}
            FaceWalk::Corner { node, share } => {
                let values = self.node_values.get_mut(node).ok_or_else(|| b"fem3d.numerical-face-support-node-values".to_vec())?;
                if values.face_stamp != stamp {
                    values.face_stamp = stamp;
                    values.face_area = 0.0;
                    self.face_nodes += 1;
                }
                values.face_area += share;
            }
        }
        Ok(false)
    }

    /// 🎟️ Admits the model slots of the restrained nodes and of their springs, next to what the supports after this one still need.
    pub(super) fn step_support_face_admit(&mut self, doc: &Fem3dSnapshot, context: &mut StepContext<'_>) -> Result<bool, Fem3dNumericalFailure> {
        let support = doc.supports.get(self.support_cursor).ok_or_else(|| b"fem3d.numerical-support".to_vec())?;
        let later = doc.supports.get(self.support_cursor + 1..).unwrap_or_default();
        let later_points = later.iter().filter(|support| support.face.is_none()).count();
        let later_springs = later.iter().filter(|support| support.face.is_none()).map(|support| support.spring.stiffnesses().iter().filter(|(_, _, stiffness)| *stiffness > 0.0).count()).sum::<usize>();
        let springs = [support.spring.tx, support.spring.ty, support.spring.tz].into_iter().filter(|stiffness| *stiffness > 0.0).count();
        let restrained = if support.fixed.is_empty() { 0 } else { self.face_nodes };
        let model = self.model.as_mut().ok_or_else(|| b"fem3d.numerical-model-owner".to_vec())?;
        let elements = model.elements_len().saturating_add(self.face_nodes.saturating_mul(springs)).saturating_add(later_springs);
        if elements > MAXIMUM_ANALYSIS_ELEMENTS {
            return Err((b"fem3d.numerical-spring-capacity".to_vec()).into());
        }
        let supports = model.supports_len().saturating_add(restrained).saturating_add(later_points);
        let supports_ready = model.admit_support_in(supports, context).map_err(|_| b"fem3d.numerical-face-support-capacity".to_vec())?.complete;
        let elements_ready = model.admit_element_in(elements, context).map_err(|_| b"fem3d.numerical-spring-admission".to_vec())?.complete;
        if supports_ready && elements_ready {
            self.load_triangle_cursor = 0;
            self.load_vertex_cursor = 0;
            self.point_cursor = 0;
            self.tet_phase = 0;
            self.stage = Fem3dNumericalStage::SupportFaceEmit;
        }
        Ok(false)
    }

    /// 🔒️ Second pass over the face: one restraint and one lumped ground spring per distinct node, `k` times the area the node represents, named `{support}_k{tx|ty|tz}_{node}` as the cold bridge names them.
    pub(super) fn step_support_face_emit(&mut self, doc: &Fem3dSnapshot) -> Result<bool, Fem3dNumericalFailure> {
        let support = doc.supports.get(self.support_cursor).ok_or_else(|| b"fem3d.numerical-support".to_vec())?;
        let stamp = self.support_cursor as u32 + 1;
        match self.walk_face(doc, support.face.index)? {
            FaceWalk::Done => {
                self.begin_face_walk();
                self.support_cursor += 1;
                self.stage = Fem3dNumericalStage::SupportDofReserve;
            }
            FaceWalk::Moved => {}
            FaceWalk::Corner { node, .. } => {
                let values = self.node_values.get_mut(node).ok_or_else(|| b"fem3d.numerical-face-support-node-values".to_vec())?;
                if values.face_emitted == stamp {
                    return Ok(false);
                }
                values.face_emitted = stamp;
                let area = values.face_area;
                let node_id = self.analysis_node_ids.get(node).ok_or_else(|| b"fem3d.numerical-face-support-node".to_vec())?.clone();
                let model = self.model.as_mut().ok_or_else(|| b"fem3d.numerical-model-owner".to_vec())?;
                if !support.fixed.is_empty() {
                    let mut restraint = MountedAnalysisSupport::new(node_id.clone());
                    for dof in &support.fixed {
                        restraint.push_fixed(Dof::from(*dof)).map_err(|_| b"fem3d.numerical-support-dof-slot".to_vec())?;
                    }
                    model.push_support(restraint).map_err(|_| b"fem3d.numerical-support-slot".to_vec())?;
                }
                for (suffix, dof, stiffness) in [("tx", Dof::Tx, support.spring.tx), ("ty", Dof::Ty, support.spring.ty), ("tz", Dof::Tz, support.spring.tz)] {
                    if stiffness > 0.0 && area > 0.0 {
                        let id = format!("{}_k{suffix}_{node_id}", support.id);
                        if id.len() > INPUT_BYTES {
                            return Err((b"fem3d.numerical-spring-id".to_vec()).into());
                        }
                        model.push_element(semio_s_fem_model::GroundSpring::new(id, node_id.clone(), dof, stiffness * area).into()).map_err(|_| b"fem3d.numerical-spring-slot".to_vec())?;
                    }
                }
            }
        }
        Ok(false)
    }
}
