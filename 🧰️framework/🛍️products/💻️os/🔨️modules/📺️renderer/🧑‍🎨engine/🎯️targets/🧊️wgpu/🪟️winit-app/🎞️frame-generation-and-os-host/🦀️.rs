//! 🎞️ Frame generation and os host: the render frame operation id, the frame generation and scheduler redraw helpers, the host event enqueue, the `OsHost` window delegate and impls, the cursor and ime mapping and `run_native`. See [`super`].

use super::*;
use semio_renderer_wgpu_frame_job::frame_demand::{detached_world_retirement_ready, frame_build_admitted_line, FrameDemand};
#[path = "⏱️present-share/🦀️.rs"]
mod present_share;

impl present_share::PresentBudget for semio_framework_job::StepContext<'_> {
    fn should_yield(&self) -> bool { self.should_yield() || self.is_cancelled() || self.retained_grant().maximum_items == 0 }
    fn remaining(&self) -> u64 { self.fuel_remaining() }
    fn charge(&mut self) { self.consume_fuel(1); }
}

/// 🎟️ Records measured copy debits where a frame opportunity approaches its received stock.
fn trace_frame_copy<T>(
    cx: &mut semio_framework_job::StepContext<'_>,
    stage: &'static str,
    run: impl FnOnce(&mut semio_framework_job::StepContext<'_>) -> Result<T, semio_framework_job::OriginalTurnFailure>,
) -> Result<T, semio_framework_job::OriginalTurnFailure> {
    let offered = cx.retained_grant().maximum_copy_bytes;
    if offered >= 65_536 || !semio_framework_job::runtime_diagnostics_enabled() {
        return run(cx);
    }
    let before = cx.retained_progress().copied_bytes;
    let result = run(cx);
    let spent = cx.retained_progress().copied_bytes.saturating_sub(before);
    if spent != 0 || result.is_err() {
        semio_renderer_wgpu_host_base::log_debug_diagnostic(&format!(
            "[TRACE] renderer frame copy stage={stage} offered={offered} spent={spent} remaining={} refused={}",
            cx.retained_grant().maximum_copy_bytes, result.is_err()
        ));
    }
    result
}

/// ⏱️ P1e: this process has exactly one renderer frame callback (`OsHost::redraw`, below) — one
/// `OperationId` allocated once, lazily, on first frame, rather than a fresh one per call (an
/// `OperationId` names a logical operation across its `Generation`s, not one single call).
fn render_frame_operation_id() -> semio_framework_trace::OperationId {
    static ID: std::sync::OnceLock<semio_framework_trace::OperationId> = std::sync::OnceLock::new();
    *ID.get_or_init(semio_framework_trace::allocate_operation_id)
}

/// 📮️ Runtime completions one host tick may apply before it must go on and present.
const RUNTIME_APPLY_TICK_CREDITS: u32 = 8;

/// 🔢️ Advances a mounted frame generation once and permanently refuses exhaustion.
pub(super) fn advance_frame_generation(generation: &mut u64) -> bool {
    let Some(next) = generation.checked_add(1) else { return false };
    *generation = next;
    true
}

/// 🔔️ Schedules one deferred refresh after the live build relinquishes its generation.
#[cfg(any(test, not(target_arch = "wasm32")))]
pub(super) fn schedule_worker_refresh(scheduler: &mut ui_render::FrameScheduler, generation: &mut u64, pending: &mut bool, hold: FrameGenerationHold) -> bool {
    if !*pending || hold == FrameGenerationHold::UnderLiveBuild {
        return true;
    }
    *pending = false;
    scheduler.invalidate(InvalidationReason::RESOURCE_READY);
    advance_frame_generation(generation)
}

pub(super) fn collect_scheduler_redraw(scheduler: &mut ui_render::FrameScheduler, pending_reason: &mut Option<InvalidationReason>, now: f64) -> Option<InvalidationReason> {
    let reason = ui_host::should_request_redraw(scheduler, now)?;
    if let Some(pending) = pending_reason.as_mut() {
        pending.insert(reason);
    } else {
        *pending_reason = Some(reason);
    }
    Some(reason)
}

pub(super) fn invalidate_scheduler_redraw(
    scheduler: &mut ui_render::FrameScheduler,
    pending_reason: &mut Option<InvalidationReason>,
    now: f64,
    reason: InvalidationReason,
) -> Option<InvalidationReason> {
    scheduler.invalidate(reason);
    collect_scheduler_redraw(scheduler, pending_reason, now)
}

/// 🔢️ Whether THIS enqueue may renumber the frame generation.
///
/// The generation names the INPUT STATE a build is answering, and a build, its presentation witness
/// and its raster witness are all pinned to it — so it may advance freely while nothing is building
/// ([`FrameGenerationHold::Free`]) and must not move at all while a build is live
/// ([`FrameGenerationHold::UnderLiveBuild`]).
///
/// 🩸️ Every pointer move used to renumber it unconditionally. `FrameBuildHandle::poll_runtime_on_original_caller`
/// reads a moved generation as `frame build superseded` and CANCELS the in-flight build from phase 0
/// — 28 supersessions per converging edit, a measured 26 % tax on a chain the input had nothing to do
/// with (10.69 s with the pointer still against 14.51 s with it moving 5×/s, ticket
/// 26/09/09/PROCEDURAL-3D-END-TO-END, `📓️wgpu-edit-convergence-perf-2026-09-14.md` §6). The event is
/// still enqueued and the scheduler still invalidated either way: holding the NUMBER is not dropping
/// the INPUT, and the build that finishes is immediately followed by one admitted at the newest
/// generation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum FrameGenerationHold {
    Free,
    UnderLiveBuild,
}

/// 📥️ The exact mounted event-callback core, split from `OsHost` only so its latency contract can
/// be stress-tested without constructing a platform window or GPU surface.
pub(super) fn enqueue_host_event(events: &mut ui_host::EventQueue, scheduler: &mut ui_render::FrameScheduler, ui_token: ui_host::UiThreadToken, frame_generation: &mut u64, hold: FrameGenerationHold, event: DispatchEvent) -> ui_host::EnqueueOutcome {
    enqueue_host_input(events, scheduler, ui_token, frame_generation, hold, event, false)
}

fn enqueue_host_input(events: &mut ui_host::EventQueue, scheduler: &mut ui_render::FrameScheduler, ui_token: ui_host::UiThreadToken, frame_generation: &mut u64, hold: FrameGenerationHold, event: DispatchEvent, ordered: bool) -> ui_host::EnqueueOutcome {
    let _watchdog = semio_framework_trace::Watchdog::start("os_renderer_event", render_frame_operation_id(), semio_framework_trace::Generation(*frame_generation), semio_framework_trace::InteractiveStage::UiEvent);
    let mut next_generation = *frame_generation;
    if hold == FrameGenerationHold::Free && !advance_frame_generation(&mut next_generation) {
        return ui_host::EnqueueOutcome::Overflow;
    }
    let outcome = if ordered { events.enqueue_ordered(ui_token, event) } else { events.enqueue(ui_token, event) };
    if outcome != ui_host::EnqueueOutcome::Accepted {
        return outcome;
    }
    *frame_generation = next_generation;
    scheduler.invalidate(InvalidationReason::INPUT_STATE);
    outcome
}

#[cfg(target_arch = "wasm32")]
impl OsHost {
    /// 🔴️ Whether the document holds edits the store never acknowledged; the browser page asks before it unloads.
    pub fn host_unsaved(&self) -> bool {
        semio_renderer_wgpu_shell_window_actions::host_unsaved()
    }

    /// 🧾️ Reserves the queue and generation credits for a validated browser wire page.
    pub fn prepare_browser_events(&mut self, events: usize, metrics: usize) -> bool {
        let transitions = events.saturating_add(metrics);
        (self.frame_generation_hold() != FrameGenerationHold::Free || self.frame_generation.checked_add(transitions as u64).is_some())
            && self.events.prepare_ordered_batch(self.ui_token, events, metrics)
    }

    /// 🪢️ Admits a browser event at the position preserved by the transport's coalescer.
    pub fn enqueue_browser_event(&mut self, event: DispatchEvent) -> ui_host::EnqueueOutcome {
        let hold = self.frame_generation_hold();
        enqueue_host_input(&mut self.events, &mut self.scheduler, self.ui_token, &mut self.frame_generation, hold, event, true)
    }
}

/// 📐️ The mounted resize-callback core, isolated for the same window-free latency proof as
/// [`enqueue_host_event`]. GPU surface reconfiguration remains the immediate platform-only step.
pub(super) fn enqueue_host_metrics(
    events: &mut ui_host::EventQueue,
    scheduler: &mut ui_render::FrameScheduler,
    ui_token: ui_host::UiThreadToken,
    frame_generation: &mut u64,
    hold: FrameGenerationHold,
    physical_width: u32,
    physical_height: u32,
    scale_factor: f32,
) -> ui_host::EnqueueOutcome {
    let _watchdog = semio_framework_trace::Watchdog::start("os_renderer_metrics", render_frame_operation_id(), semio_framework_trace::Generation(*frame_generation), semio_framework_trace::InteractiveStage::UiEvent);
    let mut next_generation = *frame_generation;
    if hold == FrameGenerationHold::Free && !advance_frame_generation(&mut next_generation) {
        return ui_host::EnqueueOutcome::Overflow;
    }
    let outcome = events.enqueue_metrics(ui_token, physical_width, physical_height, scale_factor);
    if outcome != ui_host::EnqueueOutcome::Accepted {
        return outcome;
    }
    *frame_generation = next_generation;
    scheduler.invalidate(InvalidationReason::VIEWPORT);
    outcome
}

//#region 🔖️WindowDelegate for OsHost
impl WindowDelegate for OsHost {
    /// 🚫️async: U1 run-to-completion frame transaction — see ticket 26/08/20 📌️important.md
    fn scheduler_mut(&mut self) -> &mut ui_render::FrameScheduler {
        &mut self.scheduler
    }

    /// 📥️ P3a (INTERACTIVE-JOB-RUNTIME-REFACTOR, ui-thread-isolation): the enqueue-only replacement
    /// for the old "spawn one heap-allocated future per event" path — every event now goes through
    /// [`ui_host::EventQueue::enqueue`], which coalesces replaceable state (pointer move, scroll) into
    /// fixed `Copy` slots and bounds discrete events (pointer down/up, key, ime, paste) to
    /// [`ui_host::DISCRETE_QUEUE_CAPACITY`] — a genuine reduction from "one allocation per pointer-move
    /// tick during a drag" to "zero allocations for replaceable state, one bounded push for discrete
    /// events." `redraw()` (below) drains this queue once per frame and dispatches the WHOLE batch
    /// through a single `spawn_app_task` call, same coarse "any input event may have changed something"
    /// invalidation rule as before. Wrapped in a `semio_framework_trace::Watchdog` against
    /// `InteractiveStage::UiEvent`'s 1ms soft target — the ticket's own UI-event-callback gate.
    /// 🚫️async: U1 — the enqueue itself never awaits; the batched dispatch this feeds is the boundary-
    /// async exception U1 itself carves out.
    fn handle_event(&mut self, event: DispatchEvent) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            if self.route_media_input(&event) {
                return;
            }
        }
        let hold = self.frame_generation_hold();
        if enqueue_host_event(&mut self.events, &mut self.scheduler, self.ui_token, &mut self.frame_generation, hold, event) == ui_host::EnqueueOutcome::Overflow {
            semio_renderer_wgpu_host_base::log_debug("os_host: discrete input queue overflow — a redraw has not drained in a while");
        }
    }

    /// 📐️ P5e funnels metrics through both the input queue and the fixed generation-qualified
    /// surface lane. This callback only publishes the newest scalar owner; worker preparation and the
    /// one UI-capability surface step advance from redraw opportunities.
    /// 🚫️async: U1 run-to-completion frame transaction — see ticket 26/08/20 📌️important.md
    fn handle_metrics(&mut self, metrics: WindowMetrics) {
        let hold = self.frame_generation_hold();
        if enqueue_host_metrics(&mut self.events, &mut self.scheduler, self.ui_token, &mut self.frame_generation, hold, metrics.physical.width, metrics.physical.height, metrics.scale_factor) != ui_host::EnqueueOutcome::Accepted {
            return;
        }
        let (width, height) = metrics.logical_size();
        let _ = self.surface_resize.enqueue(metrics.physical.width, metrics.physical.height, metrics.scale_factor);
        let dpr = metrics.scale_factor;
        let _ = self.runtime.enqueue_apply(Some("window-metrics"), true, semio_renderer_wgpu_runtime_mailbox::RuntimeApply::Resize { width, height, dpr });
    }

    /// 🖼️ P3/P5 mounted split: `build_and_publish_snapshot` drains bounded input and non-blockingly
    /// polls/submits the worker-owned `AppRuntime::frame` transaction. `present_snapshot` acquires
    /// the latest immutable snapshot and applies only UI-capability directives. A stalled worker
    /// therefore preserves the last valid presentation without extending this callback.
    /// 🚫️async: U1 run-to-completion frame transaction — see ticket 26/08/20 📌️important.md
    fn redraw(&mut self, _reason: InvalidationReason) -> RedrawOutcome {
        let _watchdog = semio_framework_trace::Watchdog::start("os_renderer_present", render_frame_operation_id(), semio_framework_trace::Generation(self.frame_generation), semio_framework_trace::InteractiveStage::UiPresent);
        self.present_snapshot(self.clock.now_seconds())
    }

    /// 🚫️async: U1 run-to-completion frame transaction — see ticket 26/08/20 📌️important.md
    fn close_requested(&mut self) -> bool {
        semio_renderer_wgpu_shell_window_actions::request_host_close()
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl OsHost {
    /// 🎞️ Offers one input event to the transport controls of the native media slots first: a press on a control, the drag of a range, its release, the keys of the focused slot and the assistive-technology actions on a media window are theirs and never reach the app. A cut goes to the shell as a media action through the runtime mailbox, the same `dispatch_action` route the UI intents take; whatever a control changed asks its windows to repaint.
    fn route_media_input(&mut self, event: &DispatchEvent) -> bool {
        use semio_renderer_wgpu_media_presenter::{MediaAccessibility, MediaPointer};
        let route = match event {
            DispatchEvent::PointerDown { x, y, button: PointerButton::Primary, .. } => self.native_media.pointer(MediaPointer::Down, *x, *y),
            DispatchEvent::PointerMove { x, y, .. } => self.native_media.pointer(MediaPointer::Move, *x, *y),
            DispatchEvent::PointerUp { x, y, button: PointerButton::Primary, .. } => self.native_media.pointer(MediaPointer::Up, *x, *y),
            DispatchEvent::KeyDown { key, modifiers, .. } => self.native_media.key(key, modifiers.shift, modifiers.ctrl, modifiers.alt, modifiers.meta),
            DispatchEvent::Accessibility { target, event } => {
                let event = match event {
                    ui_render::AccessibilityEvent::Focus => MediaAccessibility::Focus,
                    ui_render::AccessibilityEvent::Blur => MediaAccessibility::Blur,
                    ui_render::AccessibilityEvent::Activate => MediaAccessibility::Activate,
                    ui_render::AccessibilityEvent::Value(text) => MediaAccessibility::Value(text.clone()),
                };
                self.native_media.accessibility(&target.window_id, &target.node_key, event)
            }
            _ => return false,
        };
        if !route.taken {
            return false;
        }
        if let Some(action) = route.action {
            let _ = self.runtime.enqueue_apply(None, true, semio_renderer_wgpu_runtime_mailbox::RuntimeApply::MediaAction(Some(action)));
        }
        self.request_media_paint(self.native_media.windows());
        !route.pass_through
    }

    /// 🎞️ Asks the retained UI engine to repaint `windows` on its next frame; the drawing of a media slot lives in the node's paint, which only runs for a dirty window.
    fn request_media_paint(&mut self, windows: Vec<String>) {
        if windows.is_empty() {
            return;
        }
        semio_renderer_wgpu_contracts::UI_ENGINE.with(|cell| {
            let mut engine = cell.borrow_mut();
            for window in &windows {
                engine.request_paint(window);
            }
        });
        self.scheduler.invalidate(InvalidationReason::PAINT | InvalidationReason::ANIMATION);
    }
}

impl OsHost {
    /// 🛶️ Event closure requires real host, frame worker, presenter and snapshot publication quiescence.
    pub(super) fn original_event_terminal_is_empty(&self)->bool{self.events.is_empty()&&!self.frame_ready&&!self.surface_resize.has_work()&&!crate::os_host::component_surface_close_occupied()&&self.frame_build.original_event_terminal_is_empty()&&!self.presenter.has_pending_presentation()&&self.original_snapshot.is_none()&&self.snapshot_sink.original_event_terminal_is_empty()&&self.runtime.original_event_terminal_is_empty()}
    /// 🔢️ The one place that answers whether an input callback may renumber the frame generation —
    /// the same `has_live_session()` predicate `redraw_core` already honours below, so the law
    /// ("it advances when input changes, and when a redraw finds no build to invalidate — never
    /// underneath a live one") is enforced at BOTH of its two writers instead of one.
    fn frame_generation_hold(&self) -> FrameGenerationHold {
        if self.frame_build.has_live_session() {
            FrameGenerationHold::UnderLiveBuild
        } else {
            FrameGenerationHold::Free
        }
    }

    /// 🔔️ Wakes the host immediately and retains one refresh while the live build proceeds.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn note_worker_wake(&mut self, pending: &mut bool) {
        *pending = true;
        self.scheduler.invalidate(InvalidationReason::RESOURCE_READY);
        self.flush_worker_wake(pending);
    }

    /// ♻️ Applies the retained worker refresh when the frame generation becomes available.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn flush_worker_wake(&mut self, pending: &mut bool) {
        let hold = self.frame_generation_hold();
        if !schedule_worker_refresh(&mut self.scheduler, &mut self.frame_generation, pending, hold) {
            self.present_fault = Some("frame generation exhausted".to_string());
        }
    }

    /// 🧭️ Reads every owner that can owe the next tick a frame build.
    #[cfg(target_arch = "wasm32")]
    fn frame_demand(&self,invalidated:bool)->FrameDemand{let r=&self.runtime;FrameDemand{invalidated,first_frame:self.frame_generation==0,input_queued:!self.events.is_empty()&&!r.board_recovery_faulted(),frame_ready:self.frame_ready,live_build:self.frame_build.has_live_session(),presentation_pending:self.presenter.has_pending_presentation(),surface_resize:self.surface_resize.has_work(),snapshot_retained:self.original_snapshot.is_some(),component_close:crate::os_host::component_surface_close_occupied(),cursor_wake:self.cursor_wake_requested.is_some(),runtime_pending:r.has_progressable_applies()||!r.board_recovery_faulted()&&(r.has_pending_icon_svg_preview()||r.has_pending_board_cache_retirement_work()||r.has_pending_board_receipt_work()||r.has_pending_text_work()||r.has_pending_world3d_work()||r.has_pending_raster_selection_work()||r.has_pending_settle())}}

    #[cfg(target_arch = "wasm32")]
    pub fn redraw_offscreen_worker(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<crate::os_host::BrowserRedrawOutcome>,semio_framework_job::OriginalTurnFailure>{
        let invalidated=self.scheduler.should_render(self.clock.now_seconds()).is_some();
        let demand=self.frame_demand(invalidated);
        if demand.is_demanded() { trace_frame_copy(cx, "prepare redraw", |cx| self.prepare_redraw(cx))?; }
        if !trace_frame_copy(cx, "publish prior snapshot", |cx| self.snapshot_sink.publish_on_original_caller(cx))? { return Ok(None); }
        if demand.is_demanded() { trace_frame_copy(cx, "build and present", |cx| self.build_and_publish_snapshot_on_original_caller(cx, demand))?; }
        if !trace_frame_copy(cx, "publish current snapshot", |cx| self.snapshot_sink.publish_on_original_caller(cx))? { return Ok(None); }
        let _ = self.present_snapshot(self.clock.now_seconds());
        let Some(snapshot) = trace_frame_copy(cx, "borrow snapshot output", |cx| self.snapshot_sink.acquire_output_on_original_caller(cx))? else { return Ok(None); };
        let cursor_css=semio_ui_wgpu_hosting::cursor::semio_cursor_css(snapshot.snapshot().accepted_cursor,snapshot.snapshot().accepted_theme_dark);
        Ok(Some(crate::os_host::BrowserRedrawOutcome{cursor_css,media_slots:snapshot}))
    }

    /// 🔢️ The frame generation names the INPUT STATE a build is answering, so it advances when input
    /// changes (`enqueue_host_event`/`enqueue_host_metrics`) and when a redraw finds no build to
    /// invalidate — never underneath a live one.
    ///
    /// 🩸️ The same original caller now drives native and browser frame continuation. Renumbering inputs on every tick previously left a build
    /// therefore superseded one tick after it was admitted and could never take a second step: on
    /// 6118 exactly one build ever ran (`frame build admitted generation=Generation(3)`), the next
    /// tick superseded it, and the shell produced no further frame for the rest of the session
    /// (ticket 26/09/09/PROCEDURAL-3D-END-TO-END, `📓️wgpu-runtime-mailbox-dispatch-2026-09-13.md`).
    fn prepare_redraw(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<(), semio_framework_job::OriginalTurnFailure> {
        if self.frame_ready {
            self.frame_ready = false;
        } else if !self.frame_build.has_live_session() {
            if !advance_frame_generation(&mut self.frame_generation) {
                self.present_fault = Some("frame generation exhausted".to_string());
            }
        }
        self.surface_resize.drive_one(cx)?;
        if self.presenter.surface_resize_available() {
            if let Some(candidate) = self.surface_resize.take_ready() {
                if let Err(candidate) = self.presenter.begin_surface_resize(candidate) {
                    let _ = self.surface_resize.restore_ready(candidate);
                }
            }
        }
        if !self.presenter.surface_resize_step() || self.surface_resize.has_work() {
            self.scheduler.invalidate(InvalidationReason::VIEWPORT);
        }
        Ok(())
    }

    pub(super) fn redraw_on_original_caller(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<RedrawOutcome,semio_framework_job::OriginalTurnFailure>{
        if cx.should_yield(){return Ok(RedrawOutcome{cursor:CursorRequest::Default,ime:None})}
        self.prepare_redraw(cx)?;
        let now = self.clock.now_seconds();
        if !self.snapshot_sink.publish_on_original_caller(cx)?{return Ok(RedrawOutcome{cursor:CursorRequest::Default,ime:None})}
        self.build_and_publish_snapshot_on_original_caller(cx,FrameDemand{invalidated:true,..FrameDemand::default()})?;
        Ok(self.present_snapshot(now))
    }
}

/// 🖼️ `build_and_publish_snapshot`/`present_snapshot` are inherent methods because only
/// `present_snapshot` owns the UI presentation capability; worker frame construction is reached
/// through the bounded `FrameBuildHandle` mailbox.
impl OsHost {
    /// 🏗️ The coordinator half — drains bounded input, launches async reduction, polls the capacity-one
    /// frame mailbox, submits the next worker transaction, and publishes the newest available cursor
    /// revision. Product traversal, layout, tessellation, and prepared packet construction execute in
    /// the worker closure; only `AppPresenter::present` realizes GPU/platform directives here.
    ///
    /// 🖱️ The snapshot keeps the generic five-value host cursor beside the accepted 14-value product
    /// cursor and its accepted theme. Native already applies the product pair during presentation;
    /// the browser projects the same pair through `semio_cursor_css` after this publication.
    /// 🚫️async: U1 run-to-completion frame transaction — see ticket 26/08/20 📌️important.md
    ///
    /// 🧵️ `poll_runtime_on_original_caller` never waits: it accepts a fresh completed frame or leaves the
    /// last presentation in place, then schedules at most one worker-owned frame transaction.
    ///
    /// 🩺️ The presentation gate decides whether a frame build runs at all, and a frame build is the
    /// ONLY thing that pumps the runtime mailbox — so a gate stuck shut is indistinguishable from
    /// "input never dispatched" unless it says who is holding it.
    ///
    /// 🖼️ Drive the present cursor for the rest of this tick's interactive share instead of one
    /// phase per redraw. `AppPresentCursor` walks begin-GPU → engine surfaces → uploads → command
    /// pages → submit one phase at a time; at one phase per browser frame a single presentation
    /// took seconds, during which `admit_next_frame` refuses to build the next frame at all, so
    /// the shell advanced roughly one frame every two seconds. Every prepared GPU opportunity
    /// inside the loop is still priced by its own two-millisecond ceiling
    /// (`🖱️ui/🎯️targets/🧊️wgpu/🖍️draw/🎮️execution/🦀️.rs` `admit_prepared_gpu_opportunity`), so the loop cannot
    /// hide an over-ceiling submit (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
    pub fn pump_frame_inputs(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<(),semio_framework_job::OriginalTurnFailure>{
        if detached_world_retirement_ready(
            self.frame_build.has_live_session(),
            self.presenter.has_pending_presentation(),
            crate::os_host::component_surface_close_pending(),
            self.presenter.detached_world_gpu_return_pending(),
        ) && self.presenter.advance_retired_world3d_step(&self.runtime, cx)? {
            self.scheduler.invalidate(InvalidationReason::RESOURCE_READY);
        }
        if !self.presenter.holds_presented_input_publication(){let _=self.runtime.pump_pending_applies(RUNTIME_APPLY_TICK_CREDITS,cx)?;}
        #[cfg(not(target_arch="wasm32"))]{let _=self.runtime.pump_native_asset();let _=self.with_asset_decode_context(|runtime,asset_cx|runtime.asset_decode_step(asset_cx))?;}
        if !self.presenter.detached_world_gpu_return_pending() && self.advance_component_surface_close(cx)?{self.scheduler.invalidate(InvalidationReason::RESOURCE_READY);}
        #[cfg(not(target_os = "wasi"))]
        if !crate::os_host::component_surface_close_pending() && !cx.should_yield() && self.runtime.pump_icon_svg_preview(self.clock.now_seconds(), cx) {
            cx.consume_fuel(1);
            self.scheduler.invalidate(InvalidationReason::RESOURCE_READY);
        }
        if !self.events.is_empty(){let _=self.runtime.enqueue_dispatch_on_original_caller(&mut self.events,self.frame_generation,cx)?;}
        if self.runtime.has_pending_queued_actions() || self.runtime.has_pending_board_receipt_work() || self.runtime.has_pending_board_cache_retirement_work() { self.scheduler.invalidate(InvalidationReason::RESOURCE_READY); }
        Ok(())
    }

    /// 🎟️ Business authority is lent unchanged while presentation generation only selects freshness.
    fn build_and_publish_snapshot_on_original_caller(&mut self,cx:&mut semio_framework_job::StepContext<'_>,demand:FrameDemand)->Result<(),semio_framework_job::OriginalTurnFailure>{
        if cx.should_yield(){return Ok(())}
        trace_frame_copy(cx, "pending input", |cx| self.pump_frame_inputs(cx))?;
        self.presenter.note_pending_input((!self.events.is_empty() && !self.runtime.board_dispatch_blocked())||self.runtime.has_runnable_applies());
        if !crate::os_host::component_surface_close_pending(){
            if self.presenter.detached_world_gpu_return_pending() { return Ok(()); }
            let inputs=self.runtime.frame_inputs(semio_renderer_wgpu_host_base::app_now_ms());
            let generation=semio_framework_trace::Generation(self.frame_generation);
            self.runtime.observe_presentation_input_generation(generation.0);
            let runtime=self.runtime.clone();
            let mut failure=None;let mut produced=false;let live_before=self.frame_build.has_live_session();let frame_build=&mut self.frame_build;
            let _=self.presenter.admit_next_frame(||match trace_frame_copy(cx, "frame job", |cx| frame_build.poll_runtime_on_original_caller(runtime, inputs, generation, cx)){Ok(frame)=>{produced=frame.is_some();frame},Err(original)=>{failure=Some(original);None}});
            if let Some((unit, phase, offered, posted, reserved_delta)) = semio_renderer_wgpu_frame_job::take_frame_copy_failure() {
                semio_renderer_wgpu_host_base::log_debug_diagnostic(&format!(
                    "[TRACE] renderer frame copy unit={unit} phase={phase} offered={offered} posted={posted} reserved_delta={reserved_delta}"
                ));
            }
            if !live_before&&(produced||self.frame_build.has_live_session()){semio_renderer_wgpu_host_base::log_debug(&frame_build_admitted_line(generation.0,demand));}
            if let Some(original)=failure{return Err(original)}
        }
        if self.runtime.has_pending_queued_actions() || self.runtime.has_pending_board_receipt_work() || self.runtime.has_pending_board_cache_retirement_work() { self.scheduler.invalidate(InvalidationReason::RESOURCE_READY); }
        trace_frame_copy(cx, "snapshot candidate", |cx| self.publish_presented_snapshot_on_original_caller(cx))?;
        Ok(())
    }


    /// 📮️ The actual completed media body enters paid snapshot publication without serialization or a vector clone.
    fn publish_presented_snapshot_on_original_caller(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<(),semio_framework_job::OriginalTurnFailure>{
        if cx.should_yield(){return Ok(())}
        if self.original_snapshot.is_some(){if !self.snapshot_sink.retain_original_publication(&mut self.original_snapshot,cx)?{self.scheduler.invalidate(InvalidationReason::RESOURCE_READY)}return Ok(())}
        if !self.snapshot_sink.publish_on_original_caller(cx)?{self.scheduler.invalidate(InvalidationReason::RESOURCE_READY);return Ok(())}
        let grant=cx.retained_grant();if grant.maximum_items==0||grant.maximum_depth==0{return Ok(())}
        let present_deadline_us=cx.now_us().map_or(cx.deadline_us(),|now|now.saturating_add(semio_framework_job::INTERACTIVE_STEP_CEILING_US / 2));
        let present_fuel=cx.fuel_remaining();let mut presented=None;
        cx.with_original_work_loan(present_fuel,present_deadline_us,|present_cx|{
            presented=present_share::drive_present_share(present_cx,|present_cx|{
                let result = trace_frame_copy(present_cx, "presenter opportunity", |cx| self.presenter.present_step(cx));
                let again=matches!(&result,Ok(semio_renderer_wgpu_frame_presentation::AppPresentStep::Pending));
                let publication=matches!(&result,Ok(semio_renderer_wgpu_frame_presentation::AppPresentStep::Complete{..}));
                (result,again,publication)
            });
            Ok(())
        })?;
        let Some(presented)=presented else {self.scheduler.invalidate(InvalidationReason::RESOURCE_READY);return Ok(())};
        match presented{
            Ok(semio_renderer_wgpu_frame_presentation::AppPresentStep::Complete{generation,cursor,theme_dark,fullscreen,cursor_wake,retained_control_deadline,shell_clock_deadline,has_animated_primitives,media_slots})=>{
                let _latency=semio_renderer_wgpu_host_base::frame_latency::FrameLatencyTimer::start(semio_renderer_wgpu_host_base::frame_latency::FrameLatencyAuthority::renderer_frame(generation.0),semio_renderer_wgpu_host_base::frame_latency::FrameLatencyStage::SnapshotPublish,1);
                self.original_snapshot=Some(semio_renderer_wgpu_host_plumbing::render_snapshot::RenderSnapshot::new(0,semio_cursor_to_request(cursor),cursor,theme_dark,semio_renderer_wgpu_scene_state::canvas_text_ime()).with_media_slots(media_slots));
                cx.consume_retained(semio_framework_value::RetainedCloneProgress{copied_items:1,..Default::default()})?;cx.consume_fuel(1);
                self.animation_clock.accept(has_animated_primitives);self.animation_clock.sync(&mut self.scheduler,self.clock.now_seconds());self.runtime.publish_retained_control_deadline(retained_control_deadline);self.runtime.publish_shell_clock_deadline(shell_clock_deadline);self.platform_fullscreen=fullscreen;
                if let Some(token)=cursor_wake{if self.runtime.acknowledge_world_cursor_wake(&token){self.retain_cursor_wake_directive(token);self.scheduler.invalidate(InvalidationReason::RESOURCE_READY)}}
                #[cfg(not(target_os = "wasi"))]
                if self.runtime.reconcile_icon_svg_previews(|key| self.presenter.raster_is_resident(key)) {
                    self.scheduler.invalidate(InvalidationReason::RESOURCE_READY);
                }
                if generation.0!=self.frame_generation{self.scheduler.invalidate(InvalidationReason::INPUT_STATE)}
            },
            Ok(semio_renderer_wgpu_frame_presentation::AppPresentStep::Pending|semio_renderer_wgpu_frame_presentation::AppPresentStep::RetryRuntime)=>self.scheduler.invalidate(InvalidationReason::RESOURCE_READY),
            Ok(semio_renderer_wgpu_frame_presentation::AppPresentStep::AwaitingRuntime|semio_renderer_wgpu_frame_presentation::AppPresentStep::Idle)=>{},
            Err(original)=>return Err(original),
        }Ok(())
    }

    /// 📤️ The PRESENT half — atomically acquires the newest published snapshot (never blocks, never
    /// waits: if nothing newer landed since the last call it re-presents the same one — the ticket's
    /// governing rule verbatim) and applies its cursor/IME directives plus this file's deadline
    /// sources. This is the bounded, ≤2ms-budget half of `redraw`; expensive frame construction
    /// happens in the worker transaction submitted by `build_and_publish_snapshot`.
    /// 🚫️async: U1 run-to-completion frame transaction — see ticket 26/08/20 📌️important.md
    fn present_snapshot(&mut self, now: f64) -> RedrawOutcome {
        let (cursor, ime) = self.snapshot_sink.with_current(|snapshot| (snapshot.cursor, snapshot.ime)).unwrap_or((CursorRequest::Default, None));
        #[cfg(not(target_arch = "wasm32"))]
        {
            let slots = self.snapshot_sink.with_current(|snapshot| snapshot.media_slots.clone()).unwrap_or_default();
            let windows = self.native_media.present(&slots, now);
            self.request_media_paint(windows);
        }
        semio_renderer_wgpu_host_plumbing::deadlines::sync_presented_deadlines(&mut self.scheduler, &mut self.animation_clock, self.runtime.retained_control_deadline(now), now, self.presenter.awaiting_runtime());

        let blink = semio_renderer_wgpu_scene_state::canvas_text_wake(semio_renderer_wgpu_scene_state::canvas_text_clock_ms());
        self.scheduler.replace_deadline(semio_renderer_wgpu_host_plumbing::deadlines::CANVAS_CARET_CLOCK, blink.map(|seconds| ui_render::Deadline { due: now + seconds, reason: InvalidationReason::INPUT_STATE }));

        #[cfg(not(target_os = "wasi"))]
        self.scheduler.replace_deadline(semio_renderer_wgpu_host_plumbing::deadlines::ICON_SVG_RETRY_CLOCK, self.runtime.icon_svg_retry_deadline().map(|due| ui_render::Deadline { due, reason: InvalidationReason::RESOURCE_READY }));

        #[cfg(not(target_arch = "wasm32"))]
        if self.hot_swap.is_due(now) {
            self.scheduler.request_deadline(now + semio_renderer_wgpu_host_plumbing::deadlines::NATIVE_HOT_SWAP_POLL_SECONDS, InvalidationReason::RESOURCE_READY);
        }

        RedrawOutcome { cursor, ime }
    }
}

/// 🖱️ Narrows `AppRuntime`'s cursor for the generic host outcome. The accepted product
/// cursor and theme remain intact in `RenderSnapshot` for browser presentation.
// 🚫️async: U1 run-to-completion frame transaction — see ticket 26/08/20 📌️important.md
fn semio_cursor_to_request(cursor: semio_ui_wgpu_hosting::cursor::SemioCursor) -> CursorRequest {
    use semio_ui_wgpu_hosting::cursor::SemioCursor as S;
    match cursor {
        S::Default | S::EwResize | S::NsResize | S::NwseResize | S::NeswResize | S::Crosshair | S::CrosshairCentered | S::NotAllowed => CursorRequest::Default,
        S::Pointer | S::Selectable | S::Foldable => CursorRequest::Pointer,
        S::Grab => CursorRequest::Grab,
        S::Grabbing | S::Move => CursorRequest::Grabbing,
        S::Text => CursorRequest::Text,
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn ime_event_from_winit(ime: &winit::event::Ime) -> ImeEvent {
    match ime {
        winit::event::Ime::Enabled => ImeEvent::Start,
        winit::event::Ime::Preedit(text, cursor) => ImeEvent::Update { text: text.clone(), cursor: cursor.map(|(_, end)| end).unwrap_or_default() },
        winit::event::Ime::Commit(text) => ImeEvent::Commit { text: text.clone() },
        winit::event::Ime::Disabled => ImeEvent::Cancel,
    }
}
//#endregion 🔖️WindowDelegate for OsHost

/// 🚀️ The native entry: installs the runtime assets and the host temporal formatter, then runs the winit event loop with a [`WinitApp`] until it exits. Lives beside [`WinitApp`], the one item it needs from above the probe crate.
#[cfg(not(target_arch = "wasm32"))]
pub fn run_native(plugin_filter: &str, plugin_modules_root: std::path::PathBuf, services:Vec<semio_os_kernel::os_directory::client::InstalledServiceContributionV1>) {
    let locale = semio_framework_runtime_language::host_language(&["en", "de"], &|name| std::env::var(name).ok(), semio_framework_runtime_language::system_languages);
    semio_renderer_wgpu_host_base::set_host_locale(locale.unwrap_or_default());
    semio_renderer_wgpu_host_base::runtime_assets::install_native_runtime_assets();
    semio_renderer_wgpu_native_platform::install_native_host_temporal_formatter(std::sync::Arc::new(semio_renderer_wgpu_native_platform::native_temporal::SystemTemporalFormatter::default()));
    let event_loop = winit::event_loop::EventLoop::<HostUserEvent>::with_user_event().build().expect("event loop");
    let proxy = event_loop.create_proxy();
    let caller = semio_renderer_wgpu_host_plumbing::native_launch::native_frame_event_issuer().expect("native original initiating event admission");
    let mut app = WinitApp::new(proxy, plugin_filter.to_string(), plugin_modules_root, services, caller);
    semio_renderer_wgpu_agent_elements::agent_bridge::offer_discovery::arm_offer_discovery();
    let _ = event_loop.run_app(&mut app);
    semio_renderer_wgpu_agent_elements::agent_bridge::offer_discovery::disarm_offer_discovery();
}
