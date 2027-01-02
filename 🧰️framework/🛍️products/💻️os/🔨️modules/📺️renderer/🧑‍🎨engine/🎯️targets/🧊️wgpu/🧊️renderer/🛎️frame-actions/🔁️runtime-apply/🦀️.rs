//! 🔁️ Runtime apply: the completion variants a worker hands back to the runtime, with the maintenance and deferred execution owners they carry; the runtime-mailbox crate of the renderer partition (plan section 5.3, inversion I2).
use semio_renderer_wgpu_shell_frame_pumps::ActionsBoot;
use semio_renderer_wgpu_shell_keys::PointerDeferred as _;
use super::*;

#[cfg(not(target_arch = "wasm32"))]
#[path = "staged-frame-owner.rs"]
mod staged_frame_owner;
#[cfg(not(target_arch = "wasm32"))]
pub use staged_frame_owner::NativeFrameStagedDonor;

//#region 📮️RuntimeMailbox
#[cfg(not(target_arch = "wasm32"))]
pub struct FrameMaintenanceOwner {
    pub interaction: Option<AppInteractionState>,
    pub cursor: Option<FrameDeferredCursor>,
    pub deadline_ms: Option<u64>,
    pub restart: bool,
}

#[cfg(not(target_arch = "wasm32"))]
impl FrameMaintenanceOwner {
    pub fn new(interaction: AppInteractionState, cursor: FrameDeferredCursor) -> Self {
        Self { interaction: Some(interaction), cursor: Some(cursor), deadline_ms: renderer_worker_pool().now_ms().checked_add(8), restart: true }
    }

    pub fn generation(&self) -> Option<u64> {
        self.cursor.as_ref().map(|cursor| cursor.generation)
    }

    pub fn take_pair(&mut self) -> Option<(AppInteractionState, FrameDeferredCursor)> {
        if self.interaction.is_none() || self.cursor.is_none() {
            return None;
        }
        Some((self.interaction.take()?, self.cursor.take()?))
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub struct FrameDeferredExecutionOwner {
    pub interaction: Option<AppInteractionState>,
    pub cursor: Option<FrameDeferredCursor>,
    pub work: Option<FrameDeferredWork>,
    pub workspace_paste_resume: Option<semio_renderer_wgpu_shell_pointer::WorkspacePasteRequest>,
    pub staged_refusal: Option<&'static str>,
    pub staged_observed: bool,
    pub staged_sealed: bool,
}

#[cfg(not(target_arch = "wasm32"))]
impl FrameDeferredExecutionOwner {
    pub fn new(interaction: AppInteractionState, cursor: FrameDeferredCursor, work: FrameDeferredWork) -> Self {
        Self { interaction: Some(interaction), cursor: Some(cursor), work: Some(work), workspace_paste_resume: None, staged_refusal: None, staged_observed: false, staged_sealed: false }
    }

    pub fn generation(&self) -> Option<u64> {
        self.cursor.as_ref().map(|cursor| cursor.generation)
    }

    pub fn cancel_current(&mut self) {
        let Some(work) = self.work.take() else { return; };
        if let FrameDeferredWork::Action(action) = work {
            let Some(cursor) = self.cursor.as_mut() else { self.work = Some(FrameDeferredWork::Action(action)); return; };
            if let Err(action) = cursor.actions.retain_cancelled_action(action) { self.work = Some(FrameDeferredWork::Action(action)); }
        }
    }

    pub fn return_workspace_paste(&mut self) {
        if let Some(request) = self.workspace_paste_resume.take() {
            let interaction = self.interaction.as_mut().expect("workspace Paste interaction remains owned");
            interaction.shell.docs.workspace_paste = Some(request);
        }
    }

    pub fn take_pair(&mut self) -> Option<(AppInteractionState, FrameDeferredCursor)> {
        self.return_workspace_paste();
        if self.work.is_some() || self.interaction.is_none() || self.cursor.is_none() {
            return None;
        }
        Some((self.interaction.take()?, self.cursor.take()?))
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub enum FrameOriginalRecovery {
    Maintenance(FrameMaintenanceRefusal),
    Deferred(Arc<FrameExecutionOwnerCell<FrameDeferredExecutionOwner>>),
}

#[cfg(not(target_arch = "wasm32"))]
impl FrameOriginalRecovery {
    pub fn empty(&self) -> bool {
        match self {
            Self::Maintenance(original) => !original.reservation_live && original.owner.try_borrow_mut(|owner| owner.interaction.is_none() && owner.cursor.is_none()).unwrap_or(false),
            Self::Deferred(original) => original.try_borrow_mut(|owner| owner.interaction.is_none() && owner.cursor.is_none() && owner.work.is_none() && owner.workspace_paste_resume.is_none()).unwrap_or(false),
        }
    }

    pub fn release_demand(&self) -> semio_framework_value::RetirementDemand {
        let release_bytes = match self {
            Self::Maintenance(_) => semio_framework_value::shared_retirement_allocation_bytes::<FrameExecutionOwnerCell<FrameMaintenanceOwner>>(),
            Self::Deferred(_) => semio_framework_value::shared_retirement_allocation_bytes::<FrameExecutionOwnerCell<FrameDeferredExecutionOwner>>(),
        };
        semio_framework_value::RetirementDemand { release_bytes, depth: 1, ..Default::default() }
    }

    pub fn release_empty(slot: &mut Option<Self>, grant: semio_framework_value::RetainedCloneGrant) -> Result<semio_framework_value::RetainedCloneStep, semio_framework_value::ValueError> {
        let Some(original) = slot.as_ref() else { return Ok(semio_framework_value::RetainedCloneStep::Complete(Default::default())); };
        let demand = original.release_demand();
        if !original.empty() || !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) { return Ok(semio_framework_value::RetainedCloneStep::Progress(Default::default())); }
        let weak = match original { Self::Maintenance(original) => Arc::weak_count(&original.owner), Self::Deferred(original) => Arc::weak_count(original) };
        if weak != 0 { return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner, "original frame recovery retains a weak cell supplier")); }
        let released = match slot.take().unwrap() {
            Self::Maintenance(original) => match Arc::try_unwrap(original.owner) { Ok(cell) => { drop(cell); true }, Err(owner) => { *slot = Some(Self::Maintenance(FrameMaintenanceRefusal { owner, reservation_live: original.reservation_live })); false } },
            Self::Deferred(original) => match Arc::try_unwrap(original) { Ok(cell) => { drop(cell); true }, Err(owner) => { *slot = Some(Self::Deferred(owner)); false } },
        };
        Ok(semio_framework_value::RetainedCloneStep::Progress(if released { semio_framework_value::RetainedCloneProgress { copied_items: 1, released_bytes: demand.release_bytes, ..Default::default() } } else { Default::default() }))
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub struct FrameMaintenanceRefusal {
    pub owner: Arc<FrameExecutionOwnerCell<FrameMaintenanceOwner>>,
    pub reservation_live: bool,
}

#[cfg(not(target_arch = "wasm32"))]
impl FrameMaintenanceRefusal {
    pub fn try_take(&self) -> Option<FrameMaintenanceOwner> {
        self.owner.try_take()
    }
}

pub enum RuntimeApply {
    Applied,
    #[cfg(not(target_arch = "wasm32"))]
    FrameExecutionReturned,
    Resize {
        width: f32,
        height: f32,
        dpr: f32,
    },
    DispatchEvents(Option<RuntimeDispatchCursor>),
    ResumeDispatch {
        interaction: Option<AppInteractionState>,
        cursor: Option<RuntimeDispatchCursor>,
    },
    ResumeFrameDeferred {
        interaction: Option<AppInteractionState>,
        cursor: Option<FrameDeferredCursor>,
    },
    #[cfg(not(target_arch = "wasm32"))]
    RestoreInteraction(Option<AppInteractionState>),
    #[cfg(not(target_arch = "wasm32"))]
    PluginReload(Option<Result<Vec<program_bridge::ProgramBridgeEntry>, String>>),
    #[cfg(not(target_arch = "wasm32"))]
    NativeGeneration(Option<semio_renderer_wgpu_host_base::native_generation_channel::HeldNativeOffer>),
    /// 🎞️ One media-window action (the trim cut) as the page host's `{windowId, controllerId, action, args}` JSON: parsed like the browser's and run through the same `dispatch_action` the UI intents use.
    #[cfg(not(target_arch = "wasm32"))]
    MediaAction(Option<String>),
}

fn bind_clipboard_dispatch(interaction: &mut AppInteractionState, cx: &mut semio_framework_job::StepContext<'_>, epoch: u64) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
    if !interaction.input.bind_original_clipboard_dispatch(cx, epoch)? {
        return Ok(false);
    }
    #[cfg(not(target_arch = "wasm32"))]
    return interaction.shell.docs.native_clipboard.bind(interaction.input.original_clipboard_source.expect("admitted clipboard dispatch"), cx);
    #[cfg(target_arch = "wasm32")]
    Ok(true)
}

pub fn close_clipboard_dispatch(interaction: &mut AppInteractionState, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
    #[cfg(not(target_arch = "wasm32"))]
    if !interaction.shell.docs.native_clipboard.close(cx)? {
        return Ok(false);
    }
    if !semio_renderer_wgpu_ui_engine_focus::ink_and_vfs_focus::close_clipboard_io_step(&mut interaction.input, cx)? {
        return Ok(false);
    }
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(request) = interaction.shell.docs.workspace_paste.as_mut() {
        if !request.close(&mut interaction.input, cx)? {
            return Ok(false);
        }
        interaction.shell.docs.workspace_paste = None;
    }
    Ok(true)
}

fn drive_clipboard_dispatch(interaction: &mut AppInteractionState, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
    if cx.is_cancelled() {
        return close_clipboard_dispatch(interaction, cx).map(|closed| !closed);
    }
    if semio_renderer_wgpu_ui_engine_focus::ink_and_vfs_focus::drive_clipboard_io_step(&mut interaction.input, cx)? {
        return Ok(true);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let docs = &mut interaction.shell.docs;
        let input = &mut interaction.input;
        if docs.native_clipboard.advance(
            docs.workspace_clipboard.as_ref().map(|fragment| fragment.dsl_text.as_str()),
            input.original_clipboard_source,
            input.original_clipboard_has_capacity(),
            cx,
            |text| semio_renderer_wgpu_ui_engine_focus::scene_intents_and_clipboard::write_owned_os_clipboard(text, input),
        )? {
            return Ok(true);
        }
        let Some(request) = docs.workspace_paste.as_mut() else { return Ok(false) };
        if request.started() {
            if !request.close(input, cx)? { return Ok(true); }
            docs.workspace_paste = None;
            return Ok(false);
        }
        if !request.advance(input, cx)? { return Ok(true); }
        let request = docs.workspace_paste.as_ref().expect("ready workspace Paste");
        let fault = if let Some(fault) = request.refusal() {
            Some(fault)
        } else {
            use semio_renderer_wgpu_shell_pointer::workspace_paste_surface_token;
            let target = docs.command_session(&request.invocation().address.owner, Some(request.window_id()), &interaction.shell.plugins);
            let live = target.is_some_and(|session| request.accepts_target(session.instance_id, workspace_paste_surface_token(request.window_id())));
            (!live).then_some("clipboard.window-owner")
        };
        if let Some(fault) = fault {
            let request = docs.workspace_paste.as_mut().expect("failed workspace Paste");
            request.refuse(fault);
            if !request.close(input, cx)? {
                return Ok(true);
            }
            docs.workspace_paste = None;
            interaction.shell.prefs.note_dispatch_fault(fault, &mut interaction.shell.chrome);
        }
        return Ok(false);
    }
    #[cfg(target_arch = "wasm32")]
    Ok(false)
}

impl RuntimeApply {
    /// 🚦️ Holds remaining input until a Board selection authority and its guest receipt settle.
    pub fn waits_for_board_authority(&self, board_pending: bool, cancellable: bool, recovering: bool) -> bool {
        if recovering && matches!(self, Self::ResumeFrameDeferred { interaction: None, cursor: Some(_) }) { return true; }
        if !board_pending { return false; }
        match self {
            Self::DispatchEvents(Some(cursor)) | Self::ResumeDispatch { interaction: None, cursor: Some(cursor) } => cursor.has_remaining_events() && !(cancellable && cursor.next_cancels_board()),
            #[cfg(not(target_arch = "wasm32"))]
            Self::MediaAction(Some(_)) | Self::NativeGeneration(Some(_)) | Self::PluginReload(Some(_)) => true,
            _ => false,
        }
    }


    pub fn close_returned_interaction_step<R: MailboxRuntime>(&mut self, runtime: &mut R, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        match self {
            Self::Applied => Ok(true),
            #[cfg(not(target_arch = "wasm32"))]
            Self::FrameExecutionReturned => Ok(true),
            #[cfg(not(target_arch = "wasm32"))]
            Self::MediaAction(_) => Ok(true),
            Self::ResumeFrameDeferred { interaction, cursor } => {
                #[cfg(not(target_arch = "wasm32"))]
                if cursor.as_ref().is_some_and(|owner| owner.has_staged_authority()) {
                    if let (Some(returned), Some(owner)) = (interaction.as_mut(), cursor.as_mut()) {
                        owner.validate_original_retirement(cx)?;
                        if !semio_renderer_wgpu_shell_pointer::PointerCtx::of(&mut returned.shell).close_fixed_staged_window(&mut owner.staged_window, &mut owner.staged_frontier, cx)? { return Ok(false); }
                        owner.staged_window_retiring = false;
                        return Ok(false);
                    }
                    let Some(mut returned) = runtime.check_out_interaction("frame-deferred-action") else { return Ok(false) };
                    let owner = cursor.as_mut().expect("scope cursor retained");
                    let result = (|| {
                        owner.validate_original_retirement(cx)?;
                        semio_renderer_wgpu_shell_pointer::PointerCtx::of(&mut returned.shell).close_fixed_staged_window(&mut owner.staged_window, &mut owner.staged_frontier, cx)
                    })();
                    runtime.return_interaction(returned);
                    if !result? { return Ok(false); }
                    owner.staged_window_retiring = false;
                    return Ok(false);
                }
                if let Some(returned) = interaction.as_mut() {
                    if let Some(owner) = cursor.as_ref().filter(|owner| owner.original.is_some()) {
                        if owner.returning_original { owner.validate_original_retirement(cx)?; } else { owner.validate_original(cx)?; }
                    }
                    if !close_clipboard_dispatch(returned, cx)? { return Ok(false); }
                }
                if interaction.is_some() { if !frame_action_metadata(cx)? { return Ok(false); } runtime.return_interaction(interaction.take().unwrap()); return Ok(false); }
                if let Some(owner) = cursor.as_mut() { owner.begin_close(); if !owner.close_step(cx)? { return Ok(false); } if !frame_action_metadata(cx)? { return Ok(false); } cursor.take(); return Ok(false); }
                Ok(true)
            }
            Self::DispatchEvents(cursor) => {
                if let Some(owner) = cursor.as_mut() { if !owner.close_step(cx)? { return Ok(false); } if !frame_action_metadata(cx)? { return Ok(false); } cursor.take(); return Ok(false); }
                Ok(true)
            }
            Self::ResumeDispatch { interaction, cursor } => {
                if let Some(returned) = interaction.as_mut() { if let Some(original) = cursor.as_ref() { original.validate_original(cx)?; } if !close_clipboard_dispatch(returned, cx)? { return Ok(false); } }
                if interaction.is_some() { if !frame_action_metadata(cx)? { return Ok(false); } runtime.return_interaction(interaction.take().unwrap()); return Ok(false); }
                if let Some(owner) = cursor.as_mut() { if !owner.close_step(cx)? { return Ok(false); } if !frame_action_metadata(cx)? { return Ok(false); } cursor.take(); return Ok(false); }
                Ok(true)
            }
            #[cfg(not(target_arch = "wasm32"))]
            Self::RestoreInteraction(interaction) => { if interaction.is_some() { if !frame_action_metadata(cx)? { return Ok(false); } runtime.return_interaction(interaction.take().unwrap()); return Ok(false); } Ok(true) }
            _ => Ok(false),
        }
    }

    /// 🎟️ Whether applying this completion HANDS THE INTERACTION STATE BACK. The checkout ledger ages
    /// a live checkout against exactly this: while one of these is queued (or a reservation for one is
    /// in flight) the state has an owner, and however long that owner takes it is not a leak. An arm
    /// that carries no state carries no ownership either — the native abandoned-maintenance resume is
    /// `ResumeFrameDeferred { interaction: None, .. }` for that reason.
    pub fn restores_interaction(&self) -> bool {
        match self {
            Self::ResumeDispatch { interaction, .. } | Self::ResumeFrameDeferred { interaction, .. } => interaction.is_some(),
            #[cfg(not(target_arch = "wasm32"))]
            Self::RestoreInteraction(interaction) => interaction.is_some(),
            _ => false,
        }
    }

    pub fn restore_interaction_only<R: MailboxRuntime>(&mut self, runtime: &mut R) -> bool {
        match self {
            Self::ResumeDispatch { interaction, cursor } => {
                let Some(returned) = interaction.take() else { return cursor.is_none() };
                runtime.return_interaction(returned);
                cursor.is_none()
            }
            Self::ResumeFrameDeferred { interaction, cursor } => {
                #[cfg(not(target_arch = "wasm32"))]
                if cursor.as_ref().is_some_and(|owner| owner.has_staged_authority()) { return false; }
                let Some(returned) = interaction.take() else { return cursor.is_none() };
                runtime.return_interaction(returned);
                cursor.is_none()
            }
            #[cfg(not(target_arch = "wasm32"))]
            Self::RestoreInteraction(interaction) => {
                let Some(returned) = interaction.take() else { return true };
                runtime.return_interaction(returned);
                true
            }
            _ => false,
        }
    }

    fn start_dispatch<R: MailboxRuntime>(cursor: &mut Option<RuntimeDispatchCursor>, runtime: &mut R, handle: &RuntimeHandle<R>,cx:&mut semio_framework_job::StepContext<'_>) -> Result<bool,semio_framework_job::OriginalTurnFailure> {
        log_debug("[TRACE] start_dispatch enter");
        let Some(cursor_value) = cursor.as_mut() else { return Ok(true) };
        if !cursor_value.close_inflight_step(cx)?{return Ok(false)}
        if cursor_value.events_terminal_is_empty()||cx.is_cancelled(){if !cursor_value.close_step(cx)?{return Ok(false)}cursor.take();return Ok(true)}
        cursor_value.validate_original(cx)?;if cx.should_yield()||cx.retained_grant().maximum_items==0||cx.retained_grant().maximum_depth==0{return Ok(false)}
        let Some(mailbox) = handle.upgrade().map(RuntimeMailbox) else {
            log_debug("[TRACE] start_dispatch refused: mailbox handle expired");
            return Ok(false);
        };
        let Some(mut interaction) = runtime.check_out_interaction("dispatch-event") else {
            log_debug_once_per_transition("start-dispatch-checkout", true, "[TRACE] start_dispatch refused: interaction state is checked out");
            return Ok(false);
        };
        if !interaction.input.original_clipboard_has_capacity() {
            runtime.return_interaction(interaction);
            return Ok(false);
        }
        match bind_clipboard_dispatch(&mut interaction, cx, cursor_value.original.as_ref().expect("validated dispatch source").epoch) {
            Ok(true) => {}
            Ok(false) => { runtime.return_interaction(interaction); return Ok(false); }
            Err(error) => { runtime.return_interaction(interaction); return Err(error); }
        }
        log_debug_once_per_transition("start-dispatch-checkout", false, "[TRACE] start_dispatch: interaction state checked out for one event");
        if !mailbox.reserve_interaction_future() {
            log_debug("[TRACE] start_dispatch deferred: interaction future credits exhausted, retrying next frame");
            runtime.return_interaction(interaction);
            return Ok(false);
        }
        cx.consume_retained(semio_framework_value::RetainedCloneProgress{copied_items:1,..Default::default()})?;cx.consume_fuel(1);
        let mut cursor_value=cursor.take().expect("dispatch cursor admitted above");cursor_value.inflight=Some(cursor_value.take_next().expect("non-empty dispatch cursor"));
        mailbox.spawn_dispatch_reserved(cursor_value,interaction);
        Ok(true)
    }

    pub fn start_frame_deferred<R: MailboxRuntime>(cursor: &mut Option<FrameDeferredCursor>, runtime: &mut R, handle: &RuntimeHandle<R>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        if let Some(owner) = cursor.as_mut() { if !owner.actions.close_retained_action_step(cx)? { return Ok(false); } }
        if cursor.as_ref().is_some_and(|owner| owner.closing) {
            #[cfg(not(target_arch = "wasm32"))]
            if cursor.as_ref().is_some_and(|owner| owner.has_staged_authority()) {
                let Some(mut interaction) = runtime.check_out_interaction("frame-deferred-action") else { return Ok(false) };
                let owner = cursor.as_mut().expect("closing cursor retained");
                let result = (|| {
                    owner.validate_original_retirement(cx)?;
                    semio_renderer_wgpu_shell_pointer::PointerCtx::of(&mut interaction.shell).close_fixed_staged_window(&mut owner.staged_window, &mut owner.staged_frontier, cx)
                })();
                runtime.return_interaction(interaction);
                if !result? { return Ok(false); }
                owner.staged_window_retiring = false;
            }
            if let Some(owner) = cursor.as_mut() { if !owner.close_step(cx)? { return Ok(false); } }
            if !frame_action_metadata(cx)? { return Ok(false); }
            cursor.take();
            return Ok(true);
        }
        if cx.should_yield() { return Ok(false); }
        Self::dispatch_frame_deferred(cursor, runtime, handle, cx)
    }

    fn dispatch_frame_deferred<R: MailboxRuntime>(cursor: &mut Option<FrameDeferredCursor>, runtime: &mut R, handle: &RuntimeHandle<R>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        let Some(cursor_value) = cursor.as_mut() else { return Ok(true) };
        if cursor_value.terminal_is_empty() {
            cursor.take();
            return Ok(true);
        }
        #[cfg(not(target_arch = "wasm32"))]
        if cursor_value.returning_original && !cursor_value.staged_window_retiring {
            if !cursor_value.close_original_step(cx)? { return Ok(false); }
            return Ok(false);
        }
        let Some(mailbox) = handle.upgrade().map(RuntimeMailbox) else { return Ok(false) };
        let checkout_site = cursor_value.checkout_site();
        let Some(mut interaction) = runtime.check_out_interaction(checkout_site) else { return Ok(false) };
        #[cfg(not(target_arch = "wasm32"))]
        if cursor_value.staged_window_retiring {
            let result = (|| {
                cursor_value.validate_original_retirement(cx)?;
                semio_renderer_wgpu_shell_pointer::PointerCtx::of(&mut interaction.shell).close_fixed_staged_window(&mut cursor_value.staged_window, &mut cursor_value.staged_frontier, cx)
            })();
            runtime.return_interaction(interaction);
            if !result? { return Ok(false); }
            cursor_value.staged_window_retiring = false;
            return Ok(false);
        }
        if !mailbox.reserve_interaction_future() {
            runtime.return_interaction(interaction);
            return Ok(false);
        }
        if !cursor_value.work_is_empty() {
            let admitted = cursor_value.admit_original(cx);
            let bound = match admitted {
                Ok(true) if interaction.input.original_clipboard_has_capacity() => bind_clipboard_dispatch(&mut interaction, cx, cursor_value.original.as_ref().expect("admitted deferred source").epoch),
                Ok(_) => Ok(false),
                Err(error) => Err(error),
            };
            match bound {
                Ok(true) => {},
                other => {
                    let _ = mailbox.0.completions.lock().unwrap_or_else(std::sync::PoisonError::into_inner).cancel_interaction_reservation();
                    runtime.return_interaction(interaction);
                    return other;
                }
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        if checkout_site == "frame-deferred-action" {
            if let Some(action) = cursor_value.actions.front().filter(|action| !action.cancelled) {
                let pointer = semio_renderer_wgpu_shell_pointer::PointerCtx::of(&mut interaction.shell);
                if pointer.is_fixed_staged_action(&action.descriptor) {
                    let result = pointer.advance_fixed_staged_window(&action.descriptor, &mut cursor_value.staged_window, &mut cursor_value.staged_frontier, cx);
                    match result {
                        Ok(true) => {},
                        other => {
                            if other.is_err() && cursor_value.has_staged_authority() { cursor_value.closing = true; }
                            let _ = mailbox.0.completions.lock().unwrap_or_else(std::sync::PoisonError::into_inner).cancel_interaction_reservation();
                            runtime.return_interaction(interaction);
                            return other;
                        }
                    }
                }
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let admission = if cursor_value.deferred_action_receipt.is_some() { Ok(false) } else { frame_action_metadata(cx) };
            match admission {
                Ok(true) => {}
                other => {
                    let _ = mailbox.0.completions.lock().unwrap_or_else(std::sync::PoisonError::into_inner).cancel_interaction_reservation();
                    runtime.return_interaction(interaction);
                    return other;
                }
            }
        }
        let Some(mut cursor_value) = cursor.take() else {
            runtime.return_interaction(interaction);
            return Ok(false);
        };
        let Some(mut work) = cursor_value.take_next() else {
            let _ = mailbox.0.completions.lock().unwrap_or_else(std::sync::PoisonError::into_inner).cancel_interaction_reservation();
            runtime.return_interaction(interaction);
            if !cursor_value.terminal_is_empty() {
                cursor_value.closing = true;
                *cursor = Some(cursor_value);
                return Ok(false);
            }
            return Ok(true);
        };
        #[cfg(not(target_arch = "wasm32"))]
        if let FrameDeferredWork::Action(action) = &mut work {
            if !action.cancelled {
                if let Err(mut receipt) = cursor_value.park_deferred_action_receipt(FrameActionReceiptOwner { receipt: action.receipt.take() }) {
                    action.receipt = receipt.receipt.take();
                    action.cancelled = true;
                    mailbox.record_frame_fault("frame deferred action receipt slot was occupied");
                }
            }
        }
        if matches!(work, FrameDeferredWork::ShellMaintenance) {
            if interaction.shell.surfaces.world3d_retirement_pending() {
                if let Err(error) = interaction.shell.surfaces.advance_world3d_retirement_step_in(cx) {
                    cursor_value.phase = 0;
                    cursor_value.shell_maintenance = true;
                    *cursor = Some(cursor_value);
                    let _ = mailbox.0.completions.lock().unwrap_or_else(std::sync::PoisonError::into_inner).cancel_interaction_reservation();
                    runtime.return_interaction(interaction);
                    return Err(error);
                }
                if let Some(fault) = interaction.shell.surfaces.world3d_retirement_fault() {
                    log_debug(&format!("[TRACE] retired terrain owner refused: {fault:?}"));
                    mailbox.record_frame_fault("retired terrain owner refused");
                }
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                match mailbox.try_spawn_frame_maintenance_reserved(FrameMaintenanceOwner::new(interaction, cursor_value)) {
                    Ok(()) => return Ok(true),
                    Err(refusal) => {
                        *runtime.pending_frame_maintenance_refusal_mut() = Some(refusal);
                        return Ok(false);
                    }
                }
            }
            #[cfg(target_arch = "wasm32")]
            {
                mailbox.spawn_frame_maintenance_reserved(async move {
                    cursor_value.shell_maintenance = semio_renderer_wgpu_shell_view_chrome::ChromeViewCtx::of(&mut interaction.shell).advance_chrome_maintenance_step();
                    if cursor_value.shell_maintenance {
                        cursor_value.phase = 0;
                    }
                    (interaction, cursor_value)
                });
                return Ok(true);
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            match mailbox.try_spawn_frame_deferred_reserved(FrameDeferredExecutionOwner::new(interaction, cursor_value, work)) {
                Ok(()) => return Ok(true),
                Err(mut owner) => {
                    let _ = mailbox.0.completions.lock().unwrap_or_else(std::sync::PoisonError::into_inner).cancel_interaction_reservation();
                    owner.cancel_current();
                    if let Some(cursor) = owner.cursor.as_mut() {
                        cursor.staged_window_retiring = cursor.has_staged_authority();
                        cursor.returning_original = cursor.original.is_some();
                    }
                    let Some((interaction, cursor_value)) = owner.take_pair() else { return Ok(false) };
                    runtime.return_interaction(interaction);
                    *cursor = Some(cursor_value);
                    return Ok(false);
                }
            }
        }
        #[cfg(target_arch = "wasm32")]
        mailbox.spawn_frame_deferred_reserved(async move {
            match work {
                FrameDeferredWork::ShellMaintenance => {}
                FrameDeferredWork::PumpSync => {
                    semio_renderer_wgpu_shell_pointer::PointerCtx::of(&mut interaction.shell).pump_sync_events().await;
                }
                FrameDeferredWork::Action(action) => {
                    if action.cancelled {
                        action.cancel();
                    } else {
                        let receipt = action.receipt;
                        let mut receipt_owner = FrameActionReceiptOwner { receipt };
                        match semio_renderer_wgpu_shell_pointer::PointerCtx::of(&mut interaction.shell).dispatch_gesture_action(action.descriptor).await {
                            Ok(()) => {
                                receipt_owner.settle(semio_renderer_wgpu_engine_text::text_editor::TextEditorActionOutcome::Accepted);
                            }
                            Err(error) => {
                                receipt_owner.settle(semio_renderer_wgpu_engine_text::text_editor::TextEditorActionOutcome::Refused(&error));
                                if let Some(receipt) = receipt {
                                    if receipt.abort_correlation_on_error {
                                        cursor_value.actions.cancel_correlation(receipt.token);
                                    }
                                }
                                log_debug(&format!("[TRACE] frame deferred action failed: {error}"));
                                interaction.shell.prefs.note_dispatch_fault(&error, &mut interaction.shell.chrome);
                            }
                        }
                    }
                }
                FrameDeferredWork::FlushTutorial => semio_renderer_wgpu_shell_pointer::PointerCtx::of(&mut interaction.shell).tutorial_flush_pending_document_ops().await,
                FrameDeferredWork::Settle => {
                    semio_renderer_wgpu_shell_pointer::PointerCtx::of(&mut interaction.shell).settle_pump_step().await;
                }
            }
            cursor_value.observe_pending_settle(|| semio_renderer_wgpu_shell_pointer::PointerCtx::of(&mut interaction.shell).settle_pump_pending());
            (interaction, cursor_value)
        });
        #[cfg(target_arch = "wasm32")]
        return Ok(true);
        #[allow(unreachable_code)]
        Ok(false)
    }

    pub fn apply_step<R: MailboxRuntime>(&mut self, runtime: &mut R, handle: &RuntimeHandle<R>,cx:&mut semio_framework_job::StepContext<'_>) -> Result<bool,semio_framework_job::OriginalTurnFailure> {
        if let Self::DispatchEvents(cursor) = self {
            log_debug(&format!("[TRACE] apply_step DispatchEvents present={} terminal-empty={:?}", cursor.is_some(), cursor.as_ref().map(RuntimeDispatchCursor::terminal_is_empty)));
        }
        match self {
            Self::DispatchEvents(cursor) => return Self::start_dispatch(cursor, runtime, handle, cx),
            Self::ResumeDispatch { interaction, cursor } => {
                if let Some(returned) = interaction.as_mut() {
                    if let Some(original) = cursor.as_ref() { original.validate_original(cx)?; }
                    if drive_clipboard_dispatch(returned, cx)? { return Ok(false); }
                }
                #[cfg(not(target_arch = "wasm32"))]
                if interaction.as_ref().and_then(|returned| returned.shell.docs.workspace_paste.as_ref()).is_some_and(|request| request.ready()) {
                    let Some(mailbox) = handle.upgrade().map(RuntimeMailbox) else { return Ok(false) };
                    if !frame_action_metadata(cx)? || !mailbox.reserve_interaction_future() {
                        return Ok(false);
                    }
                    mailbox.spawn_workspace_paste_reserved(cursor.take().expect("clipboard dispatch retains its source cursor"), interaction.take().unwrap());
                    return Ok(true);
                }
                if interaction.is_some() {
                    if !frame_action_metadata(cx)? { return Ok(false); }
                    runtime.return_interaction(interaction.take().unwrap());
                    return Ok(false);
                }
                return Self::start_dispatch(cursor, runtime, handle, cx);
            }
            Self::ResumeFrameDeferred { interaction, cursor } => {
                #[cfg(not(target_arch = "wasm32"))]
                if let (Some(returned), Some(owner)) = (interaction.as_mut(), cursor.as_mut()) {
                    if owner.has_staged_authority() {
                        owner.validate_original_retirement(cx)?;
                        if !semio_renderer_wgpu_shell_pointer::PointerCtx::of(&mut returned.shell).close_fixed_staged_window(&mut owner.staged_window, &mut owner.staged_frontier, cx)? { return Ok(false); }
                        owner.staged_window_retiring = false;
                        return Ok(false);
                    }
                }
                if let Some(returned) = interaction.as_mut() {
                    let returning = cursor.as_ref().is_some_and(|owner| owner.returning_original);
                    if let Some(owner) = cursor.as_ref().filter(|owner| owner.original.is_some()) {
                        if returning { owner.validate_original_retirement(cx)?; } else { owner.validate_original(cx)?; }
                    }
                    if !returning && drive_clipboard_dispatch(returned, cx)? { return Ok(false); }
                }
                #[cfg(not(target_arch = "wasm32"))]
                if !cursor.as_ref().is_some_and(|owner| owner.returning_original) && interaction.as_ref().and_then(|returned| returned.shell.docs.workspace_paste.as_ref()).is_some_and(|request| request.ready()) {
                    let Some(mailbox) = handle.upgrade().map(RuntimeMailbox) else { return Ok(false) };
                    if !frame_action_metadata(cx)? || !mailbox.reserve_interaction_future() {
                        return Ok(false);
                    }
                    let owner = FrameDeferredExecutionOwner::new(
                        interaction.take().unwrap(), cursor.take().expect("clipboard deferred work retains its source cursor"), FrameDeferredWork::WorkspacePaste,
                    );
                    return match mailbox.try_spawn_frame_deferred_reserved(owner) {
                        Ok(()) => Ok(true),
                        Err(mut owner) => {
                            let _ = mailbox.0.completions.lock().unwrap_or_else(std::sync::PoisonError::into_inner).cancel_interaction_reservation();
                            owner.work.take();
                            let (returned, original) = owner.take_pair().expect("refused clipboard work retained interaction");
                            *interaction = Some(returned);
                            *cursor = Some(original);
                            Ok(false)
                        }
                    };
                }
                if let Some(owner) = cursor.as_mut() { if !owner.close_original_step(cx)? { return Ok(false); } }
                if interaction.is_some() {
                    if !frame_action_metadata(cx)? { return Ok(false); }
                    runtime.return_interaction(interaction.take().unwrap());
                    return Ok(false);
                }
                return Self::start_frame_deferred(cursor, runtime, handle, cx);
            }
            #[cfg(not(target_arch = "wasm32"))]
            Self::RestoreInteraction(interaction) => {
                if interaction.is_some() {
                    if !frame_action_metadata(cx)? { return Ok(false); }
                    runtime.return_interaction(interaction.take().unwrap());
                    return Ok(false);
                }
                return Ok(true);
            }
            _ => {}
        }

        Ok((||{match self {
            Self::Applied => return true,
            #[cfg(not(target_arch = "wasm32"))]
            Self::FrameExecutionReturned => return true,
            Self::DispatchEvents(_)|Self::ResumeDispatch{..}=>unreachable!(),
            Self::Resize { width, height, dpr } => runtime.resize(*width, *height, *dpr),
            Self::ResumeFrameDeferred { .. } => unreachable!(),
            #[cfg(not(target_arch = "wasm32"))]
            Self::RestoreInteraction(_) => unreachable!(),
            #[cfg(not(target_arch = "wasm32"))]
            Self::MediaAction(action) => {
                let parsed = action.take().map(|json| semio_renderer_wgpu_shell_dock::parse_media_action(&json));
                if let Some(Err(error)) = &parsed {
                    log_debug(&format!("media action refused: {error}"));
                }
                if let Some(Ok(action)) = parsed {
                    let handle = handle.clone();
                    RuntimeMailbox::submit_interaction(runtime, &handle, Some("media-action"), move |mut interaction| async move {
                        let label = format!("{}/{}", action.controller_id, action.action);
                        if let Err(error) = semio_renderer_wgpu_shell_actions::ActionsCtx::of(&mut interaction.shell).dispatch_action(action).await {
                            log_debug(&format!("media action {label} refused: {error}"));
                        }
                        interaction
                    });
                }
            }
            #[cfg(not(target_arch = "wasm32"))]
            Self::NativeGeneration(offer) => {
                if offer.is_some() {
                    let Some(interaction) = runtime.check_out_interaction("native-generation-apply") else { return false };
                    let Some(mailbox) = handle.upgrade().map(RuntimeMailbox) else { runtime.return_interaction(interaction); return false };
                    if !mailbox.reserve_interaction_future() { runtime.return_interaction(interaction); return false; }
                    let offer = offer.take().expect("generation offer remains present");
                    mailbox.spawn_interaction_reserved(Some("native-generation-apply"), async move {
                        let mut interaction = interaction;
                        semio_renderer_wgpu_shell_actions::ActionsCtx::of(&mut interaction.shell).begin_native_generation(offer);
                        interaction
                    });
                }
            },
            #[cfg(not(target_arch = "wasm32"))]
            Self::PluginReload(result) => {
                if matches!(result, Some(Ok(_))) {
                    let Some(interaction) = runtime.check_out_interaction("plugin-reload-apply") else { return false };
                    let Some(mailbox) = handle.upgrade().map(RuntimeMailbox) else { runtime.return_interaction(interaction); return false };
                    if !mailbox.reserve_interaction_future() { runtime.return_interaction(interaction); return false; }
                    let Some(Ok(entries)) = result.take() else { unreachable!("checked reload result") };
                    mailbox.spawn_interaction_reserved(Some("plugin-reload-apply"), async move {
                        let mut interaction = interaction;
                        if let Err(error) = semio_renderer_wgpu_shell_actions::ActionsCtx::of(&mut interaction.shell).reload_changed_native_plugins(entries).await {
                            log_debug(&format!("wasm program hot reload refused: {error}"));
                        }
                        interaction
                    });
                } else if let Some(Err(error)) = result.take() {
                    log_debug(&format!("wasm program reload failed: {error}"));
                }
            },
        }
        true})())
    }
}
//#endregion 📮️RuntimeMailbox
