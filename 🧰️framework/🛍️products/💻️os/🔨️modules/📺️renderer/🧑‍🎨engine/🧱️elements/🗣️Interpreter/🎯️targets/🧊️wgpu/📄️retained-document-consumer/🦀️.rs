//! 📄️ Retained document consumer.
//!
//! The retained document frame cursor, the flow setter and the render step that consumes one retained UI document.

use semio_renderer_wgpu_ui_engine_focus::ink_and_vfs_focus::close_retiring_focus_clipboard_one;
pub use semio_ui_wgpu_engine::UiSurfaceToken;
use crate::retained_ui_engine::{ui_document_close_pending_for, UI_ENGINE};
use crate::scene_interaction::{drive_mounted_layout_text_one, layout_step_is_window_work, FrameworkSceneHost};
use crate::element_contracts::{FrameworkWidgetContext, ScenePointerTarget};
use std::sync::atomic::{AtomicBool, Ordering};
use ui_contract::UiDocumentLease;
use semio_ui_theme::geometry::Rect;

//#region 📄️RetainedDocumentConsumer
static DOCUMENT_PAGE_OPPORTUNITY_CONSUMED: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Copy, Default)]
enum UiDocumentFramePhase {
    #[default]
    Ingress,
    /// 🌳️ Projects the published `UiDocumentTree`'s records into the engine's paintable arena. Sits
    /// between ingress and viewport because layout reads the arena's own parent/child links, which
    /// do not exist until this phase has run (`📓️wgpu-blank-paint-2026-09-12.md` §5).
    Reconcile,
    ResourceGate,
    Resource,
    Viewport,
    Layout,
    Paint,
    Complete,
    Fault,
}

/// 📏️ Opportunities one document's PAINT phase may stay `Pending` before the stall is named. Well
/// under `SHELL_WINDOW_PAINT_OPPORTUNITIES`, so the console says WHICH engine paint phase is parked
/// long before the chrome walk gives up on the window.
const UI_DOCUMENT_PAINT_STALL_NOTICE: u32 = 65_536;

#[derive(Default)]
pub struct UiDocumentFrameCursor {
    phase: UiDocumentFramePhase,
    /// 🩺️ Consecutive `Pending` paint opportunities, reset whenever the phase changes.
    stalled: u32,
    resource_probe: usize,
    resource_surface: Option<ui_contract::UiNodeId>,
    authored_raster_roster: bool,
    release_resource_hold_after_paint: bool,
    /// ⏱️ Whether the last step advanced THIS document's own ladder ([`Self::last_step_was_own_work`]).
    own_work: bool,
}

impl UiDocumentFrameCursor {
    /// 🛂️ Accepts roster membership only from the host's authenticated mounted-app route.
    pub fn set_authored_raster_roster(&mut self, authored: bool) {
        self.authored_raster_roster = authored;
    }

    /// ⏱️ Whether the last step was this document's own work — false when it only ran the shared retirement lanes, only waited on
    /// the layout worker pool ([`ui_wgpu::wgpu::UiLayoutStep::Awaiting`]) or advanced another surface's layout. A host's
    /// non-convergence budget spends an opportunity only on own work, so a slow worker or a busy neighbour never faults a document
    /// that is converging.
    pub fn last_step_was_own_work(&self) -> bool {
        self.own_work
    }

    pub fn terminal_is_complete(&self) -> bool {
        matches!(self.phase, UiDocumentFramePhase::Complete)
    }

    pub fn terminal_is_fault(&self) -> bool {
        matches!(self.phase, UiDocumentFramePhase::Fault)
    }

    /// 🩺️ Names the phase a per-frame document cursor is parked in, so a paint that burns its whole
    /// opportunity budget reports WHICH of the six phases refused to advance instead of only that it
    /// did (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
    pub fn phase_name(&self) -> &'static str {
        match self.phase {
            UiDocumentFramePhase::Ingress => "ingress",
            UiDocumentFramePhase::Reconcile => "reconcile",
            UiDocumentFramePhase::ResourceGate => "resource-gate",
            UiDocumentFramePhase::Resource => "resource",
            UiDocumentFramePhase::Viewport => "viewport",
            UiDocumentFramePhase::Layout => "layout",
            UiDocumentFramePhase::Paint => "paint",
            UiDocumentFramePhase::Complete => "complete",
            UiDocumentFramePhase::Fault => "fault",
        }
    }

    /// 📐️ Whether intrinsic layout is accepted and the cursor has reached retained paint.
    pub fn layout_is_accepted(&self) -> bool {
        matches!(self.phase, UiDocumentFramePhase::Paint | UiDocumentFramePhase::Complete)
    }

    /// 🧭️ Re-solves accepted content against the compact host box before its first paint.
    pub fn restart_viewport_after_host_reflow(&mut self) {
        if matches!(self.phase, UiDocumentFramePhase::Paint) {
            self.phase = UiDocumentFramePhase::Viewport;
            self.stalled = 0;
        }
    }
}

/// 🚗️ Hands the engine the resolved UI driver — the `labels` axis decides whether retained buttons and segmented selects paint their captions beside the icon or icon-only, as React's `useControlInlineText` does.
pub fn set_ui_driver(driver: semio_ui_wgpu_layout::chrome::UiDriverChrome) {
    UI_ENGINE.with(|cell| cell.borrow_mut().set_driver(driver));
}

/// 🧭️ Sets one retained surface's logical flow — the wgpu twin of React's `FlowProvider`, which
/// `🖼️Panel/🟦️.tsx:516` wraps every anchored panel in with `flowFromAnchor(anchor)`. A surface with
/// no anchor (a window body, a dialog) gets no provider on React either and stays at
/// `UiFlow::DEFAULT`, so only the anchored-panel painters call this.
///
/// `Ui::set_window_flow` existed with ZERO production callers until ticket 26/09/17 packet W15a:
/// every surface sat at the default flow, so the RTL vocabulary W2k built (mirrored overlay
/// placement, mirrored Select inline edge, mirrored inline arrow keys) could never fire. It is
/// latent rather than visible today — both shipped locales are LTR, and an `End`-anchored panel is
/// the only thing that turns it on — but the seam is now real instead of dead.
pub fn set_ui_document_flow(window_id: &str, flow: ui_contract::UiFlow) {
    UI_ENGINE.with(|cell| cell.borrow_mut().set_window_flow(window_id, flow));
}

/// 👥️ Hands every retained window the peers' notes by record key (sorted by key) — the wgpu twin of the host presence
/// overlay React provides at the shell root. `true` when any window's notes changed.
pub fn set_ui_presence_notes(notes: &[(String, String)]) -> bool {
    UI_ENGINE.with(|cell| cell.borrow_mut().set_presence_notes(notes))
}

/// 🎯️ Stamps one reconciled Tree candidate's host-owned selected row through the retained presence
/// channel. Structural document records stay immutable and a stale document generation is refused.
pub fn stamp_ui_document_tree_selected_item(window_id: &str, generation: u64, selected_key: &str) -> bool {
    UI_ENGINE.with(|cell| cell.borrow_mut().stamp_tree_selected_item(window_id, generation, selected_key))
}

/// 🚚️ Accepts resource feedback for either current document owner, including an unpublished candidate.
pub fn ui_document_window_accepts_resource_generation(window_id: &str, generation: u64) -> bool {
    UI_ENGINE.with(|cell| cell.borrow().accepts_resource_generation(window_id, generation))
}

/// 🪪️ Returns the exact retained surface lifetime for an asynchronous workspace paste.
pub fn workspace_paste_surface_token(window_id: &str) -> Option<semio_ui_wgpu_engine::UiSurfaceToken> {
    UI_ENGINE.with(|cell| cell.borrow().surface_token(window_id))
}

pub fn begin_ui_document_opportunity(consumed: bool) {
    DOCUMENT_PAGE_OPPORTUNITY_CONSUMED.store(consumed, Ordering::Release);
}

/// 🩺️ Console line for a retained-document terminal fault. `eprintln!` is a no-op inside a
/// `wasm32-unknown-unknown` Worker, so a fault recorded there left no trace at all.
pub fn document_debug_log(line: &str) {
    #[cfg(target_arch = "wasm32")]
    web_sys::console::log_1(&wasm_bindgen::JsValue::from_str(line));
    #[cfg(not(target_arch = "wasm32"))]
    eprintln!("{line}");
}

pub fn apply_retained_document_page(engine: &mut semio_ui_wgpu_engine::Ui, cursor: &mut UiDocumentFrameCursor, window_id: &str, page: ui_contract::UiDocumentNodePage, step: &mut semio_framework_job::StepContext<'_>) {
    if let Err(rejection) = engine.apply_document_page(window_id, page, step) {
        if rejection.fault == semio_ui_retained_tree::tree::UiDocumentTreeFault::Generation && (step.is_cancelled() || step.should_yield()) {
            return;
        }
        document_debug_log(&format!("[TRACE] ui-doc page fault window={window_id} generation={} index={} fault={:?} cancelled={} yielded={}", rejection.generation, rejection.index, rejection.fault, step.is_cancelled(), step.should_yield()));
        cursor.phase = UiDocumentFramePhase::Fault;
    }
}

/// 🧹️ Transfers one exact retired component before document reconcile can resume.
fn forward_retired_component_scene_one(window_id: &str) -> bool {
    let retirement = UI_ENGINE.with(|cell| cell.borrow().retired_component_scene(window_id));
    let Some(retired) = retirement else { return true };
    if !semio_renderer_wgpu_scene_state::scene_surface_retirement_can_admit() {
        return false;
    }
    let owner = ScenePointerTarget::from(retired.clone());
    let _retained = semio_renderer_wgpu_scene_state::retire_scene_identity(&owner);
    #[cfg(any(test, feature = "testkit"))]
    eprintln!("[TRACE] scene retirement forward window={} host={} kind={:?} retained={_retained}", owner.window_id, owner.host_id, owner.kind);
    UI_ENGINE.with(|cell| {
        assert!(cell.borrow_mut().acknowledge_retired_component_scene(window_id, &retired), "the exact retired component scene head changed before acknowledgement");
    });
    false
}

/// 🚦️ A refused ingress opportunity is a RETRY, never a fault. `begin_document`,
/// `apply_document_page` and `finish_document` all refuse a step whose `StepContext` is
/// cancelled or out of budget, and this arm used to read every refusal as the terminal
/// `Fault` phase — one `Deadline` on the very first opportunity froze the surface's page
/// ingress for the life of the shell (ticket 26/09/09/PROCEDURAL-3D-END-TO-END,
/// `📓️wgpu-blank-paint-2026-09-12.md`). The budget is checked HERE instead, so an
/// opportunity that cannot pay is simply not spent and the next one resumes the same page.
///
/// 🩺️ One line per ADMITTED ingress — never per page, never per frame. A surface that
/// republishes an unchanged document answers `Published` and stays silent, so this line is
/// exactly "surface X started ingesting a new document", the fact whose ABSENCE was the
/// whole defect: every document after a surface's first was answered `Published` and never
/// reached the arena (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
///
/// 🌳️ The one production writer of the paintable arena: `Ui::apply_tree` is
/// `cfg(test/testkit)`, so without this phase `tree.root` is `None` forever and
/// `frame_into_step` answers `Missing` before it reads anything else.
///
/// 📐️ Advances on THIS window's own predicate, never on the layout queue's verdict.
///
/// 🩸️ `step_layouts` answers for the queue: `Idle` means it was empty and `Ready { .. }`
/// may name another surface. Reading either as "my layout is done" moved the cursor to
/// `Paint` against a still-dirty root, where `frame_into_step` short-circuits `Pending`
/// before it ever opens a paint frame — measured on 6118 as `procedural-main` burning all
/// 1 048 576 window-paint opportunities, twice a minute, which starved every OTHER
/// window's paint (the preview's World3d snapshot-apply cursor advanced three times in
/// 120 s) (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
///
/// 🔁️ A paint that is waiting on a layout is not a paint step at all: the root
/// went dirty again (a viewport change, a theme propagation, a fresh reconcile),
/// and only the Layout phase can re-arm the lane that clears it.
pub fn render_ui_document_step(
    cursor: &mut UiDocumentFrameCursor,
    document: &UiDocumentLease,
    bounds: Rect,
    owner: semio_ui_theme::Level,
    ctx: &mut FrameworkWidgetContext<'_>,
    window_id: &str,
    controller_id: &str,
    driver_drag: semio_ui_wgpu_layout::chrome::UiDriverDrag,
    hosts: &mut semio_renderer_wgpu_scene_state::SceneEngineHosts<'_>,
    step:&mut semio_framework_job::StepContext<'_>,
) -> bool {
    cursor.own_work = false;
    if step.should_yield(){return false;}
    if close_retiring_focus_clipboard_one() {
        return false;
    }
    match semio_renderer_wgpu_scene_state::close_retired_scene_surface_one(step) {
        Ok(false) => {}
        Ok(true) => return false,
        Err(_) => {
            cursor.phase = UiDocumentFramePhase::Fault;
            return false;
        }
    }
    if !forward_retired_component_scene_one(window_id) {
        return false;
    }
    if ui_document_close_pending_for(window_id) {
        cursor.own_work = true;
        return false;
    }
    let Ok(header) = document.header() else {
        cursor.phase = UiDocumentFramePhase::Fault;
        return false;
    };
    let generation = header.generation;
    let viewport_w = bounds.w.max(1.0);
    let viewport_h = bounds.h.max(1.0);
    cursor.own_work = !matches!(cursor.phase, UiDocumentFramePhase::Layout);
    UI_ENGINE.with(|cell| {
        let mut engine = cell.borrow_mut();
        engine.set_driver_drag(driver_drag);
        match cursor.phase {
            UiDocumentFramePhase::Ingress if step.is_cancelled() || step.should_yield() => {}
            UiDocumentFramePhase::Ingress => match {
                let status = engine.document_status(window_id, generation);
                if status == semio_ui_wgpu_engine_surface::UiDocumentIngressStatus::Vacant {
                    document_debug_log(&format!("[TRACE] ui-doc ingress window={window_id} generation={generation} nodes={}", header.node_count));
                }
                status
            } {
                semio_ui_wgpu_engine_surface::UiDocumentIngressStatus::Vacant => {
                    if let Err((_fault, _header)) = engine.begin_document(window_id, header, step) {
                        document_debug_log(&format!("[TRACE] ui-doc begin refused window={window_id} generation={generation} nodes={} fault={_fault:?}", _header.node_count));
                        if !matches!(
                            _fault,
                            semio_ui_wgpu_engine_surface::UiDocumentIngressFault::Cancelled
                                | semio_ui_wgpu_engine_surface::UiDocumentIngressFault::Deadline
                                | semio_ui_wgpu_engine_surface::UiDocumentIngressFault::InterruptedClose
                                | semio_ui_wgpu_engine_surface::UiDocumentIngressFault::ValidationPending
                        ) {
                            cursor.phase = UiDocumentFramePhase::Fault;
                        }
                    }
                }
                semio_ui_wgpu_engine_surface::UiDocumentIngressStatus::Pending { next_page, node_count } => {
                    if next_page == node_count {
                        match engine.finish_document(window_id, generation, step) {
                            Ok(()) => cursor.phase = UiDocumentFramePhase::Reconcile,
                            Err(
                                semio_ui_wgpu_engine_surface::UiDocumentIngressFault::ValidationPending
                                | semio_ui_wgpu_engine_surface::UiDocumentIngressFault::InterruptedClose
                                | semio_ui_wgpu_engine_surface::UiDocumentIngressFault::Cancelled
                                | semio_ui_wgpu_engine_surface::UiDocumentIngressFault::Deadline,
                            ) => {}
                            Err(_fault) => {
                                document_debug_log(&format!("[TRACE] ui-doc finish fault window={window_id} generation={generation} fault={_fault:?}"));
                                cursor.phase = UiDocumentFramePhase::Fault;
                            }
                        }
                    } else {
                        match document.read_node_page(next_page) {
                            Ok(Some(page)) => {
                                apply_retained_document_page(&mut engine, cursor, window_id, page, step);
                            }
                            _ => {
                                document_debug_log(&format!("[TRACE] ui-doc page read fault window={window_id} generation={generation} index={next_page}"));
                                cursor.phase = UiDocumentFramePhase::Fault;
                            }
                        }
                    }
                }
                semio_ui_wgpu_engine_surface::UiDocumentIngressStatus::Published => cursor.phase = UiDocumentFramePhase::Reconcile,
            },
            UiDocumentFramePhase::Reconcile => match engine.step_document_reconcile(window_id, controller_id, step) {
                semio_ui_retained_tree::reconcile::UiDocumentReconcileStep::Complete => {
                    engine.candidate_resource_reconciled(window_id);
                    if engine.candidate_needs_scene_resource_probe(window_id) { engine.set_candidate_resource_hold(window_id, true); cursor.phase = UiDocumentFramePhase::ResourceGate; }
                    else { engine.set_candidate_resource_hold(window_id, false); cursor.phase = UiDocumentFramePhase::Viewport; }
                }
                semio_ui_retained_tree::reconcile::UiDocumentReconcileStep::Pending => {}
                semio_ui_retained_tree::reconcile::UiDocumentReconcileStep::Fault(fault) => {
                    document_debug_log(&format!("[TRACE] ui-doc reconcile fault window={window_id} fault={fault:?}"));
                    cursor.phase = UiDocumentFramePhase::Fault;
                }
            },
            UiDocumentFramePhase::ResourceGate => {
                let Some(owner_generation) = engine.candidate_surface_generation(window_id) else { cursor.own_work = true; return false };
                for _ in 0..=ui_contract::UI_DOCUMENT_NODES {
                    if step.should_yield() { cursor.own_work = true; break; }
                    match engine.candidate_scene_resource_probe(window_id, owner_generation, cursor.resource_probe, step) {
                        semio_ui_wgpu_engine::SceneResourceProbe::Found(surface) => {
                            if cursor.resource_surface.is_some_and(|previous| previous != surface) { cursor.phase = UiDocumentFramePhase::Fault; break; }
                            cursor.resource_surface = Some(surface); cursor.resource_probe += 1;
                        }
                        semio_ui_wgpu_engine::SceneResourceProbe::Next => cursor.resource_probe += 1,
                        semio_ui_wgpu_engine::SceneResourceProbe::End => {
                            if let Some(surface) = cursor.resource_surface {
                                if engine.select_candidate_resource_surface(window_id, surface) { cursor.phase = UiDocumentFramePhase::Resource; }
                                else { cursor.phase = UiDocumentFramePhase::Fault; }
                            } else if engine.discard_candidate_scene_resources_if_present(window_id) { cursor.phase = UiDocumentFramePhase::Resource; }
                            else { engine.set_candidate_resource_hold(window_id, false); cursor.phase = UiDocumentFramePhase::Viewport; }
                            break;
                        }
                        semio_ui_wgpu_engine::SceneResourceProbe::Pending => { cursor.own_work = true; break; }
                    }
                }
            }
            UiDocumentFramePhase::Resource => {
                let limit = ui_contract::UI_BUILT_CHILDREN_MAX.min(ui_contract::TREE_WINDOW_BODY_NODE_BUDGET).saturating_mul(ui_contract::window_resource::WINDOW_RESOURCE_MAX_BYTES);
                let Some(owner_generation) = engine.candidate_surface_generation(window_id) else { cursor.own_work = false; return false };
                let grant = match engine.candidate_resource_turn_grant(window_id, limit) { Ok(grant) => grant, Err(error) => { document_debug_log(&format!("[TRACE] ui-doc resource fault window={window_id} stage={} error={error:?}", engine.candidate_resource_stage(window_id))); cursor.phase = UiDocumentFramePhase::Fault; return false; } };
                let diagnostics = cfg!(not(target_arch = "wasm32")) && semio_renderer_wgpu_host_base::runtime_diagnostics_enabled();
                let result = engine.run_candidate_resource_turn(window_id, owner_generation, grant, step, |mut parts, resource_step| {
                    let mut send = |window: &str, generation: u64, owner: &str, resource: ui_contract::window_resource::WindowResource, page: u32| {
                        semio_renderer_wgpu_scene_canvas2d::ui_image_loading::publish_window_resource_page(ctx, window, generation, owner, resource, page)
                    };
                    for _ in 0..256 {
                        if resource_step.should_yield() || resource_step.retained_grant().maximum_items == 0 || (diagnostics && resource_step.fuel_remaining() < 2) { break; }
                        if diagnostics { resource_step.consume_fuel(2); }
                        let before = diagnostics.then(|| parts.observation()).flatten();
                        let turn = parts.drive(window_id, limit, resource_step, &mut send)?;
                        let after = diagnostics.then(|| parts.observation()).flatten();
                        let event = before.and_then(|old| {
                            if let Some(new) = after {
                                if old.requested != new.requested {
                                    let action = new.requested.or(old.requested)?;
                                    return Some((if new.requested.is_some() { "request" } else { "clear" }, new, if new.requested.is_some() { action.2 } else { 0 }));
                                }
                                if old.next_page != new.next_page && old.requested.is_some() { return Some(("page", new, old.requested?.2)); }
                            } else if old.phase == "store" { return Some(("verified", old, 0)); }
                            None
                        });
                        if event.is_some() || turn != semio_ui_wgpu_engine_surface::SceneResourceTurn::Progress { return Ok((turn, event)); }
                    }
                    Ok((semio_ui_wgpu_engine_surface::SceneResourceTurn::Progress, None))
                });
                if let Ok(Some((_, Some((event, observation, page))))) = &result {
                    let resource = observation.resource;
                    document_debug_log(&format!("[TRACE] ui-scene-resource {}", serde_json::json!({"event":event,"window":window_id,"generation":owner_generation,"lane":observation.lane,"segment":observation.segment,"page":page,"bytes":observation.bytes,"total":observation.total,"hash":format!("{:016x}", observation.lane_hash),"owner":resource.map(|value| format!("{:016x}", value.owner)),"digest":resource.map(|value| format!("{:016x}", value.digest)),"segmentBytes":resource.map(|value| value.bytes)})));
                }
                if diagnostics && matches!(&result, Ok(Some((semio_ui_wgpu_engine_surface::SceneResourceTurn::Ready, _)))) {
                    document_debug_log(&format!("[TRACE] ui-scene-resource {}", serde_json::json!({"event":"ready","window":window_id,"generation":owner_generation})));
                }
                match result {
                    Ok(Some((semio_ui_wgpu_engine_surface::SceneResourceTurn::Ready, _))) => { cursor.release_resource_hold_after_paint = true; cursor.phase = UiDocumentFramePhase::Viewport; }
                    Ok(Some((semio_ui_wgpu_engine_surface::SceneResourceTurn::Progress, _))) => cursor.own_work = true,
                    Ok(Some((semio_ui_wgpu_engine_surface::SceneResourceTurn::Requote, _))) => cursor.own_work = true,
                    Ok(Some((semio_ui_wgpu_engine_surface::SceneResourceTurn::Waiting, _))) => cursor.own_work = false,
                    Ok(None) => cursor.own_work = true,
                    Err(error) => { document_debug_log(&format!("[TRACE] ui-doc resource fault window={window_id} stage={} error={error:?}", engine.candidate_resource_stage(window_id))); cursor.phase = UiDocumentFramePhase::Fault; }
                }
            }
            UiDocumentFramePhase::Viewport => {
                engine.set_theme(*ctx.theme);
                engine.set_viewport(window_id, viewport_w, viewport_h);
                cursor.phase = UiDocumentFramePhase::Layout;
            }
            UiDocumentFramePhase::Layout => {
                let layout = drive_mounted_layout_text_one(&mut engine,ctx.atlas,step);
                cursor.own_work = layout_step_is_window_work(&layout, window_id);
                if let semio_ui_wgpu_engine_surface::UiLayoutStep::Refused { refusal, .. } = layout {
                    document_debug_log(&format!("[TRACE] ui-doc retained layout refusal window={window_id} stage={} kind={}", refusal.stage, refusal.kind.as_str()));
                    cursor.phase = UiDocumentFramePhase::Fault;
                } else if engine.layout_is_dirty(window_id) {
                    engine.request_layout(window_id);
                } else {
                    cursor.phase = UiDocumentFramePhase::Paint;
                    cursor.own_work = true;
                }
            }
            UiDocumentFramePhase::Paint => {
                let progress_before = engine.paint_frame_progress(window_id);
                let document_generation = engine.tree_revision(window_id).unwrap_or(generation);
                let mut scene_host = FrameworkSceneHost {
                    input: ctx.input,
                    theme: ctx.theme,
                    scroll_offsets: ctx.scroll_offsets,
                    collapsed_sections: ctx.collapsed_sections,
                    open_selects: ctx.open_selects,
                    chrome_labels: hosts.chrome_labels,
                    window_id,
                    driver_drag,
                    document_generation,
                    window_generation: engine.surface_generation(window_id).unwrap_or(generation),
                    authored_raster_roster: cursor.authored_raster_roster,
                    world3d_states: &mut *hosts.world3d_states,
                    world_resources: &mut *hosts.world_resources,
                };
                let viewport = semio_ui_theme::geometry::Rect { x: bounds.x, y: bounds.y, w: viewport_w, h: viewport_h };
                let Ok(demand) = engine.frame_into_next_retained_demand(window_id, viewport, owner, ctx.draw) else {
                    cursor.phase = UiDocumentFramePhase::Fault;
                    return false;
                };
                let grant = step.retained_grant();
                if demand.maximum_items > grant.maximum_items || demand.maximum_copy_bytes > grant.maximum_copy_bytes || demand.maximum_capacity_bytes > grant.maximum_capacity_bytes || demand.maximum_release_bytes > grant.maximum_release_bytes || demand.maximum_depth > grant.maximum_depth {
                    return false;
                }
                let (paint, receipt) = engine.frame_into_step_with_context(window_id, viewport, owner, ctx.atlas, ctx.icons, Some(&mut scene_host), ctx.draw, step);
                if step.consume_retained(receipt).is_err() {
                    cursor.phase = UiDocumentFramePhase::Fault;
                    return false;
                }
                match paint {
                    semio_ui_wgpu_engine_surface::UiFrameStep::Ready | semio_ui_wgpu_engine_surface::UiFrameStep::Missing => {
                        if cursor.release_resource_hold_after_paint { engine.set_candidate_resource_hold(window_id, false); cursor.release_resource_hold_after_paint = false; }
                        cursor.stalled = 0;
                        cursor.phase = UiDocumentFramePhase::Complete;
                    }
                    semio_ui_wgpu_engine_surface::UiFrameStep::Pending if engine.layout_is_dirty(window_id) => {
                        cursor.stalled = 0;
                        cursor.phase = UiDocumentFramePhase::Layout;
                    }
                    semio_ui_wgpu_engine_surface::UiFrameStep::Pending => {
                        if engine.paint_frame_progress(window_id) != progress_before {
                            cursor.stalled = 0;
                        } else {
                            cursor.stalled = cursor.stalled.saturating_add(1);
                        }
                        if cursor.stalled > 0 && cursor.stalled % UI_DOCUMENT_PAINT_STALL_NOTICE == 0 {
                            document_debug_log(&format!("[TRACE] ui-doc paint stalled window={window_id} opportunities={} {}", cursor.stalled, engine.paint_stall_census(window_id)));
                        }
                    }
                    semio_ui_wgpu_engine_surface::UiFrameStep::Fault => {
                        document_debug_log(&format!(
                            "[TRACE] ui-doc paint fault window={window_id} phase={:?} sync-line={} nodes={:?} {}",
                            engine.paint_frame_phase(window_id),
                            engine.paint_frame_sync_fault_line(window_id),
                            engine.tree(window_id).map(|tree| tree.root.is_some()),
                            engine.paint_stall_census(window_id)
                        ));
                        cursor.phase = UiDocumentFramePhase::Fault;
                    }
                }
            }
            UiDocumentFramePhase::Complete | UiDocumentFramePhase::Fault => {}
        }
        cursor.terminal_is_complete()
    })
}
//#endregion 📄️RetainedDocumentConsumer

/// 📋️ Reports whether this process has an installed native bounded clipboard reader.
pub fn workspace_clipboard_read_available() -> bool {
    #[cfg(all(any(target_os = "macos", target_os = "windows"), not(any(test, feature = "testkit"))))]
    { semio_ui_wgpu_hosting::host::native_clipboard_read_available() }
    #[cfg(not(all(any(target_os = "macos", target_os = "windows"), not(any(test, feature = "testkit")))))]
    { false }
}
