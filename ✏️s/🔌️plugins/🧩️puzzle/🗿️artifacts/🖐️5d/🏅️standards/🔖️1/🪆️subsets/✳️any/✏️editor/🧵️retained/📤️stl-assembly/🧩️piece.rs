//! 🧩️ Funding and retirement of one STL assembly piece during either pass.
use super::{admits, fixed, invalid, paid, PreparedStlPiece};
use crate::editor::puzzle5d::retained::stl_geometry::StlGeometryPreparation;
use crate::editor::puzzle5d::retained::stl_source::{HeaderProgress, MountedStlPages};
use semio_framework_job::{close_original_effect_step, OriginalTurnFailure, StepContext};
use semio_framework_value::{retirement::controlled::ControlledRetirement, RetirementDemand, ValueError};
use semio_s_plugin_puzzle_assembly::glb_triangles::scene::{GlbTriangleScene, OwnedPiecePreflight, OwnedSceneTriangles, SceneTraversalWorkspace, TriangleSceneSummary};

#[derive(Clone, Copy)]
pub struct StlPose {
    pub translation: [f64; 3],
    pub rotation: [f64; 4],
    pub scale: [f64; 3],
}

#[derive(Default, semio_framework_value::RetireOwned)]
struct SceneOwners {
    scene: Option<GlbTriangleScene>,
    workspace: Option<SceneTraversalWorkspace>,
    preflight: Option<OwnedPiecePreflight>,
}

pub struct StlPieceBuild {
    preparation: Option<StlGeometryPreparation>,
    owners: ControlledRetirement<SceneOwners>,
    pages: Option<MountedStlPages>,
    pose: StlPose,
    write: bool,
    counted: Option<TriangleSceneSummary>,
    piece: Option<PreparedStlPiece>,
}

impl StlPieceBuild {
    pub fn new(preparation: StlGeometryPreparation, pose: StlPose, write: bool) -> Self {
        Self { preparation: Some(preparation), owners: ControlledRetirement::retain(SceneOwners::default()), pages: None, pose, write, counted: None, piece: None }
    }

    fn owners(&self) -> Result<&SceneOwners, ValueError> {
        self.owners.original().ok_or_else(|| invalid("stl-piece-owners-retiring"))
    }

    pub fn begin(authority: &semio_plugin::app::DocumentOriginalReadAuthority, url: &str, pose: StlPose, write: bool, cx: &mut StepContext<'_>) -> Result<Option<Self>, OriginalTurnFailure> {
        Ok(StlGeometryPreparation::begin(authority, url, cx)?.map(|preparation| Self::new(preparation, pose, write)))
    }

    pub fn counted(&self) -> Option<TriangleSceneSummary> { self.counted }
    pub fn offered(&self) -> bool { self.piece.is_some() }
    pub fn piece_slot(&mut self) -> &mut Option<PreparedStlPiece> { &mut self.piece }

    pub fn demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(preparation) = &self.preparation {
            if self.pages.is_none() { return preparation.demand(body); }
            return if preparation.terminal_is_empty() { Ok(fixed::<StlGeometryPreparation>()) } else { preparation.close_demand(body) };
        }
        let owners = self.owners()?;
        if owners.preflight.is_some() {
            let mut demand = OwnedPiecePreflight::advance_demand();
            demand.copy_bytes += size_of::<Option<TriangleSceneSummary>>();
            return Ok(demand);
        }
        let Some(workspace) = &owners.workspace else { return Ok(SceneTraversalWorkspace::birth_demand()); };
        if !workspace.is_ready() { return workspace.next_demand(); }
        if self.write {
            let mut demand = OwnedSceneTriangles::prepared_move_demand();
            demand.copy_bytes += StlPieceBuild::piece_bookkeeping();
            Ok(demand)
        } else {
            Ok(OwnedPiecePreflight::prepared_move_demand())
        }
    }

    fn piece_bookkeeping() -> usize { size_of::<Option<MountedStlPages>>() + size_of::<Option<PreparedStlPiece>>() }

    pub fn advance(&mut self, cx: &mut StepContext<'_>) -> Result<HeaderProgress, OriginalTurnFailure> {
        if let Some(preparation) = self.preparation.as_mut() {
            if self.pages.is_some() {
                if preparation.terminal_is_empty() {
                    let demand = fixed::<StlGeometryPreparation>();
                    if !cx.retirement_should_yield() && admits(cx, demand) {
                        paid(cx, demand)?;
                        self.preparation = None;
                    }
                } else {
                    preparation.close(cx)?;
                }
                return Ok(HeaderProgress::Running);
            }
            return match preparation.advance(cx)? {
                HeaderProgress::Ready => {
                    if let Some(asset) = preparation.take(cx)? {
                        self.owners.original_mut().ok_or_else(|| invalid("stl-piece-owners-retiring"))?.scene = Some(asset.scene);
                        self.pages = Some(asset.pages);
                    }
                    Ok(HeaderProgress::Running)
                }
                step => Ok(step),
            };
        }
        let demand = self.demand(cx.retained_grant().maximum_copy_bytes)?;
        if cx.should_yield() || cx.is_cancelled() || !admits(cx, demand) { return Ok(HeaderProgress::Running); }
        let owners = self.owners.original_mut().ok_or_else(|| invalid("stl-piece-owners-retiring"))?;
        if let Some(preflight) = owners.preflight.as_mut() {
            paid(cx, demand)?;
            if preflight.advance().map_err(invalid)? {
                self.counted = preflight.summary();
                return Ok(HeaderProgress::Ready);
            }
            return Ok(HeaderProgress::Running);
        }
        let Some(workspace) = owners.workspace.as_mut() else {
            let scene = owners.scene.as_ref().ok_or_else(|| invalid("stl-piece-scene-missing"))?;
            paid(cx, demand)?;
            owners.workspace = Some(scene.traversal_workspace());
            return Ok(HeaderProgress::Running);
        };
        if !workspace.is_ready() {
            if let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| workspace.prepare_step(effect))? {
                cx.consume_work(work);
                let progress = result.map_err(|error| OriginalTurnFailure::debit_original(error, cx))?;
                cx.consume_retained(progress)?;
            }
            return Ok(HeaderProgress::Running);
        }
        paid(cx, demand)?;
        let scene = owners.scene.take().ok_or_else(|| invalid("stl-piece-scene-missing"))?;
        let workspace = owners.workspace.take().ok_or_else(|| invalid("stl-piece-workspace-missing"))?;
        let StlPose { translation, rotation, scale } = self.pose;
        if self.write {
            match scene.into_placed_with_workspace(workspace, translation, rotation, scale) {
                Ok(triangles) => {
                    let pages = self.pages.take().ok_or_else(|| invalid("stl-piece-bin-pages-missing"))?;
                    self.piece = Some(PreparedStlPiece::new(triangles, pages));
                    return Ok(HeaderProgress::Ready);
                }
                Err((scene, workspace)) => {
                    owners.scene = Some(scene);
                    owners.workspace = Some(workspace);
                    return Err(invalid("stl-piece-workspace-changed").into());
                }
            }
        }
        match OwnedPiecePreflight::new_prepared(scene, workspace, translation, rotation, scale) {
            Ok(preflight) => owners.preflight = Some(preflight),
            Err((scene, workspace)) => {
                owners.scene = Some(scene);
                owners.workspace = Some(workspace);
                return Err(invalid("stl-piece-workspace-changed").into());
            }
        }
        Ok(HeaderProgress::Running)
    }

    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(owner) = self.preparation.as_ref().filter(|owner| !owner.terminal_is_empty()) { return owner.close_demand(body); }
        if let Some(pages) = self.pages.as_ref().filter(|pages| !pages.terminal_is_empty()) { return pages.close_demand(body); }
        if let Some(piece) = self.piece.as_ref().filter(|piece| !piece.terminal_is_empty()) { return piece.close_demand(body); }
        if !self.owners.terminal_is_empty() { return self.owners.next_demand(body); }
        Ok(RetirementDemand::default())
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.preparation.as_ref().is_none_or(StlGeometryPreparation::terminal_is_empty)
            && self.pages.as_ref().is_none_or(MountedStlPages::terminal_is_empty)
            && self.piece.as_ref().is_none_or(PreparedStlPiece::terminal_is_empty)
            && self.owners.terminal_is_empty()
    }

    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if let Some(owner) = self.preparation.as_mut().filter(|owner| !owner.terminal_is_empty()) {
            owner.close(cx)?;
        } else if let Some(pages) = self.pages.as_mut().filter(|pages| !pages.terminal_is_empty()) {
            pages.close(cx)?;
        } else if let Some(piece) = self.piece.as_mut().filter(|piece| !piece.terminal_is_empty()) {
            piece.close(cx)?;
        } else if !self.owners.terminal_is_empty() {
            let body = cx.retained_grant().maximum_copy_bytes;
            let demand = self.owners.next_demand(body)?;
            if !cx.retirement_should_yield() && admits(cx, demand) {
                close_original_effect_step(cx, demand, |effect| self.owners.step(body, effect))?;
            }
        }
        Ok(())
    }
}
