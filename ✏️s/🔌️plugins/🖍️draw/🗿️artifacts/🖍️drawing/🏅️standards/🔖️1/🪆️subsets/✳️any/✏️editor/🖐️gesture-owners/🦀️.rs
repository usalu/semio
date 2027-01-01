//! 🖐️ Drawing gesture budgets and per-instance registry.

use super::*;
use semio_framework_job::{InteractiveJobCloseStep, StepContext};
use semio_framework_job_registry::FixedOperationKey;
#[path = "🪟️windows/🦀️.rs"]
mod window_gestures;
pub use window_gestures::{DrawingGestureWindow, DrawingGestureWindows};

//#region 🧵️GestureOperationJobs
pub const DRAWING_GESTURE_TOOL_IDS: &[&str] = &["canvasPointerDown", "canvasPointerMove", "canvasPointerUp", "canvasDoubleClick", "canvasCommitDraft", "canvasDraftBackspace", "canvasEscape"];

pub const DRAWING_GESTURE_RAW_BYTES: usize = 16_384;

pub const DRAWING_GESTURE_RETAINED_BYTES: usize = 131_072;

/// 🎟️ One release turn that can retire a gesture owner's declared retained budget.
fn drawing_gesture_release_grant() -> semio_framework_value::retained_clone::RetainedCloneGrant {
    semio_framework_value::retained_clone::RetainedCloneGrant::one_release_turn(DRAWING_GESTURE_RETAINED_BYTES, 32)
}

/// 🛣️ Gesture publication lanes follow the artifact commit and Canvas transient.
pub(super) const DRAWING_GESTURE_PUBLICATION_CONTRACTS: &[semio_plugin::ArtifactToolPublicationContract] = &[
    semio_plugin::ArtifactToolPublicationContract { tool_id: "canvasPointerDown", lanes: &[semio_plugin::ArtifactToolPublicationLane::Presence, semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::WindowTransient] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "canvasPointerMove", lanes: &[semio_plugin::ArtifactToolPublicationLane::Presence, semio_plugin::ArtifactToolPublicationLane::Artifact] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "canvasPointerUp", lanes: &[semio_plugin::ArtifactToolPublicationLane::Presence, semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::WindowTransient] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "canvasDoubleClick", lanes: &[semio_plugin::ArtifactToolPublicationLane::Presence, semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::WindowTransient] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "canvasCommitDraft", lanes: &[semio_plugin::ArtifactToolPublicationLane::Presence, semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::WindowTransient] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "canvasDraftBackspace", lanes: &[semio_plugin::ArtifactToolPublicationLane::Presence, semio_plugin::ArtifactToolPublicationLane::Artifact] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "canvasEscape", lanes: &[semio_plugin::ArtifactToolPublicationLane::Presence, semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::WindowTransient] },
];

pub struct DrawingGestureOperationOwner {
    pub session: Option<DrawingSession>,
    pub(super) closing: bool,
    /// 🧾️ The first close gives up the session. Later turns return one budget page.
    unreleased_bytes: usize,
}

impl DrawingGestureOperationOwner {
    pub fn new(active_utility_id: &str, authoring_seed: &str) -> Self {
        Self { session: Some(DrawingSession::new(active_utility_id, authoring_seed)), closing: false, unreleased_bytes: DRAWING_GESTURE_RETAINED_BYTES }
    }
}

impl FixedOperationOwner for DrawingGestureOperationOwner {
    fn retained_bytes(&self) -> usize {
        DRAWING_GESTURE_RETAINED_BYTES
    }

    fn cancel(&mut self) {
        self.closing = true;
    }

    fn begin_close(&mut self) {
        self.closing = true;
    }

    fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{
        semio_framework_job::close_original_granted_step(cx,|grant|semio_framework_value::RetainedWorkOutcome{result:(||->Result<InteractiveJobCloseStep,semio_framework_value::ValueError>{
            let maximum_items=grant.maximum_items;let maximum_bytes=grant.maximum_release_bytes;
            if !self.closing || maximum_items == 0 || maximum_bytes == 0 {
                return Ok(InteractiveJobCloseStep::Blocked);
            }
            let released_items = usize::from(self.session.take().is_some());
            let released_bytes = self.unreleased_bytes.min(maximum_bytes);
            self.unreleased_bytes -= released_bytes;
            if released_items == 0 && released_bytes == 0 {
                return Ok(InteractiveJobCloseStep::Complete {progress:Default::default()});
            }
            Ok(InteractiveJobCloseStep::Pending { progress:semio_framework_value::retained_clone::RetainedCloneProgress {copied_items:released_items,released_bytes,..Default::default()} })
        })(),work:0})
    }

    fn terminal_is_empty(&self) -> bool {
        self.closing && self.session.is_none() && self.unreleased_bytes == 0
    }
}

pub(super) const DRAWING_GESTURE_OPERATION_SLOTS: usize = 64;

const DRAWING_PRESENCE_INTERVAL_MS: u64 = 66;

pub struct DrawingInstanceOperationOwner {
    pub operations: semio_framework_job_registry::FixedOperationRegistry<DrawingGestureOperationOwner, DRAWING_GESTURE_OPERATION_SLOTS>,
    pub windows: DrawingGestureWindows,
    pub(super) closing: bool,
    /// 📡️ The gesture last shared with other authors, and when.
    shared: canvas_pointer_down::DrawingSharedGesture,
    shared_at: u64,
    /// 🚪️ Sweep the slots before advancing the shared retirement cursor.
    close_begun: bool,
}

/// ⏳️ How long a hit test waits for the scene of its revision. The commands behind it run one at a time, so a hover, which the next move repeats, gives up
/// almost at once; a press is an intention and waits far longer than any scene takes to prepare, yet ends well before the host gives its command up (30 s).
const HOVER_PATIENCE_MS: u64 = 250;
const PRESS_PATIENCE_MS: u64 = 10_000;
/// 🪢️ The most steps a hit test waits where no clock answers.
const PATIENCE_STEPS: u32 = 1 << 20;
/// 🔁️ How often a press asks again after the document changed under its hit test.
const PRESS_ASKS_AGAIN: u64 = 3;

impl DrawingInstanceOperationOwner {
    pub fn new() -> Self {
        Self { operations: semio_framework_job_registry::FixedOperationRegistry::new(DRAWING_GESTURE_OPERATION_SLOTS * DRAWING_GESTURE_RETAINED_BYTES), windows: DrawingGestureWindows::default(), closing: false, shared: Default::default(), shared_at: 0, close_begun: false }
    }

    /// 🔀️ Whether the gesture under `key` outlives the document moving from `observed` to `live`: the same app instance, and
    /// no hit test or trace still reading the old geometry.
    pub fn carries_over(&mut self, key: FixedOperationKey, observed: SceneIdentity, live: SceneIdentity) -> bool {
        observed.instance != 0 && observed.instance == live.instance && self.operations.get_mut(key).and_then(|owner| owner.session.as_ref()).is_some_and(|session| session.point_query.is_none() && session.trace_pointer.is_none())
    }

    /// 🗑️ Cancels the owner under `key` and forgets the active gesture.
    fn abandon(&mut self, key: FixedOperationKey) {
        self.operations.cancel(key);
        self.windows.forget(key);
    }

    /// 🫳️ Whether `command` is a hover of an older revision than the session at rest: it has nothing left to say. A move while the session owns a press is never one, so a drag keeps every point.
    pub fn hover_is_superseded(&mut self, command: &DrawingCommand, source: SceneIdentity, window: Option<&str>) -> bool {
        if !matches!(command, DrawingCommand::CanvasPointerMove(_)) {
            return false;
        }
        let Some((active, observed)) = self.windows.active(self.windows.find(window, &self.operations)) else { return false };
        observed.instance == source.instance && source.generation < observed.generation && self.operations.get_mut(active).and_then(|owner| owner.session.as_ref()).is_some_and(|session| session.tool.at_rest())
    }

    /// 🚪️ Admits the live owner after retiring its slot's cancelled predecessor; `false` yields the turn while that retires.
    pub fn admit_live(&mut self, live_key: FixedOperationKey, utility: &str, seed: &str, context: &mut StepContext<'_>) -> Result<bool, Fault> {
        for _ in 0..DRAWING_GESTURE_OPERATION_SLOTS * 2 {
            if self.operations.can_admit(live_key, DRAWING_GESTURE_RETAINED_BYTES) {
                break;
            }
            if context.fuel_remaining() == 0 {
                return Ok(false);
            }
            let _ = context.with_retained_loan(drawing_gesture_release_grant(), |same| self.operations.close_step(same));
        }
        if !self.operations.can_admit(live_key, DRAWING_GESTURE_RETAINED_BYTES) && !self.operations.is_empty() {
            return Ok(false);
        }
        self.operations.admit(live_key, DrawingGestureOperationOwner::new(utility, seed)).map_err(|mut rejected| {
            rejected.owner.cancel();
            rejected.owner.begin_close();
            let _ = context.with_retained_loan(drawing_gesture_release_grant(), |same| rejected.owner.close_step(same));
            Fault::new(FaultOrigin::App, FaultCode::new("drawing.gesture.saturated"), "the fixed Drawing gesture operation authority is saturated")
        })?;
        Ok(true)
    }

    /// 📡️ The presence change the last dispatch calls for: at most one outline per DRAWING_PRESENCE_INTERVAL_MS while a
    /// gesture runs, and always the clearing one when it ends.
    pub(super) fn shared_gesture(&mut self) -> Option<DrawingPresenceMutation> {
        let active = self.windows.active(self.windows.current).or_else(|| self.windows.slots.iter().find_map(|slot| slot.active));
        let current = active.and_then(|(key, _)| self.operations.get_mut(key)).and_then(|owner| owner.session.as_ref()).map(DrawingSession::shared_gesture).unwrap_or_default();
        if current == self.shared { return None; }
        let now = semio_framework_job::default_now_ms().unwrap_or(0);
        let ending = current == Default::default();
        if !ending && now != 0 && now.saturating_sub(self.shared_at) < DRAWING_PRESENCE_INTERVAL_MS { return None; }
        (self.shared, self.shared_at) = (current.clone(), now);
        Some(DrawingPresenceMutation::Gesture { outline: current.outline, breaks: current.breaks, transform: current.transform })
    }

    /// 📢️ One dispatch step, its emit carrying what the gesture has to tell about other authors' changes.
    pub(super) fn dispatch(&mut self, payload: &DrawingGestureOperationPayload, context:&mut StepContext<'_>) -> Result<Option<(Emit<DrawingMutation, NoConfigMutation, NoDraftMutation>, DrawingCanvasWindowTransient)>, Fault> {
        let mut dispatched = self.dispatch_gesture(payload, context)?;
        if let Some((emit, _)) = dispatched.as_mut() {
            if let Some(original) = payload.original.as_ref() {
                let selection = original.interaction_state.selection.get(DRAWING_INTERACTION_DOMAIN).map(|selection| selection.ids.as_slice()).unwrap_or(&[]);
                semio_s_artifact_draw_drawing_editor_tool::place_in_entered_group(original.snapshot.as_ref(), selection, emit);
                semio_s_artifact_draw_drawing_mutations::admit_growth(original.snapshot.as_ref(), &emit.artifact_mutations)?;
            }
            let live = self.windows.active(self.windows.current).and_then(|(key, _)| self.operations.get_mut(key)).and_then(|owner| owner.session.as_mut()).and_then(|session| session.notice.take());
            emit.effects.extend(live.map(|message| semio_plugin::Effect::Notify { message }));
        }
        if let Some(original) = payload.original.as_ref() {
            let draft = self.windows.active(self.windows.current).and_then(|(key, _)| self.operations.get(key)).and_then(|owner| owner.session.as_ref()).filter(|session| session.drafting()).map(|session| session.active_utility_id.as_str());
            semio_s_artifact_draw_drawing_editor_tool::keep_open_draft(original.app_instance_id, original.context.view_state.as_deref().and_then(|view| view.window_id.as_deref()), &original.snapshot.id.to_string_owner(), draft);
        }
        Ok(dispatched)
    }

    fn dispatch_gesture(&mut self, payload: &DrawingGestureOperationPayload, context:&mut StepContext<'_>) -> Result<Option<(Emit<DrawingMutation, NoConfigMutation, NoDraftMutation>, DrawingCanvasWindowTransient)>, Fault> {
        let original = payload.original.as_ref().ok_or_else(|| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "drawing.gesture-payload-missing"))?;
        let source_identity = payload.source_identity;
        let command = original.command.as_ref();
        let snapshot = original.snapshot.as_ref();
        let config = original.config.as_ref();
        let view = original.context.view_state.as_deref().expect("admitted original Drawing Canvas view");
        let window_id = DrawingGestureWindows::canvas_window_id(view).ok_or_else(|| Fault::new(FaultOrigin::App, FaultCode::new("drawing.gesture.window"), "drawing canvas window is not addressed"))?;
        let slot = self.windows.reserve(Some(window_id), &self.operations).ok_or_else(|| Fault::new(FaultOrigin::App, FaultCode::new("drawing.gesture.saturated"), "the fixed Drawing window gesture authority is saturated"))?;
        self.windows.current = Some(slot);
        let continuing = matches!(command, DrawingCommand::CanvasPointerMove(_) | DrawingCommand::CanvasPointerUp(_)) || matches!(command, DrawingCommand::CanvasPointerDown(press) if press.checkpoint_pending_work.is_some());
        let captured = (continuing && view.window_input().is_none()).then(|| self.windows.slots[slot].active.and_then(|(key, _)| self.operations.get(key)).and_then(|owner| owner.session.as_ref()).filter(|session| session.continues_unarmed_tool()).map(|session| session.active_utility_id.clone())).flatten();
        let active_utility_id = captured.as_deref().unwrap_or_else(|| drawing_active_utility(view));
        let key = DrawingGestureWindows::operation_key(slot, original.operation.generation);
        let history = original.history.as_ref();
        let operation = semio_plugin::AppOperationContext {
            app_instance_id: original.app_instance_id,
            parent_document_id: original.parent_document_id.clone(),
            operation_id: original.operation.operation.0,
            generation: original.operation.generation.0,
            canonical_base_revision: original.canonical_base_revision,
            retained: original.retained,
            authoring_seed: original.authoring_seed.clone(),
        };
        if self.closing {
            return Err(Fault::new(FaultOrigin::App, FaultCode::new("drawing.gesture.closing"), "the Drawing gesture operation owner is closing"));
        }
        if self.hover_is_superseded(command, source_identity, Some(window_id)) {
            return Ok(Some((Emit::default(), canvas_window::transient::from_snapshot(original.context.window_transient.as_ref()))));
        }
        let selected = original.interaction_state.selection.get(DRAWING_INTERACTION_DOMAIN).map(|selection| selection.ids.as_slice()).unwrap_or(&[]);
        match command {
            DrawingCommand::CanvasPointerDown(press) if press.generation.is_none() && press.checkpoint_pending_work.is_some() => {
                let wanted = self.windows.slots[slot].active.and_then(|(key, _)| self.operations.get_mut(key)).and_then(|owner| owner.session.as_mut()).is_some_and(|session| session.pending_retry.take().is_some_and(|(asked, ids)| Some(asked) == press.checkpoint_pending_work && session.active_utility_id == active_utility_id && ids.as_slice() == selected));
                if !wanted {
                    if let Some((key, _)) = self.windows.slots[slot].active { self.abandon(key); }
                    return Ok(Some((Emit::default(), canvas_window::transient::from_snapshot(original.context.window_transient.as_ref()))));
                }
            }
            DrawingCommand::CanvasPointerMove(_) | DrawingCommand::CanvasPointerUp(_) => {
                let waiting = self.windows.slots[slot].active.and_then(|(key, _)| self.operations.get(key)).and_then(|owner| owner.session.as_ref()).is_some_and(|session| session.pending_retry.is_some());
                if waiting { return Ok(Some((Emit::default(), canvas_window::transient::from_snapshot(original.context.window_transient.as_ref())))); }
            }
            _ => { if let Some((key, _)) = self.windows.slots[slot].active { if let Some(session) = self.operations.get_mut(key).and_then(|owner| owner.session.as_mut()) { session.pending_retry = None; } } },
        }
        let mut moved = false;
        if let Some((active, observed_revision)) = self.windows.slots[slot].active {
            let same_utility = self.operations.get(active).and_then(|owner| owner.session.as_ref()).is_some_and(|session| session.window_id.as_deref() == Some(window_id) && session.active_utility_id == active_utility_id);
            moved = !observed_revision.matches(source_identity);
            if !same_utility || moved && !self.carries_over(active, observed_revision, source_identity) {
                self.abandon(active);
                moved = false;
            } else if moved {
                self.windows.slots[slot].active = Some((active, source_identity));
            }
        }
        let live_key = self.windows.slots[slot].active.map_or(key, |(active, _)| active);
        if self.operations.get(live_key).is_none() {
            if !self.admit_live(live_key, active_utility_id, &operation.authoring_seed, context)? {
                return Ok(None);
            }
            self.windows.slots[slot].active = Some((live_key, source_identity));
        }
        let retained = self.operations.get_mut(live_key).ok_or_else(|| Fault::new(FaultOrigin::App, FaultCode::new("drawing.gesture.owner"), "the exact Drawing gesture owner changed before its bounded reducer step"))?;
        let session = retained.session.as_mut().ok_or_else(|| Fault::new(FaultOrigin::App, FaultCode::new("drawing.gesture.owner"), "the Drawing gesture session is already closing"))?;
        session.identity_cancel=Some(context.cancel_token());
        session.source_identity=Some(source_identity);
        if session.window_id.as_deref() != Some(window_id) { session.window_id = Some(window_id.to_string()); }
        if let Some(view) = original.context.view_state.as_deref() { session.labels = semio_plugin::resolve_labels::<semio_s_artifact_draw_drawing_editor_interaction::terminology::DrawingPlayLabels>(view); }
        session.window_config = canvas_window::config::from_snapshot(original.context.window_config.as_ref());
        session.window_transient = canvas_window::transient::from_snapshot(original.context.window_transient.as_ref());
        if let DrawingCommand::CanvasPointerDown(press) = command { session.touch = press.pointer_type.as_deref() == Some("touch"); }
        if moved { session.rebase(snapshot); }
        session.base = Some(canvas_pointer_down::DrawingToolBase { document: original.snapshot.clone(), operation: Some(operation.clone()) });
        if let DrawingCommand::CanvasPointerMove(pointer) = command { session.snapping.suspended = pointer.ctrl || pointer.meta;
            session.translating = pointer.space;
            session.snapping.view = Some([pointer.width, pointer.height]); }
        if active_utility_id=="pen" && matches!(command,DrawingCommand::CanvasPointerDown(_)) { session.interaction.ids=original.interaction_state.selection.get(DRAWING_INTERACTION_DOMAIN).map(|selection|selection.ids.as_slice().to_vec()).unwrap_or_default(); }
        if session.tool.context().points_overflowed {
            self.abandon(live_key);
            return Err(Fault::new(FaultOrigin::App, FaultCode::new("drawing.gesture.point-capacity"), "the fixed Drawing gesture point capacity was exceeded"));
        }
        if let DrawingCommand::CanvasPointerDown(press) = command {
            if press.generation.is_none() && session.point_query.as_ref().is_none_or(|query| query.command_id != command.command_id()) {
                session.point_query = None;
                if ["pressing", "dragging"].iter().any(|state| session.tool.matches(state)) {
                    let _ = session.cancel();
                }
            }
        }
        if let Some(query) = session.point_query.as_mut() {
            if query.command_id != command.command_id() {
                return Err(Fault::new(FaultOrigin::App, FaultCode::new("drawing.gesture.query-owner"), "a retained Drawing point query rejects a different command owner"));
            }
            semio_s_artifact_draw_drawing_scene_mounted::prepare_query(source_identity,snapshot);
            let mut gone=false;
            let admitted=semio_s_artifact_draw_drawing_scene_mounted::with_query(source_identity,|status,borrowed|match status {
                semio_s_artifact_draw_drawing_scene::identity::admission::SceneAdmissionStatus::Pending=>Ok(None),
                semio_s_artifact_draw_drawing_scene::identity::admission::SceneAdmissionStatus::Ready=>{
                    let borrowed=borrowed.unwrap();
                    if query.traversal_complete{query.cursor.validate_cache(&borrowed)?;Ok(Some(true))}
                    else{Ok(Some(query.cursor.advance(snapshot,&borrowed)))}
                },
                status=>{
                    gone=matches!(status,semio_s_artifact_draw_drawing_scene::identity::admission::SceneAdmissionStatus::Stale|semio_s_artifact_draw_drawing_scene::identity::admission::SceneAdmissionStatus::Unavailable);
                    Err(Fault::from("drawing.operation.pointer-geometry-is-unavailable-or-changed"))
                },
            });
            let admitted=match admitted{Ok(admitted)=>admitted,Err(fault)=>{
                let(hover,window_transient)=(query.hover,session.window_transient.clone());
                self.windows.slots[slot].waiting=None;
                if !gone { self.abandon(live_key); return Err(fault) }
                if hover { self.abandon(live_key); return Ok(Some((Emit::default(),window_transient))) }
                let DrawingCommand::CanvasPointerDown(press)=command else { self.abandon(live_key); return Err(fault) };
                let asked=press.checkpoint_pending_work.unwrap_or(0);
                if press.generation.is_some()||asked>=PRESS_ASKS_AGAIN { self.abandon(live_key); return Err(fault) }
                session.point_query=None;
                let _ = session.cancel();
                session.pending_retry=Some((asked+1,selected.to_vec()));
                let mut emit=Emit::default();
                emit.effects.push(canvas_pointer_down::ask_again(press,asked+1));
                return Ok(Some((emit,window_transient)))
            }};
            let Some(complete)=admitted else{
                let patience=if query.hover{HOVER_PATIENCE_MS}else{PRESS_PATIENCE_MS};
                let now=semio_framework_job::default_now_ms();
                let(since,steps)=match self.windows.slots[slot].waiting{Some((key,since,steps))if key==live_key=>(since,steps.saturating_add(1)),_=>(now,1)};
                self.windows.slots[slot].waiting=Some((live_key,since,steps));
                if since.zip(now).is_some_and(|(since,now)|now.saturating_sub(since)>=patience)||steps>PATIENCE_STEPS{
                    let(hover,window_transient)=(query.hover,session.window_transient.clone());
                    self.windows.slots[slot].waiting=None;self.abandon(live_key);
                    return if hover{Ok(Some((Emit::default(),window_transient)))}else{Err(Fault::new(FaultOrigin::App,FaultCode::new("drawing.gesture.press-unanswered"),"the Drawing scene of the pressed revision did not become ready"))};
                }
                return Ok(None)
            };
            self.windows.slots[slot].waiting=None;
            if !query.traversal_complete {
                if !complete {
                    return Ok(None);
                }
                if query.cursor.overflowed {
                    let error=query.cursor.failure.clone().unwrap_or_else(||"drawing.operation.query-exceeds-result-capacity".into());
                    session.point_query = None;
                    self.abandon(live_key);
                    return Err(Fault::new(FaultOrigin::App, FaultCode::new("drawing.gesture.query"), error));
                }
                query.traversal_complete = true;
                return Ok(None);
            }
            let ids=original.interaction_state.selection.get(DRAWING_INTERACTION_DOMAIN).map(|selection|selection.ids.as_slice()).unwrap_or(&[]);
            let point_ids=original.interaction_state.selection.get(DRAWING_POINT_DOMAIN).map(|selection|selection.ids.as_slice()).unwrap_or(&[]);
            match session.prepare_grab(snapshot,ids,point_ids) {
                Ok(false)=>return Ok(None),
                Err(fault)=>{ self.abandon(live_key); return Err(fault); },
                Ok(true)=>{},
            }
            if session.point_query.as_ref().is_some_and(|query|query.constrained) && session.tool.matches("pressing") && session.node_marquee.is_none() {
                session.escape()?;
            }
            let query=session.point_query.as_mut().expect("retained point query");
            let targets = match query.publication_step() {
                canvas_pointer_down::DrawingQueryPublication::Pending => return Ok(None),
                canvas_pointer_down::DrawingQueryPublication::Complete(targets) => targets,
                canvas_pointer_down::DrawingQueryPublication::Fault => {
                    session.point_query = None;
                    self.abandon(live_key);
                    return Err(Fault::new(FaultOrigin::App, FaultCode::new("drawing.gesture.query-output-capacity"), "the fixed Drawing interaction output capacity was exceeded"));
                }
            };
            let query = session.point_query.take().expect("the exact published query remains retained");
            let mut emit = Emit::default();
            if let Some(point) = query.text_at {
                let hit = query.cursor.best.as_ref().map(|candidate| candidate.layer_id.as_str());
                let opened = match hit.map(|id| session.begin_text_edit(snapshot, id, &operation).map(|opened| opened.then_some(id))).transpose() {
                    Ok(opened) => opened.flatten(),
                    Err(fault) => { self.abandon(live_key); return Err(fault); }
                };
                match opened {
                    Some(id) => emit.effects.push(canvas_pointer_down::interaction_select_effect(&[id.to_string()], "replace")),
                    None => session.place_text(point, None, &operation),
                }
            }
            else if query.sample {
                if let Some(source)=query.cursor.best.as_ref().and_then(|candidate|semio_s_artifact_draw_drawing_model::find_drawing_layer(snapshot,&candidate.layer_id)) {
                    let style=semio_s_artifact_draw_drawing_editor_commands::style_transfer::DrawingStyle::paint(source);
                    match semio_s_artifact_draw_drawing_editor_commands::style_transfer::style_operations(snapshot,ids,&style) {
                        Ok(operations)=>if !operations.is_empty() {emit=Emit::mutations(operations);},
                        Err(fault)=>{self.abandon(live_key);return Err(fault);}
                    }
                }
            }
            else if query.node_selection.is_some() {emit.effects.push(canvas_pointer_down::point_selection_effect_from_targets(targets));}
            else if !query.preserve_selection {
                if !query.hover && query.cursor.best.is_none() && query.cursor.hits.is_empty() && semio_s_artifact_draw_drawing_scene_mounted::with_query(source_identity,|_,borrowed|borrowed.is_some_and(|borrowed|borrowed.scene.unpicked())) { emit.effects.push(semio_plugin::Effect::Notify { message: session.labels.hit_areas_full.as_str().to_owned() }); }
                else if query.marquee && query.cursor.hits.is_empty() { emit.effects.push(semio_plugin::Effect::Notify { message: session.labels.frame_took_nothing.as_str().to_owned() }); }
                emit.effects.push(if query.hover {canvas_pointer_down::interaction_hover_effect_from_targets(targets)}else {canvas_pointer_down::interaction_select_effect_from_targets(targets,&query.merge)});
            }
            if matches!(command,DrawingCommand::CanvasPointerDown(press)if press.generation.is_none()&&press.checkpoint_pending_work.is_some())&&query.text_at.is_none(){let _=session.cancel();}
            let window_transient = session.window_transient.clone();
            if session.tool.at_rest() && session.trace_pointer.is_none() && !session.pen_hovering() {
                self.abandon(live_key);
            }
            return Ok(Some((emit, window_transient)));
        }
        if let DrawingCommand::CanvasPointerDown(pointer) = command {
            if active_utility_id=="eyedropper" {
                let (x,y) = canvas_pointer_down::canvas_point_to_world(&session.window_config.viewport,pointer.x,pointer.y,pointer.width,pointer.height);
                let tolerance = session.pick_pixels() / session.window_config.viewport.zoom.max(1e-6);
                let mut query = canvas_pointer_down::DrawingPointQuery::new(command.command_id(),canvas_pointer_down::TracePointerJob::new_query(snapshot,[x,y],tolerance,false),false,"replace".into(),false);
                query.sample=true;
                session.point_query = Some(query);
                return Ok(None);
            }
            if (active_utility_id=="editNodes" || active_utility_id=="selectDirect") && pointer.generation.is_none() && !session.tool.matches("cropping") {
                let (x,y) = canvas_pointer_down::canvas_point_to_world(&session.window_config.viewport,pointer.x,pointer.y,pointer.width,pointer.height);
                let world = [x,y];
                session.press(canvas_pointer_down::DrawingPointer { utility:active_utility_id.into(),world,shift:pointer.shift,alt:pointer.alt,ctrl:pointer.ctrl,meta:pointer.meta })?;
                let tolerance = session.pick_pixels() / session.window_config.viewport.zoom.max(1e-6);
                let mut query = canvas_pointer_down::DrawingPointQuery::new(command.command_id(),canvas_pointer_down::TracePointerJob::new_query(snapshot,world,tolerance,false),false,"replace".into(),false);
                query.cursor.node_editing=active_utility_id=="editNodes";
                query.point_pick_mode=if pointer.shift {semio_s_artifact_draw_drawing_editor_interaction::points::PointPickMode::Toggle} else if pointer.ctrl || pointer.meta {semio_s_artifact_draw_drawing_editor_interaction::points::PointPickMode::Add} else {semio_s_artifact_draw_drawing_editor_interaction::points::PointPickMode::Replace};
                query.constrained=pointer.shift || active_utility_id=="selectDirect" && (pointer.ctrl || pointer.meta);
                query.centered=pointer.alt;
                query.pick_deep=(pointer.ctrl || pointer.meta) && active_utility_id!="editNodes";
                query.pick_below=pointer.alt && active_utility_id!="editNodes";
                query.cursor.retain_selection_bounds(original.interaction_state.selection.get(DRAWING_INTERACTION_DOMAIN).map(|selection|selection.ids.as_slice()).unwrap_or(&[]))?;
                query.drag_start = Some(world);
                session.point_query = Some(query);
                return Ok(None);
            }
        }
        if let DrawingCommand::CanvasPointerMove(payload) = command {
            if session.tool.at_rest() {
                let [x, y] = payload.last_sample();
                let (world_x, world_y) = canvas_pointer_down::canvas_point_to_world(&session.window_config.viewport, x, y, payload.width, payload.height);
                let tolerance = session.pick_pixels() / session.window_config.viewport.zoom.max(1e-6);
                if session.active_utility_id == "pen" {
                    session.interaction.ids = original.interaction_state.selection.get(DRAWING_INTERACTION_DOMAIN).map(|selection| selection.ids.as_slice().to_vec()).unwrap_or_default();
                    if session.hover_pen([world_x, world_y], payload.alt) {
                        return Ok(Some((Emit::default(), session.window_transient.clone())));
                    }
                }
                session.point_query = Some(canvas_pointer_down::DrawingPointQuery::new(
                    command.command_id(),
                    canvas_pointer_down::TracePointerJob::new_query(snapshot, [world_x, world_y], tolerance, session.active_utility_id == "selectDirect"),
                    true,
                    "replace".into(),
                    false,
                ));
                return Ok(None);
            }
        }
        let document_owner = original.snapshot.clone();
        let retained_emit = match command {
            DrawingCommand::CanvasPointerMove(pointer) if session.tool.matches("pressing") || session.tool.matches("dragging") => {
                let [x,y] = pointer.last_sample();
                let (x,y) = canvas_pointer_down::canvas_point_to_world(&session.window_config.viewport,x,y,pointer.width,pointer.height);
                Some(Some(session.sample([x,y],pointer.shift,pointer.alt)?))
            }
            DrawingCommand::CanvasPointerMove(payload) if session.tool.matches("marqueeing") && session.tool.context().method == "lasso" => Some(session.advance_lasso_move(payload)?),
            DrawingCommand::CanvasPointerUp(payload) if payload.cancelled => Some(Some(session.cancel())),
            DrawingCommand::CanvasPointerUp(payload) => {
                let fallback = canvas_pointer_down::canvas_point_to_world(&session.window_config.viewport, payload.x, payload.y, payload.width, payload.height);
                let (world_x, world_y) = if matches!(session.active_utility_id.as_str(), "pencil" | "brush" | "eraser") { canvas_pointer_down::freehand_world_pair(payload.world_x, payload.world_y, fallback)? } else { fallback };
                let pointer = canvas_pointer_down::DrawingPointer { utility: session.active_utility_id.clone(), world: [world_x, world_y], shift: payload.shift, alt: payload.alt, ctrl: payload.ctrl, meta: payload.meta };
                let base = canvas_pointer_down::DrawingToolBase { document: document_owner, operation: Some(operation.clone()) };
                let mut released = session.release(command.command_id(), pointer, base)?;
                if let Some(emit) = released.as_mut() {
                    session.interaction.options = original.interaction_state.selection.get(semio_s_artifact_draw_drawing_editor_interaction::DRAWING_OPTION_DOMAIN).map(|selection| selection.ids.as_slice().to_vec()).unwrap_or_default();
                    semio_s_artifact_draw_drawing_editor_commands::edit_selection::panel::dragged(snapshot, session, &operation, payload.alt, emit)?;
                }
                Some(released)
            }
            DrawingCommand::CanvasDoubleClick(payload) if !session.drafting() && payload.width > 0.0 && payload.height > 0.0 && matches!(active_utility_id, "selectDirect" | "selectMarquee" | "selectLasso") && original.interaction_state.selection.get(DRAWING_INTERACTION_DOMAIN).is_some_and(|selection| matches!(selection.ids.as_slice(), [id] if matches!(semio_s_artifact_draw_drawing_model::find_drawing_layer(snapshot, id), Some(semio_s_artifact_draw_drawing_model::DrawingLayerNode::Group(_))))) => {
                let (world_x, world_y) = canvas_pointer_down::canvas_point_to_world(&session.window_config.viewport, payload.x, payload.y, payload.width, payload.height);
                let tolerance = session.pick_pixels() / session.window_config.viewport.zoom.max(1e-6);
                let mut query = canvas_pointer_down::DrawingPointQuery::new(command.command_id(), canvas_pointer_down::TracePointerJob::new_query(snapshot, [world_x, world_y], tolerance, false), false, "replace".into(), false);
                query.pick_enter = true;
                session.point_query = Some(query);
                Some(None)
            }
            DrawingCommand::CanvasDoubleClick(_) | DrawingCommand::CanvasCommitDraft(_) => {
                let base = canvas_pointer_down::DrawingToolBase { document: document_owner, operation: Some(operation.clone()) };
                session.interaction.ids = original.interaction_state.selection.get(DRAWING_INTERACTION_DOMAIN).map(|selection| selection.ids.as_slice().to_vec()).unwrap_or_default();
                Some(Some(session.finish_draft_or_edit_text(base)?))
            }
            DrawingCommand::CanvasDraftBackspace(_) if !session.drafting() => {
                let ids=original.interaction_state.selection.get(DRAWING_INTERACTION_DOMAIN).map(|selection|selection.ids.as_slice()).unwrap_or(&[]);
                let point_ids=original.interaction_state.selection.get(DRAWING_POINT_DOMAIN).map(|selection|selection.ids.as_slice()).unwrap_or(&[]);
                Some(Some(delete_selection::plan(snapshot,active_utility_id,ids,point_ids,session.labels)?))
            }
            _ => None,
        };
        if let Some(retained_emit) = retained_emit {
            let Some(mut emit) = retained_emit else { return Ok(None) };
            emit.effects.extend(session.notice.take().map(|message| semio_plugin::Effect::Notify { message }));
            let window_transient = session.window_transient.clone();
            if session.tool.at_rest() && session.trace_pointer.is_none() && session.point_query.is_none() && session.pending_retry.is_none() {
                self.abandon(live_key);
            }
            return Ok(Some((emit, window_transient)));
        }
        if matches!(command, DrawingCommand::CanvasEscape(_)) { session.interaction.ids = original.interaction_state.selection.get(DRAWING_INTERACTION_DOMAIN).map(|selection| selection.ids.as_slice().to_vec()).unwrap_or_default(); }
        let doc = ArtifactView::with_operation(snapshot, history, operation);
        let cfg = ConfigView { snapshot: config, window: None };
        let mut emit = match command {
            DrawingCommand::CanvasPointerDown(payload) => canvas_pointer_down::handle(payload, &doc, &cfg, session),
            DrawingCommand::CanvasPointerMove(payload) => {
                use semio_framework::kernel::UiDirtyScope;
                let pencil_preview = session.tool.matches("sketching");
                let mut emit = canvas_pointer_move::handle(payload, &doc, &cfg, session)?;
                if pencil_preview && matches!(&emit.ui_scope, UiDirtyScope::Full) {
                    emit.ui_scope = UiDirtyScope::Partial {
                        window_bodies: vec![DRAWING_PLAY_BODY_COMPOSITE.to_string()],
                        panel_bodies: Vec::new(),
                        utilities: false,
                        tools: false,
                        engagements: false,
                        measures: false,
                        labels: false,
                    };
                }
                Ok(emit)
            }
            DrawingCommand::CanvasPointerUp(_) | DrawingCommand::CanvasDoubleClick(_) | DrawingCommand::CanvasCommitDraft(_) => unreachable!("retained Drawing gesture commands returned above"),
            DrawingCommand::CanvasDraftBackspace(payload) => canvas_draft_backspace::handle(payload, &doc, &cfg, session),
            DrawingCommand::CanvasEscape(payload) => canvas_escape::handle(payload, &doc, &cfg, session),
            _ => Err(Fault::new(FaultOrigin::App, FaultCode::new("drawing.gesture.command"), "the retained Drawing gesture owner rejects non-gesture commands")),
        }?;
        if session.tool.context().points_overflowed {
            self.abandon(live_key);
            return Err(Fault::new(FaultOrigin::App, FaultCode::new("drawing.gesture.point-capacity"), "the fixed Drawing gesture point capacity was exceeded"));
        }
        emit.effects.extend(session.notice.take().map(|message| semio_plugin::Effect::Notify { message }));
        let window_transient = session.window_transient.clone();
        if session.tool.at_rest() && session.trace_pointer.is_none() && session.pending_retry.is_none() {
            self.abandon(live_key);
        }
        Ok(Some((emit, window_transient)))
    }

    pub fn preview_projection(&mut self, source_identity: SceneIdentity, window_id: Option<&str>, active_utility: &str, unarmed: bool) -> Option<DrawingGesturePreview> {
        let slot = self.windows.find(window_id, &self.operations)?;
        let (key, observed_revision) = self.windows.slots[slot].active?;
        if !observed_revision.matches(source_identity) && !self.carries_over(key, observed_revision, source_identity) {
            self.abandon(key);
            return None;
        }
        let session = self.operations.get_mut(key).and_then(|owner| owner.session.as_mut())?;
        if session.window_id.as_deref() != window_id { return None; }
        if session.active_utility_id != active_utility && !(unarmed && (session.continues_unarmed_tool())) {
            self.abandon(key);
            return None;
        }
        if session.tool.at_rest() && session.trace_pointer.is_none() && session.point_query.is_none() && session.pending_retry.is_none() && !session.pen_hovering() {
            self.abandon(key);
            return None;
        }
        Some(session.preview())
    }
}

impl semio_plugin::ArtifactInstanceOperationOwner for DrawingInstanceOperationOwner {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn retire_window(&mut self, instance: u32, window: &str) {
        semio_s_artifact_draw_drawing_editor_tool::modes::edit::windows::canvas::mark_picture_window(instance, window);
        if let Some(slot) = self.windows.find(Some(window), &self.operations) {
            if let Some((key, identity)) = self.windows.slots[slot].active {
                if identity.instance == instance { self.abandon(key); }
            }
        }
        semio_s_artifact_draw_drawing_editor_tool::keep_open_draft(instance, Some(window), "", None);
        semio_s_artifact_draw_drawing_editor_tool::keep_held_nudge(instance, Some(window), "", None);
    }

    fn retirement_demands(&self, _body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        use semio_framework_value::RetirementDemand;
        if !self.closing {
            return Ok(RetirementDemand { copy_bytes: size_of::<bool>(), depth: 1, ..Default::default() });
        }
        Ok(if self.operations.is_empty() { Default::default() } else { RetirementDemand { release_bytes: DRAWING_GESTURE_RAW_BYTES, depth: 4, ..Default::default() } })
    }

    fn maintenance_step(&mut self,cx:&mut StepContext<'_>,_grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Result<semio_plugin::PluginLifecycleStep, semio_plugin::PluginLifecycleFailure> {
        for _ in 0..DRAWING_GESTURE_OPERATION_SLOTS {
            match self.operations.close_step(cx)? {
                InteractiveJobCloseStep::Pending { progress } if progress == Default::default() && !self.operations.is_empty() => continue,
                InteractiveJobCloseStep::Blocked => return Ok(semio_plugin::PluginLifecycleStep::Blocked { reason: "Drawing gesture close owner awaits a non-empty grant" }),
                InteractiveJobCloseStep::Pending { progress } => return Ok(semio_plugin::PluginLifecycleStep::Progress(progress)),
                InteractiveJobCloseStep::Complete { progress } => return Ok(semio_plugin::PluginLifecycleStep::Complete(progress)),
            }
        }
        Ok(semio_plugin::PluginLifecycleStep::Progress(Default::default()))
    }

    fn close_step(&mut self,cx:&mut StepContext<'_>,grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Result<semio_plugin::PluginLifecycleStep, semio_plugin::PluginLifecycleFailure> {
        if !self.closing {
            let grant = semio_plugin::app::original_lifecycle_grant(cx, grant);
            let demand = self.retirement_demands(grant.maximum_copy_bytes)?;
            if cx.retirement_should_yield() || !semio_plugin::app::plugin_grant_funds(demand, grant) {
                return Ok(semio_plugin::PluginLifecycleStep::AwaitingInput { reason: "Drawing instance close requires its original close flag grant" });
            }
            let progress = semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
            cx.consume_retained(progress)?;
            cx.consume_fuel(1);
            self.closing = true;
            for slot in &self.windows.slots {
                if let Some((key, identity)) = slot.active {
                    if let Some(window) = self.operations.get(key).and_then(|owner| owner.session.as_ref()).and_then(|session| session.window_id.as_deref()) {
                        semio_s_artifact_draw_drawing_editor_tool::keep_open_draft(identity.instance, Some(window), "", None);
                        semio_s_artifact_draw_drawing_editor_tool::keep_held_nudge(identity.instance, Some(window), "", None);
                    }
                }
            }
            self.windows.clear();
            return Ok(if self.operations.is_empty() { semio_plugin::PluginLifecycleStep::Complete(progress) } else { semio_plugin::PluginLifecycleStep::Progress(progress) });
        }
        if self.operations.is_empty() {
            return Ok(semio_plugin::PluginLifecycleStep::Complete(Default::default()));
        }
        if !self.close_begun {
            for _ in 0..DRAWING_GESTURE_OPERATION_SLOTS {
                self.operations.begin_close_step();
            }
            self.close_begun = true;
        }
        self.maintenance_step(cx,grant)
    }

    fn terminal_is_empty(&self) -> bool {
        self.closing && self.operations.is_empty()
    }
}
//#endregion 🧵️GestureOperationJobs
