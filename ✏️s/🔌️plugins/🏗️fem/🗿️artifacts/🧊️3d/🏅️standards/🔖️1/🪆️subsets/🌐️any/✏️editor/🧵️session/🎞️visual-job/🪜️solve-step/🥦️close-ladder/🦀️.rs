//! 🥦️ Close ladder: the numerical child terminal check, close rung and interactive close step. See [`super`].

use super::*;

//#region 📦️PageVisualJob
impl Fem3dNumericalChild {
    pub fn terminal_is_empty(&self) -> bool {
        self.close_lane > 22
            && self.model.is_none()
            && self.pending_support.is_none()
            && self.pending_element.is_none()
            && self.pending_tet.is_none()
            && self.pending_node_id.is_none()
            && self.mesh.is_none()
            && self.assembly_build.is_none()
            && self.assembly.is_none()
            && self.csr_build.is_none()
            && self.pcg_build.is_none()
            && self.rejected_pcg_matrix.is_none()
            && self.rejected_pcg_rhs.is_none()
            && self.pcg.is_none()
            && self.modal_build.is_none()
            && self.ldlt.is_none()
            && self.subspace.is_none()
            && self.modal_mass.is_none()
            && self.buckling_secondary.is_none()
            && self.solid_domain.is_none()
            && self.analysis_node_ids.terminal_is_empty()
            && self.node_values.terminal_is_empty()
            && self.meshed_solids.terminal_is_empty()
            && self.solid_points.terminal_is_empty()
            && self.solid_tris.terminal_is_empty()
            && self.solid_node_analysis_indices.terminal_is_empty()
            && self.equation_values.terminal_is_empty()
            && self.modal_free_mass.terminal_is_empty()
    }

    fn close_rung((terminal, copied_items, released_bytes): (bool, usize, usize)) -> (bool, RetainedCloneProgress) {
        (terminal, RetainedCloneProgress { copied_items, released_bytes, ..Default::default() })
    }

    /// 🏃️ Most context-free close rungs one close turn runs back to back while it still holds release bytes, fuel and wall budget: every rung stays one owner item or backing under the same grant, the turn just no longer stops after the first one. The turn reports the first rung's item and the summed released bytes, so it still fits its grant.
    const CLOSE_RUNGS_PER_TURN: usize = 65_536;

    /// 🧹️ One close turn: the context-free rungs repeat inside the turn under the remaining release grant, the rungs that borrow the turn's context (child jobs) stay one per turn.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>, grant: RetainedCloneGrant) -> Result<(bool, RetainedCloneProgress), semio_framework_job::OriginalTurnFailure> {
        let lane = self.close_lane;
        let (mut terminal, mut progress) = self.close_step_once(cx, grant)?;
        for _ in 1..Self::CLOSE_RUNGS_PER_TURN {
            if self.close_lane != lane { break; }
            let borrows_context = matches!(self.close_lane, 0 | 2 | 4 | 5 | 7 | 8) || self.rejected_pcg_matrix.is_some() || self.rejected_pcg_rhs.is_some() || self.buckling_secondary.is_some();
            let remaining = grant.maximum_release_bytes.saturating_sub(progress.released_bytes);
            if terminal || borrows_context || remaining == 0 || progress == RetainedCloneProgress::default() || cx.should_yield() || cx.fuel_remaining() == 0 { break; }
            cx.consume_fuel(1);
            let (next_terminal, next) = self.close_step_once(cx, RetainedCloneGrant { maximum_release_bytes: remaining, ..grant })?;
            terminal = next_terminal;
            progress.released_bytes += next.released_bytes;
            if next == RetainedCloneProgress::default() { break; }
        }
        Ok((terminal, progress))
    }

    fn close_step_once(&mut self, cx: &mut StepContext<'_>, grant: RetainedCloneGrant) -> Result<(bool, RetainedCloneProgress), semio_framework_job::OriginalTurnFailure> {
        let maximum_bytes = grant.maximum_release_bytes;
        let child = RetainedCloneGrant { maximum_items: 1, ..grant };
        if self.terminal_is_empty() { return Ok(Self::close_rung((true, 0, 0))); }
        if grant.maximum_items == 0 || maximum_bytes == 0 { return Ok(Self::close_rung((false, 0, 0))); }
        if let Some(matrix) = self.rejected_pcg_matrix.as_mut() {
            let step = matrix.close_step(maximum_bytes);
            if step.0 {
                self.rejected_pcg_matrix = None;
            }
            return Ok(Self::close_rung((false, step.1.max(1), step.2)));
        }
        if let Some(secondary) = self.buckling_secondary.as_mut() {
            let step = secondary.close_step(maximum_bytes);
            if step.0 {
                self.buckling_secondary = None;
            }
            return Ok(Self::close_rung((false, step.1.max(1), step.2)));
        }
        if let Some(rhs) = self.rejected_pcg_rhs.as_mut() {
            let step = rhs.close_step(maximum_bytes);
            if step.0 {
                self.rejected_pcg_rhs = None;
            }
            return Ok(Self::close_rung((false, step.1, step.2)));
        }
        let step = match self.close_lane {
            0 => {
                let Some(job) = self.mesh.as_mut() else {
                    self.close_lane += 1;
                    return Ok(Self::close_rung((false, 1, 0)));
                };
                if !job.terminal_is_empty() {
                    let step = cx.with_retained_loan(child, |same| InteractiveJob::close_step(job, same))?;
                    return Ok((false, step.progress()));
                }
                self.mesh = None;
                let step = (true, 1, 0);
                step
            }
            1 => {
                let Some(job) = self.assembly_build.as_mut() else {
                    self.close_lane += 1;
                    return Ok(Self::close_rung((false, 1, 0)));
                };
                let step = job.close_step(maximum_bytes);
                if step.0 {
                    self.assembly_build = None;
                }
                step
            }
            2 => {
                let Some(job) = self.assembly.as_mut() else {
                    self.close_lane += 1;
                    return Ok(Self::close_rung((false, 1, 0)));
                };
                if !InteractiveJob::terminal_is_empty(job) {
                    let step = cx.with_retained_loan(child, |same| InteractiveJob::close_step(job, same))?;
                    return Ok((false, step.progress()));
                }
                self.assembly = None;
                let step = (true, 1, 0);
                step
            }
            3 => {
                let Some(job) = self.csr_build.as_mut() else {
                    self.close_lane += 1;
                    return Ok(Self::close_rung((false, 1, 0)));
                };
                let step = job.close_step(maximum_bytes);
                if step.0 {
                    self.csr_build = None;
                }
                step
            }
            4 => {
                let Some(job) = self.pcg_build.as_mut() else {
                    self.close_lane += 1;
                    return Ok(Self::close_rung((false, 1, 0)));
                };
                if !job.terminal_is_empty() {
                    let step = cx.with_retained_loan(child, |same| job.close_step(same))?;
                    return Ok((false, step.progress()));
                }
                self.pcg_build = None;
                let step = (true, 1, 0);
                step
            }
            5 => {
                let Some(job) = self.pcg.as_mut() else {
                    self.close_lane += 1;
                    return Ok(Self::close_rung((false, 1, 0)));
                };
                if !job.terminal_is_empty() {
                    let step = cx.with_retained_loan(child, |same| InteractiveJob::close_step(job, same))?;
                    return Ok((false, step.progress()));
                }
                self.pcg = None;
                let step = (true, 1, 0);
                step
            }
            6 => {
                let Some(job) = self.modal_build.as_mut() else {
                    self.close_lane += 1;
                    return Ok(Self::close_rung((false, 1, 0)));
                };
                let step = job.close_step(maximum_bytes);
                if step.0 {
                    self.modal_build = None;
                }
                step
            }
            7 => match self.close_lane_7(cx, child)? { std::ops::ControlFlow::Continue(value) => value, std::ops::ControlFlow::Break(step) => return Ok(step) },
            8 => match self.close_lane_8(cx, child)? { std::ops::ControlFlow::Continue(value) => value, std::ops::ControlFlow::Break(step) => return Ok(step) },
            9 => {
                let Some(mass) = self.modal_mass.as_mut() else {
                    self.close_lane += 1;
                    return Ok(Self::close_rung((false, 1, 0)));
                };
                let step = mass.close_step(maximum_bytes);
                if step.0 {
                    self.modal_mass = None;
                }
                step
            }
            10 => {
                let Some(domain) = self.solid_domain.as_mut() else {
                    self.close_lane += 1;
                    return Ok(Self::close_rung((false, 1, 0)));
                };
                if domain.close_step() {
                    self.solid_domain = None;
                    (true, 1, 0)
                } else {
                    (false, 1, 0)
                }
            }
            11 => match self.close_lane_11(maximum_bytes)? { std::ops::ControlFlow::Continue(value) => value, std::ops::ControlFlow::Break(step) => return Ok(step) },
            12 => match self.close_lane_12(maximum_bytes)? { std::ops::ControlFlow::Continue(value) => value, std::ops::ControlFlow::Break(step) => return Ok(step) },
            13 => self.solid_node_analysis_indices.close_step(maximum_bytes),
            14 => {
                let Some(support) = self.pending_support.as_mut() else {
                    self.close_lane += 1;
                    return Ok(Self::close_rung((false, 1, 0)));
                };
                let step = support.close_step(maximum_bytes);
                if step.0 {
                    self.pending_support = None;
                }
                step
            }
            15 => match self.close_lane_15(maximum_bytes)? { std::ops::ControlFlow::Continue(value) => value, std::ops::ControlFlow::Break(step) => return Ok(step) },
            16 => {
                let tris = self.solid_tris.close_step(maximum_bytes);
                if !tris.0 {
                    return Ok(Self::close_rung(tris));
                }
                self.solid_points.close_step(maximum_bytes)
            }
            17 => self.equation_values.close_step(maximum_bytes),
            18 => self.modal_free_mass.close_step(maximum_bytes),
            19 => match self.close_lane_19(maximum_bytes)? { std::ops::ControlFlow::Continue(value) => value, std::ops::ControlFlow::Break(step) => return Ok(step) },
            20 => match self.close_lane_20(maximum_bytes)? { std::ops::ControlFlow::Continue(value) => value, std::ops::ControlFlow::Break(step) => return Ok(step) },
            21 => {
                let Some(model) = self.model.as_mut() else {
                    self.close_lane += 1;
                    return Ok(Self::close_rung((false, 1, 0)));
                };
                let step = model.close_step(maximum_bytes);
                if step.0 {
                    self.model = None;
                }
                step
            }
            22 => self.node_values.close_step(maximum_bytes),
            _ => return Ok(Self::close_rung((self.terminal_is_empty(), 0, 0))),
        };
        if step.0 {
            self.close_lane += 1;
            return Ok(Self::close_rung((false, step.1, step.2)));
        }
        Ok(Self::close_rung(step))
    }

    /// 🧱️ Closes lane 7 of the close ladder.
    fn close_lane_7(
        &mut self,
        cx: &mut StepContext<'_>,
        child: RetainedCloneGrant,
    ) -> Result<std::ops::ControlFlow<(bool, RetainedCloneProgress), (bool, usize, usize)>, semio_framework_job::OriginalTurnFailure> {
        Ok(std::ops::ControlFlow::Continue({
            let Some(job) = self.ldlt.as_mut() else {
                self.close_lane += 1;
                return Ok(std::ops::ControlFlow::Break(Self::close_rung((false, 1, 0))));
            };
            if self.close_started_jobs & 1 == 0 {
                job.begin_close();
                self.close_started_jobs |= 1;
                return Ok(std::ops::ControlFlow::Break(Self::close_rung((false, 1, 0))));
            }
            if !job.terminal_is_empty() {
                let step = cx.with_retained_loan(child, |same| InteractiveJob::close_step(job, same))?;
                return Ok(std::ops::ControlFlow::Break((false, step.progress())));
            }
            self.ldlt = None;
            let step = (true, 1, 0);
            step
        }))
    }

    /// 🪵️ Closes lane 8 of the close ladder.
    fn close_lane_8(
        &mut self,
        cx: &mut StepContext<'_>,
        child: RetainedCloneGrant,
    ) -> Result<std::ops::ControlFlow<(bool, RetainedCloneProgress), (bool, usize, usize)>, semio_framework_job::OriginalTurnFailure> {
        Ok(std::ops::ControlFlow::Continue({
            let Some(job) = self.subspace.as_mut() else {
                self.close_lane += 1;
                return Ok(std::ops::ControlFlow::Break(Self::close_rung((false, 1, 0))));
            };
            if self.close_started_jobs & 2 == 0 {
                job.begin_close();
                self.close_started_jobs |= 2;
                return Ok(std::ops::ControlFlow::Break(Self::close_rung((false, 1, 0))));
            }
            if !job.terminal_is_empty() {
                let step = cx.with_retained_loan(child, |same| InteractiveJob::close_step(job, same))?;
                return Ok(std::ops::ControlFlow::Break((false, step.progress())));
            }
            self.subspace = None;
            let step = (true, 1, 0);
            step
        }))
    }

    /// 🔩️ Closes lane 11 of the close ladder.
    fn close_lane_11(
        &mut self,
        maximum_bytes: usize,
    ) -> Result<std::ops::ControlFlow<(bool, RetainedCloneProgress), (bool, usize, usize)>, semio_framework_job::OriginalTurnFailure> {
        Ok(std::ops::ControlFlow::Continue({
            if let Some(solid) = self.meshed_solids.len().checked_sub(1).and_then(|index| self.meshed_solids.get_mut(index)) {
                let indices = solid.node_indices.close_step(maximum_bytes);
                if !indices.0 {
                    return Ok(std::ops::ControlFlow::Break(Self::close_rung(indices)));
                }
                let tris = solid.tris.close_step(maximum_bytes);
                if !tris.0 {
                    return Ok(std::ops::ControlFlow::Break(Self::close_rung(tris)));
                }
                let points = solid.points.close_step(maximum_bytes);
                if !points.0 {
                    return Ok(std::ops::ControlFlow::Break(Self::close_rung(points)));
                }
                self.meshed_solids.pop();
                return Ok(std::ops::ControlFlow::Break(Self::close_rung((false, 1, 0))));
            }
            self.meshed_solids.close_step(maximum_bytes)
        }))
    }

    /// ⚙️ Closes lane 12 of the close ladder.
    fn close_lane_12(
        &mut self,
        maximum_bytes: usize,
    ) -> Result<std::ops::ControlFlow<(bool, RetainedCloneProgress), (bool, usize, usize)>, semio_framework_job::OriginalTurnFailure> {
        Ok(std::ops::ControlFlow::Continue({
            if let Some(value) = self.pending_node_id.as_mut() {
                let bytes = value.capacity();
                if bytes != 0 {
                    if bytes > maximum_bytes {
                        return Ok(std::ops::ControlFlow::Break(Self::close_rung((false, 0, 0))));
                    }
                    *value = String::new();
                    return Ok(std::ops::ControlFlow::Break(Self::close_rung((false, 1, bytes))));
                }
                self.pending_node_id = None;
                return Ok(std::ops::ControlFlow::Break(Self::close_rung((false, 1, 0))));
            }
            (true, 0, 0)
        }))
    }

    /// 🪛️ Closes lane 15 of the close ladder.
    fn close_lane_15(
        &mut self,
        maximum_bytes: usize,
    ) -> Result<std::ops::ControlFlow<(bool, RetainedCloneProgress), (bool, usize, usize)>, semio_framework_job::OriginalTurnFailure> {
        Ok(std::ops::ControlFlow::Continue({
            if let Some(value) = self.analysis_node_ids.len().checked_sub(1).and_then(|index| self.analysis_node_ids.get_mut(index)) {
                let bytes = value.capacity();
                if bytes != 0 {
                    if bytes > maximum_bytes {
                        return Ok(std::ops::ControlFlow::Break(Self::close_rung((false, 0, 0))));
                    }
                    *value = String::new();
                    return Ok(std::ops::ControlFlow::Break(Self::close_rung((false, 1, bytes))));
                }
                self.analysis_node_ids.pop();
                return Ok(std::ops::ControlFlow::Break(Self::close_rung((false, 1, 0))));
            }
            self.analysis_node_ids.close_step(maximum_bytes)
        }))
    }

    /// 🔧️ Closes lane 19 of the close ladder.
    fn close_lane_19(
        &mut self,
        maximum_bytes: usize,
    ) -> Result<std::ops::ControlFlow<(bool, RetainedCloneProgress), (bool, usize, usize)>, semio_framework_job::OriginalTurnFailure> {
        Ok(std::ops::ControlFlow::Continue({
            let Some(element) = self.pending_element.as_mut() else {
                self.close_lane += 1;
                return Ok(std::ops::ControlFlow::Break(Self::close_rung((false, 1, 0))));
            };
            if let Some(bytes) = element.mounted_next_string_bytes() {
                if bytes > maximum_bytes {
                    return Ok(std::ops::ControlFlow::Break(Self::close_rung((false, 0, 0))));
                }
                let released = element.close_mounted_string_step().unwrap_or(0);
                return Ok(std::ops::ControlFlow::Break(Self::close_rung((false, 1, released))));
            }
            self.pending_element = None;
            (true, 1, 0)
        }))
    }

    /// 🔨️ Closes lane 20 of the close ladder.
    fn close_lane_20(
        &mut self,
        maximum_bytes: usize,
    ) -> Result<std::ops::ControlFlow<(bool, RetainedCloneProgress), (bool, usize, usize)>, semio_framework_job::OriginalTurnFailure> {
        Ok(std::ops::ControlFlow::Continue({
            let Some(element) = self.pending_tet.as_mut() else {
                self.close_lane += 1;
                return Ok(std::ops::ControlFlow::Break(Self::close_rung((false, 1, 0))));
            };
            if let Some(bytes) = element.mounted_next_string_bytes() {
                if bytes > maximum_bytes {
                    return Ok(std::ops::ControlFlow::Break(Self::close_rung((false, 0, 0))));
                }
                let released = element.close_mounted_string_step().unwrap_or(0);
                return Ok(std::ops::ControlFlow::Break(Self::close_rung((false, 1, released))));
            }
            self.pending_tet = None;
            (true, 1, 0)
        }))
    }
}
//#endregion 📦️PageVisualJob
