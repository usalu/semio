//! 🫧️ `shell-surfaces` staging of `chrome-frame-and-main-window`: RENDERER-WP4 steps S0 and T1, the part of the former chunk that plan Appendix B and C (re-homed by the call graph) assign to this crate.
//!
//! Members of tier-1 crates are methods of their component struct with the lower components as parameters; use-case members stay `impl ShellState` and address the components as `self.<component>.<field>`; a private item that crossed a module boundary was widened to `pub(super)`.

use super::*;

//#region ShellChrome
impl SurfaceState {
    /// 🧵️ Reports whether the frame has retained chrome I/O or preview work to resume.
    pub fn world3d_retirement_pending(&self) -> bool {
        !self.retired_world3d_states.is_empty() && self.world3d_retirement_fault.is_none()
    }

    pub fn chrome_maintenance_pending(&self, chrome: &ChromeState) -> bool {
        chrome.chrome_present.maintenance.pending()
    }

    /// 🪦 Advances exactly one retired scene owner under the ordinary frame maintenance budget.
    pub fn world3d_retirement_fault(&self)->Option<infinite_world::world::WorldDynamicFault> {self.world3d_retirement_fault}

    /// 🪦 The grant one retired-world step quotes for its terrain close.
    const WORLD3D_RETIREMENT_TERRAIN_GRANT: semio_framework_value::retained_clone::RetainedCloneGrant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 65536, maximum_release_bytes: 16 * 1024 * 1024, maximum_depth: 64 };

    fn advance_world3d_retirement_terminal(&mut self) -> bool {
        self.retired_world3d_states.pop_front();
        assert!(self.world3d_states.set_external_reservations(self.retired_world3d_states.len()), "retired World3d release restores admission credits");
        !self.retired_world3d_states.is_empty()
    }

    /// 🪦 Advances exactly one retired scene owner inside the caller's own `context`, whose original source parent a superseded scene bridge needs to close.
    pub fn advance_world3d_retirement_step_in(&mut self, context: &mut semio_framework_job::StepContext<'_>, return_gpu: impl FnOnce(&mut infinite_world::world::WorldSceneState, semio_framework_value::retained_clone::RetainedCloneGrant) -> Result<semio_framework_value::RetainedCloneProgress, infinite_world::world::WorldNativeMeshFailure>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        let Some((_, state)) = self.retired_world3d_states.front_mut() else { return Ok(false) };
        if context.retirement_should_yield() || context.retained_grant().maximum_items == 0 { return Ok(true); }
        self.world3d_retirement_fault = None;
        if world3d_dynamic_retirement_terminal_is_empty(state) {
            return Ok(self.advance_world3d_retirement_terminal());
        }
        let terrain_grant = context.retained_grant().restricted_by(Self::WORLD3D_RETIREMENT_TERRAIN_GRANT);
        let terrain = infinite_world::world::step_world3d_terrain_retirement(&mut state.session, &mut state.terrain, terrain_grant, context);
        if !terrain.ownership.fits(terrain_grant) {
            let error = semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "world3d terrain retirement receipt exceeded caller grant").with_retained_progress(terrain.ownership);
            return Err(semio_framework_job::OriginalTurnFailure::debit_original(error, context));
        }
        context.consume_retained(terrain.ownership)?;
        match terrain.step {
            infinite_world::world::WorldTerrainMeshPublicationStep::Idle => {}
            infinite_world::world::WorldTerrainMeshPublicationStep::Pending | infinite_world::world::WorldTerrainMeshPublicationStep::Complete => return Ok(true),
            infinite_world::world::WorldTerrainMeshPublicationStep::Fault(fault) => {
                self.world3d_retirement_fault = Some(fault);
                return Ok(true);
            }
        }
        let gpu_return = return_gpu(&mut state.scene, context.retained_grant()).map_err(|_| semio_framework_job::OriginalTurnFailure::from(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "original World GPU source return refused")))?;
        context.consume_retained(gpu_return)?;
        if gpu_return.copied_items != 0 {
            context.consume_fuel(1);
            return Ok(true);
        }
        step_world3d_dynamic_retirement(state, context)?;
        if world3d_dynamic_retirement_terminal_is_empty(state) {
            self.advance_world3d_retirement_terminal();
        }
        Ok(!self.retired_world3d_states.is_empty())
    }

    pub fn close_component_world_step(&mut self, target: &semio_renderer_wgpu_contracts::ScenePointerTarget, grant: semio_framework_value::retained_clone::RetainedCloneGrant, context: &mut semio_framework_job::StepContext<'_>, return_gpu: impl FnOnce(&mut infinite_world::world::WorldSceneState, semio_framework_value::retained_clone::RetainedCloneGrant) -> Result<semio_framework_value::RetainedCloneProgress, infinite_world::world::WorldNativeMeshFailure>) -> Result<semio_framework_value::retained_clone::RetainedCloneStep,infinite_world::world::WorldSurfaceCloseFailure> {
        use semio_framework_value::{RetainedCloneProgress,RetainedCloneStep,ValueRefusalKind};
        use infinite_world::world::{WorldDynamicFault, WorldSurfaceCloseFailure, WorldTerrainMeshPublicationStep};
        if !matches!(target.kind, semio_ui_declaration::ui::SurfaceKind::World3d | semio_ui_declaration::ui::SurfaceKind::IconRender) {
            return Ok(RetainedCloneStep::Complete(RetainedCloneProgress::default()));
        }
        if context.is_cancelled() || context.should_yield() || grant.maximum_items==0 {
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress::default()));
        }
        if grant.maximum_depth==0 {return Err(WorldSurfaceCloseFailure::World(WorldDynamicFault::Ownership(ValueRefusalKind::DepthLimit)));}
        if self.component_world3d_retirement.is_none() {
            let Some(token)=self.world3d_states.token(&target.host_id) else {return Ok(RetainedCloneStep::Complete(RetainedCloneProgress::default()));};
            let Some(owner)=self.world3d_states.take_exact_to_retirement(token) else {return Err(WorldSurfaceCloseFailure::World(WorldDynamicFault::StaleToken));};
            let mut owner=Box::new(owner);
            infinite_world::world::begin_world3d_dynamic_retirement(&mut owner.value.session,&mut owner.value.camera,&mut owner.value.retirement,&mut owner.value.scene,&mut owner.value.assets);
            self.component_world3d_retirement=Some(owner);
            let _ = context.set_stage("componentWorldRetirement");
            context.consume_fuel(1);
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:0,retained_capacity_bytes:0,released_bytes:0}));
        }
        let owner=self.component_world3d_retirement.as_mut().expect("component World3d retirement owner");
        if owner.id!=target.host_id {return Err(WorldSurfaceCloseFailure::World(WorldDynamicFault::StaleToken));}
        let terrain=infinite_world::world::step_world3d_terrain_retirement(&mut owner.value.session, &mut owner.value.terrain,grant,context);
        if !terrain.ownership.fits(grant) {return Err(WorldSurfaceCloseFailure::World(WorldDynamicFault::Ownership(ValueRefusalKind::InvariantViolated)));}
        match terrain.step {
            WorldTerrainMeshPublicationStep::Pending|WorldTerrainMeshPublicationStep::Complete=>Ok(RetainedCloneStep::Progress(terrain.ownership)),
            WorldTerrainMeshPublicationStep::Fault(fault)=>Err(WorldSurfaceCloseFailure::World(fault)),
            WorldTerrainMeshPublicationStep::Idle=>{
                let gpu_return = return_gpu(&mut owner.value.scene, grant).map_err(|_| WorldSurfaceCloseFailure::World(WorldDynamicFault::Ownership(ValueRefusalKind::InvariantViolated)))?;
                if gpu_return.copied_items != 0 {
                    context.consume_fuel(1);
                    return Ok(RetainedCloneStep::Progress(gpu_return));
                }
                if context.with_retained_loan(grant, |context| infinite_world::world::step_world3d_dynamic_retirement(&mut owner.value, context))? && infinite_world::world::world3d_dynamic_retirement_terminal_is_empty(&owner.value) {
                    self.component_world3d_retirement=None;
                    self.world3d_states.acknowledge_retired_owner();
                    return Ok(RetainedCloneStep::Complete(RetainedCloneProgress::default()));
                }
                Ok(RetainedCloneStep::Progress(RetainedCloneProgress::default()))
            }
        }
    }
}

impl TutorialState {
    /// 🎬️ Extra vertical space the tutorial control bar reserves below the navbar while a tutorial is
    /// active — `0.0` otherwise, so `body_rect`/the canvas layout are byte-identical to before this
    /// region existed whenever no tutorial is running.
    pub fn tutorial_bar_reserve(&self, theme: &Theme) -> f32 {
        if self.tutorial.is_some() {
            tutorial_bar_height(theme)
        } else {
            0.0
        }
    }
}

//#endregion ShellChrome

