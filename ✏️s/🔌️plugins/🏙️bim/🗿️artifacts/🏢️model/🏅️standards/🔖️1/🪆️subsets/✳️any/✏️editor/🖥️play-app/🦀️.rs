//! 🖥️ Play app of the BIM editor: the `BimModelApp` and its `ArtifactEditor` implementation. See [`super`].

use crate::editor::bim::commands::{analyse_model, export_sheets, export_schedule_csv, export_model};
use semio_s_artifact_bim_model_tests::editor::bim::config::app_schema_descriptor;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::dispatch_context::BimDispatchCtx;
use semio_s_artifact_bim_model_entities::editor::bim::entities::kind_holding;
use semio_s_artifact_bim_model_tests::editor::bim::presence::{BimPresence, BimPresenceMutation};
use semio_s_artifact_bim_model_tests::editor::bim::terminology::{bim_labels, BimLabels};
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::{BIM_MODEL_DIALECT, BIM_MODEL_DOCUMENT_SCHEMA};
use semio_framework_artifact_reference::Dialect;
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::{claim_background, findings, prefer_panel, with_view_deferred, with_view_demand};
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::{kinds, Demand, ModelNode};
use semio_plugin::app::InteractionView;
use semio_plugin::retained_command::{ArtifactCommandWork, ArtifactRetainedCommandInputs, ArtifactRetainedCommandPayload};
use semio_plugin::AppActionRegistry;
use semio_plugin::AppIo;
use semio_plugin::ContextMenuItemSpec;
use semio_plugin::ContextMenuRequest;
use semio_plugin::Menu;
use semio_plugin::AppOperationContext;
use semio_plugin::ArtifactEditor;
use semio_plugin::ArtifactOwnedToolJobRequest;
use semio_plugin::ArtifactToolFactoryRegistry;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use semio_plugin::DraftView;
use semio_plugin::DslValue;
use semio_plugin::EditorApp;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_s_artifact_bim_model_tests::editor::bim::config::BimConfig;
use semio_s_artifact_bim_model_tests::editor::bim::config::BimConfigMutation;
use semio_plugin::NoDraft;
use semio_plugin::NoDraftMutation;
use semio_plugin::TreeWindows;
use semio_plugin::ViewModel;
use semio_plugin::WindowEngagement;
use semio_plugin::WindowMeasure;
use semio_ui_locale::Label;
use semio_ui_locale::LocalizedLabel;
use std::collections::HashMap;
use crate::editor::bim::{args_bridge};
use crate::editor::bim::*;
use semio_s_artifact_bim_model_interaction::editor::bim::interaction;
use semio_s_artifact_bim_model_tests::editor::bim::config;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::transient;
use semio_framework_2d_compute::EngineHandles;

#[path = "🔄️refresh-scope/🦀️.rs"]
pub mod refresh_scope;

//#region 🔖️BimModelApp
#[derive(Default)]
pub struct BimModelApp;

/// 🧬️ The window-kind to render-body table: which body key a window kind or panel renders.
fn selection_ids(interaction: &InteractionView<'_>, domain: &str) -> Vec<String> {
    interaction.selection(domain).ids.clone()
}

/// 📋️ What copy and cut act on: the hidden elements are those of the window whose configuration came with the request. A cut that names no window is refused when it would remove grouped elements some window hides.
fn clipboard_selection(doc: &ArtifactView<'_, ModelSnapshot>, cfg: &ConfigView<'_, BimConfig>, interaction: &InteractionView<'_>, cut: bool) -> Result<Vec<String>, Fault> {
    let mut ctx = BimDispatchCtx::new(selection_ids(interaction, interaction::BIM_ELEMENT_DOMAIN), Vec::new(), None, cfg.window, None);
    ctx.window_kind = cfg.window.map(|window| window.window_kind_id).unwrap_or_default().to_string();
    crate::editor::bim::resolve_selection(&mut ctx, doc.snapshot, &cfg.snapshot.entered_group, true);
    if let Some(window) = crate::editor::bim::hidden_elsewhere(doc.snapshot, cfg.snapshot, &ctx.window_kind, &ctx.selected).filter(|_| cut) {
        return Err(crate::editor::bim::hidden_elsewhere_refusal(window));
    }
    if ctx.selected.is_empty() && !ctx.concealed.is_empty() {
        return Err(semio_s_artifact_bim_model_kit::editor::bim::kit::fault("bim.selection.hidden", "nothing selected is shown in this window"));
    }
    Ok(ctx.selected)
}

/// 📜️ The context menu of the window `request` names: what acts on the selection, and in a sheet window what its pointer picks. Panels offer nothing of their own.
pub fn window_menu(request: &ContextMenuRequest, view_state: &ViewModel, registry: &AppActionRegistry, selected: bool) -> Vec<ContextMenuItemSpec> {
    use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::{plan, section, sheet, world};
    let window = request.window_instance_id.as_ref().or(view_state.window_id.as_ref());
    let kind = window.and_then(|id| view_state.window_instances.iter().find(|held| &held.id == id)).map(|held| held.window_kind_id.as_str());
    let menu = Menu::of(registry, view_state);
    match kind {
        Some(sheet::WINDOW_KIND_ID) => {
            let labels = bim_labels(view_state);
            let note = ContextMenuItemSpec { id: "bim.sheet.pick-only".to_string(), label: Some(labels.sheet_pick_only.as_str().to_string()), disabled: Some(true), reason: Some(labels.sheet_pick_reason.as_str().to_string()), ..Default::default() };
            menu.item(note).when(selected, |menu| menu.destructive_command("deleteSelection")).build()
        }
        Some(kind @ (plan::WINDOW_KIND_ID | section::WINDOW_KIND_ID | world::WINDOW_KIND_ID)) => {
            let drawn = kind != section::WINDOW_KIND_ID;
            let menu = menu.when(selected && drawn, |menu| ["armMove", "armRotate", "armCopy", "armMirror"].into_iter().fold(menu, Menu::action));
            let menu = menu.when(selected, |menu| ["duplicateSelection", "groupSelection", "ungroupSelection"].into_iter().fold(menu, Menu::command).action("selectSimilar").action("isolateElements").action("hideElements"));
            let menu = menu.action("showAllElements").when(drawn, |menu| menu.action("armPaste")).command("pasteInPlace").when(drawn, |menu| menu.command("tagUntagged"));
            menu.when(selected, |menu| menu.destructive_command("deleteSelection")).build()
        }
        _ => Vec::new(),
    }
}

fn hover_ids(interaction: &InteractionView<'_>, domain: &str) -> Vec<String> {
    interaction.hover(domain, "pointer").ids.clone()
}

/// 🎯️ What a read asks of the inference: what it shows for a mounted view, whose background run brings the rest ([`ArtifactEditor::pending_effects`]), and everything for a read nothing follows up.
fn asked(doc: &ArtifactView<'_, ModelSnapshot>, shown: Demand) -> Demand {
    if doc.render_operation().is_some() { shown } else { Demand::all() }
}

/// 🚨️ The findings of the model by severity once they are checked, and until then how far the check is in percent. Nothing of a mounted view is computed for this line, so no picture waits for it.
fn problems_of(doc: &ArtifactView<'_, ModelSnapshot>) -> (Option<semio_s_artifact_bim_model_components::standards::v1::subsets::any::schema::inferences::diagnostics::SeverityCounts>, Option<u8>) {
    match doc.render_operation() {
        Some(operation) => findings(doc.instance(), operation.canonical_base_revision, |found| match found {
            Ok(inference) => (Some(inference.diagnostic_index.total), None),
            Err(run) => (None, Some((run.fraction * 100.0) as u8)),
        }),
        None => with_view_demand(doc.instance(), doc, &Demand::all(), |inference, _| (Some(inference.diagnostic_index.total), None)),
    }
}

/// 🥈️ The checks an open panel waits for.
fn awaited(body_key: &str) -> Option<u64> {
    match body_key {
        semio_s_artifact_bim_model_dispatch_context::editor::bim::panels::diagnostics::BODY_KEY => Some(kinds::DIAGNOSTIC_INDEX),
        semio_s_artifact_bim_model_coordination::editor::bim::panels::coordination::CLASHES_KEY => Some(kinds::CLASHES),
        semio_s_artifact_bim_model_coordination::editor::bim::panels::coordination::RULES_KEY => Some(kinds::RULES),
        semio_s_artifact_bim_model_dispatch_context::editor::bim::panels::outliner::BODY_KEY => Some(kinds::ZONES),
        _ => None,
    }
}

/// 🧮️ What the body `body_key` waits for. A body that reads only the model asks for nothing, the checks' panels wait for the background run, and the properties of one selected entry ask for what its own fields show (a larger selection shows none).
fn demand_of(body_key: &str, snapshot: &ModelSnapshot, cfg: &ConfigView<'_, BimConfig>, elements: &[String], library: &[String]) -> Demand {
    use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::{section, sheet, world};
    match body_key {
        world::BODY_KEY => {
            let config = world::config::current(cfg);
            Demand::world(config.structural_overlay, config.energy_overlay)
        }
        section::BODY_KEY => {
            let mut demand = Demand::section(&section::active_view(snapshot, &section::config::current(cfg)).unwrap_or_default());
            demand.add(&Demand::of(kinds::FRAMES | kinds::ROOMS));
            demand
        }
        sheet::BODY_KEY => Demand::sheet(&sheet::active_sheet(snapshot, &sheet::config::current(cfg)).unwrap_or_default()),
        semio_s_artifact_bim_model_dispatch_context::editor::bim::modes::edit::windows::family::BODY_KEY | semio_s_artifact_bim_model_dispatch_context::editor::bim::modes::edit::windows::family::VIEW_BODY_KEY | semio_s_artifact_bim_model_gestures::editor::bim::panels::families::BODY_KEY => Demand::of(kinds::FAMILIES),
        semio_s_artifact_bim_model_dispatch_context::editor::bim::panels::options::BODY_KEY => Demand::of(kinds::OPTIONS),
        semio_s_artifact_bim_model_dispatch_context::editor::bim::panels::outliner::BODY_KEY => Demand::of(kinds::LEVELS | kinds::LAYOUTS),
        semio_s_artifact_bim_model_gestures::editor::bim::panels::properties::BODY_KEY => match semio_s_artifact_bim_model_gestures::editor::bim::panels::properties::subject(snapshot, elements, library) {
            Some((_, ids)) if ids.len() == 1 => Demand::element(snapshot, ids[0]),
            _ => Demand::default(),
        },
        _ => Demand::default(),
    }
}

/// 📋️ What the schedule window shows: the nodes of its one table, or of every table for the list.
fn scheduled(snapshot: &ModelSnapshot, config: &semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::schedule::config::BimScheduleWindowConfig) -> Demand {
    let shown = snapshot.schedules.contains_key(&config.schedule);
    snapshot.schedules.keys().filter(|id| !shown || **id == config.schedule).fold(Demand::default(), |demand, id| demand.with(ModelNode::Schedule(id.clone())))
}

#[allow(clippy::too_many_arguments)]
/// 🖼️ The body `body_key` of a window or panel for one selection, reading of the inference only what that body shows.
pub fn render_body(instance: semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::Instance<'_>, body_key: &str, doc: &ArtifactView<'_, ModelSnapshot>, cfg: &ConfigView<'_, BimConfig>, view_state: &ViewModel, elements: &[String], outline_selected: &[String], library: &[String], hover: &[String], preview: &semio_s_artifact_bim_model_storey_levels::editor::bim::marks::Preview, cursor: &semio_s_artifact_bim_model_dispatch_context::editor::bim::transient::BimWindowTransient) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
    let snapshot = doc.snapshot;
    let labels = bim_labels(view_state);
    let utility = semio_s_artifact_bim_model_kit::editor::bim::utilities::active(view_state);
    let windows = || TreeWindows::for_body(view_state, body_key);
    if let Some(checks) = awaited(body_key) {
        prefer_panel(instance, &Demand::of(checks));
    }
    let node = if body_key == semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan::BODY_KEY {
        plan_body(instance, doc, cfg, view_state, utility, elements, outline_selected, hover, preview, cursor)?
    } else if body_key == semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::schedule::BODY_KEY {
        let config = semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::schedule::config::current(cfg);
        with_view_deferred(instance, doc, &scheduled(snapshot, &config), |inference, updating| semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::schedule::render(snapshot, inference, &config, elements, labels, view_state.locale, updating))?
    } else {
        with_view_demand(instance, doc, &asked(doc, demand_of(body_key, snapshot, cfg, elements, library)), |inference, open| match body_key {
        semio_s_artifact_bim_model_dispatch_context::editor::bim::panels::diagnostics::BODY_KEY | semio_s_artifact_bim_model_coordination::editor::bim::panels::coordination::CLASHES_KEY | semio_s_artifact_bim_model_coordination::editor::bim::panels::coordination::RULES_KEY if open.is_some() => semio_plugin::built_text_node(Label::data(labels.status_checking.as_str().to_string())).map_err(|_| semio_s_artifact_bim_model_kit::editor::bim::kit::ui_capacity_error()),
        semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::BODY_KEY => {
            let config = semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::config::current(cfg);
            use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world;
            let revision = semio_s_artifact_bim_model_plan_linework::render::plan::framing_revision(&format!("{}{}", config.isolated_storey, config.projection.kind));
            let window = view_state.window_id.as_deref().unwrap_or_default();
            let held = semio_s_artifact_bim_model_kit::editor::bim::utilities::draws(utility) || preview.running || semio_s_artifact_bim_model_gestures::editor::bim::gestures::window_worked(instance, window, revision);
            let looks = if held || !config.framed { Some(true) } else if open.is_some() { None } else { world::looks_at(&config.camera, &world::visible_solids(snapshot, inference, &config)) };
            let config = if !semio_s_artifact_bim_model_gestures::editor::bim::gestures::window_stale_camera(instance, window, config.camera, looks) && config.framed {
                config
            } else {
                let config = world::config::BimWorldWindowConfig { framed: false, ..config };
                let fresh = world::config::BimWorldWindowConfig { camera: world::framing_camera(&world::visible_solids(snapshot, inference, &config)), ..config.clone() };
                let shown = semio_s_artifact_bim_model_gestures::editor::bim::gestures::window_overview(instance, window, revision, held, fresh);
                if held { world::config::BimWorldWindowConfig { framed: true, camera: shown.camera, ..config } } else { config }
            };
            let armed = semio_s_artifact_bim_model_kit::editor::bim::utilities::draws(utility);
            let preview = &semio_s_artifact_bim_model_storey_levels::editor::bim::marks::Preview { surface: matches!(utility, "window" | "door" | "opening"), ..preview.clone() };
            let cycles = semio_s_artifact_bim_model_move_storey::editor::bim::gestures::overlay::tab_cycles(snapshot, elements, utility, preview);
            let empty = world::empty_world(snapshot, labels);
            let body = match semio_plugin::WindowResourceRequests::scene(view_state, body_key) {
                Some(requests) => {
                    let committed = doc.committed_render_operation().filter(|_| !semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::faulted(inference)).map(|operation| operation.canonical_base_revision);
                    let key = committed.map(|committed| world::SceneKey::of(committed, &config, elements, hover, revision, preview, armed, cycles, empty.as_ref()));
                    let pages = semio_s_artifact_bim_model_gestures::editor::bim::gestures::world_pages(instance, requests.window_id, key, |meshes| world::pages_over(snapshot, inference, &config, elements, hover, revision, preview, armed, cycles, empty.as_ref(), committed, meshes, requests.window_id))?;
                    world::render_pages(&pages, view_state.locale, &requests)
                }
                None => world::render_over(snapshot, inference, &config, elements, hover, revision, view_state.locale, preview, armed, cycles, empty.as_ref()),
            }?;
            semio_s_artifact_bim_model_dispatch_context::editor::bim::panels::options::with_switcher(snapshot, inference, &config.selected_options, &config.workset_visibility, labels, &windows(), body)
        }
        semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::section::BODY_KEY => {
            let config = semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::section::config::current(cfg);
            let painted = semio_s_artifact_bim_model_plan_linework::render::plan::framing_revision(&semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::section::active_view(snapshot, &config).unwrap_or_default());
            let held = semio_s_artifact_bim_model_kit::editor::bim::utilities::draws(utility) || preview.running || semio_s_artifact_bim_model_gestures::editor::bim::gestures::window_worked(instance, view_state.window_id.as_deref().unwrap_or_default(), painted);
            let config = semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::section::config::BimSectionWindowConfig { framed: config.framed || held, ..config };
            let (start, end) = semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::section::plane_of(snapshot, &config).map_or(([0.0, 0.0], [0.0, 0.0]), |plane| ([plane.start.x, plane.start.y], [plane.end.x, plane.end.y]));
            let per_pixel = 1.0 / config.viewport.zoom.max(0.01);
            let mut overlay = semio_s_artifact_bim_model_move_storey::editor::bim::gestures::overlay::section_records(inference, start, end, utility, preview, per_pixel);
            overlay.extend(semio_s_artifact_bim_model_move_storey::editor::bim::gestures::overlay::section_column_records(snapshot, inference, elements, start, end, utility, per_pixel));
            overlay.extend(semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::section::hover_records(snapshot, inference, &config, elements, hover));
            let revision = semio_s_artifact_bim_model_plan_linework::render::plan::framing_revision(&semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::section::active_view(snapshot, &config).unwrap_or_default());
            use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::section;
            match semio_plugin::WindowResourceRequests::scene(view_state, body_key) {
                Some(requests) => {
                    let key = doc.committed_render_operation().filter(|_| !semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::faulted(inference)).map(|operation| section::SceneKey::of(if elements.is_empty() { semio_s_artifact_bim_model_gestures::editor::bim::gestures::drawn_since(instance, requests.window_id, config.clone(), operation.canonical_base_revision, || section::shown_drawing(snapshot, inference, &config)) } else { operation.canonical_base_revision }, &config, elements, utility, revision, labels, &overlay));
                    let pages = semio_s_artifact_bim_model_gestures::editor::bim::gestures::section_pages(instance, requests.window_id, key, || section::pages_over(snapshot, inference, &config, elements, utility, revision, labels, &overlay, requests.window_id))?;
                    section::render_pages(&pages, view_state.locale, &requests)
                }
                None => section::render_over(snapshot, inference, &config, elements, utility, revision, labels, view_state.locale, &overlay),
            }
        }
        semio_s_artifact_bim_model_dispatch_context::editor::bim::modes::edit::windows::family::BODY_KEY => semio_s_artifact_bim_model_dispatch_context::editor::bim::modes::edit::windows::family::render(snapshot, inference, elements, library, labels, view_state.locale),
        semio_s_artifact_bim_model_dispatch_context::editor::bim::modes::edit::windows::family::VIEW_BODY_KEY => semio_s_artifact_bim_model_dispatch_context::editor::bim::modes::edit::windows::family::view_render(snapshot, inference, elements, library, view_state.locale),
        semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::sheet::BODY_KEY => {
            let config = semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::sheet::config::current(cfg);
            let active = semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::sheet::active_sheet(snapshot, &config);
            let layout = active.as_ref().and_then(|id| inference.sheet_layouts.get(id));
            let overlay = semio_s_artifact_bim_model_move_storey::editor::bim::gestures::overlay::sheet_records(layout, elements, utility, preview, 1.0 / config.viewport.zoom.max(0.01));
            use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::sheet;
            use semio_s_artifact_bim_model_gestures::editor::bim::gestures::{drawn_since, kept};
            let window = view_state.window_id.as_deref().unwrap_or_default();
            let artwork = || sheet::static_artwork(layout, inference, labels);
            let artwork = match doc.committed_render_operation().filter(|_| open.is_none() && !semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::faulted(inference)) {
                Some(operation) => {
                    let since = drawn_since(instance, window, active.clone(), operation.canonical_base_revision, || sheet::drawn(snapshot, inference, &config));
                    kept(instance, window, (since, active.clone(), view_state.locale, view_state.terminology), artwork)
                }
                None => artwork(),
            };
            let layers = sheet::compose_artwork(&artwork, layout, elements, utility, &overlay);
            sheet::surface(snapshot, inference, &config, semio_s_artifact_bim_model_plan_linework::render::plan::framing_revision(&active.unwrap_or_default()), view_state.locale, layers)
        }
        semio_s_artifact_bim_model_dispatch_context::editor::bim::panels::options::BODY_KEY => semio_s_artifact_bim_model_dispatch_context::editor::bim::panels::options::render(snapshot, inference, labels, &windows()),
        semio_s_artifact_bim_model_dispatch_context::editor::bim::panels::outliner::BODY_KEY => semio_s_artifact_bim_model_dispatch_context::editor::bim::panels::outliner::render(snapshot, inference, labels, view_state, &windows(), open.is_some()),
        semio_s_artifact_bim_model_gestures::editor::bim::panels::properties::BODY_KEY => semio_s_artifact_bim_model_gestures::editor::bim::panels::properties::render(snapshot, inference, elements, library, labels, &windows(), open.is_some()),
        semio_s_artifact_bim_model_dispatch_context::editor::bim::panels::library::BODY_KEY => semio_s_artifact_bim_model_dispatch_context::editor::bim::panels::library::render(snapshot, labels, &windows()),
        semio_s_artifact_bim_model_gestures::editor::bim::panels::families::BODY_KEY => semio_s_artifact_bim_model_gestures::editor::bim::panels::families::render(snapshot, inference, labels, library, &windows()),
        semio_s_artifact_bim_model_gestures::editor::bim::panels::classification::BODY_KEY => semio_s_artifact_bim_model_gestures::editor::bim::panels::classification::render(snapshot, labels, elements, library, &windows()),
        semio_s_artifact_bim_model_dispatch_context::editor::bim::panels::diagnostics::BODY_KEY => semio_s_artifact_bim_model_dispatch_context::editor::bim::panels::diagnostics::render(snapshot, inference, labels, &windows()),
        semio_s_artifact_bim_model_coordination::editor::bim::panels::coordination::CLASHES_KEY => semio_s_artifact_bim_model_coordination::editor::bim::panels::coordination::render_clashes(snapshot, inference, labels, &windows()),
        semio_s_artifact_bim_model_coordination::editor::bim::panels::coordination::RULES_KEY => semio_s_artifact_bim_model_coordination::editor::bim::panels::coordination::render_rules(snapshot, inference, labels, &windows()),
        semio_s_artifact_bim_model_coordination::editor::bim::panels::coordination::ISSUES_KEY => semio_s_artifact_bim_model_coordination::editor::bim::panels::coordination::render_issues(snapshot, labels, &windows()),
        _ => semio_plugin::built_text_node(Label::data(format!("{}: {body_key}", labels.unknown_body.as_str()))).map_err(|_| semio_s_artifact_bim_model_kit::editor::bim::kit::ui_capacity_error()),
        })?
    };
    Ok(semio_plugin::built_to_component_tree(accessible_surface(node, body_key, labels)?))
}

/// 🗺️ The plan window body: the static layer of its linework (kept by the instance for as long as the committed revision, the view, the options and the utility hold, so a pointer move, a hover or a selection never rebuilds it and never reads the model) under the overlay lane of the selection, the hover and the gesture in progress, which is all they re-encode.
#[allow(clippy::too_many_arguments)]
pub fn plan_body(instance: semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::Instance<'_>, doc: &ArtifactView<'_, ModelSnapshot>, cfg: &ConfigView<'_, BimConfig>, view_state: &ViewModel, utility: &str, elements: &[String], outline_selected: &[String], hover: &[String], preview: &semio_s_artifact_bim_model_storey_levels::editor::bim::marks::Preview, cursor: &semio_s_artifact_bim_model_dispatch_context::editor::bim::transient::BimWindowTransient) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan;
    let snapshot = doc.snapshot;
    let labels = bim_labels(view_state);
    let config = plan::config::current(cfg);
    let revision = semio_s_artifact_bim_model_plan_linework::render::plan::framing_revision(&plan::active_view(snapshot, &config).unwrap_or_default());
    let held = semio_s_artifact_bim_model_kit::editor::bim::utilities::draws(utility) || preview.running || semio_s_artifact_bim_model_gestures::editor::bim::gestures::window_worked(instance, view_state.window_id.as_deref().unwrap_or_default(), revision);
    let config = plan::config::BimPlanWindowConfig { framed: config.framed || held, ..config };
    let overlay = semio_s_artifact_bim_model_move_storey::editor::bim::gestures::overlay::plan_records(snapshot, elements, utility, preview, 1.0 / config.viewport.zoom.max(0.01));
    let shown = Demand::plan(&plan::active_view(snapshot, &config).unwrap_or_default(), &plan::active_storey(snapshot, &config).unwrap_or_default());
    let build = |kept| with_view_demand(instance, doc, &asked(doc, shown), |inference, _| plan::static_layer_over(kept, snapshot, inference, &config, labels));
    let layer = match doc.committed_render_operation() {
        Some(operation) => {
            let key = plan::LayerKey::of(operation.canonical_base_revision, snapshot, &config, view_state.locale);
            semio_s_artifact_bim_model_gestures::editor::bim::gestures::plan_layer(instance, view_state.window_id.as_deref().unwrap_or_default(), key, build)
        }
        None => build(None),
    };
    let anchor = semio_s_artifact_bim_model_interaction::editor::bim::interaction::outline::outline_anchor("plan", &plan::active_view(snapshot, &config).unwrap_or_default(), doc.committed_render_operation().map(|operation| operation.canonical_base_revision));
    let body = plan::compose(&layer, snapshot, labels, &anchor, cursor.outline_offset(&anchor), &config, utility, revision, view_state.locale, elements, outline_selected, hover, &overlay)?;
    if snapshot.option_groups.is_empty() && snapshot.worksets.is_empty() {
        return Ok(body);
    }
    with_view_demand(instance, doc, &asked(doc, Demand::of(kinds::OPTIONS)), |inference, _| semio_s_artifact_bim_model_dispatch_context::editor::bim::panels::options::with_switcher(snapshot, inference, &config.selected_options, &config.workset_visibility, labels, &TreeWindows::for_body(view_state, plan::BODY_KEY), body))
}

/// ♿️ The accessible name of a window or panel body, and for a drawing surface how to drive it without a pointer; a body this table does not know keeps its own node.
fn accessible_surface(node: semio_plugin::BuiltNode, body_key: &str, labels: &BimLabels) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let (name, description) = match body_key {
        semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan::BODY_KEY => (labels.window_plan, Some(labels.surface_plan_describe)),
        semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::BODY_KEY => (labels.window_world, Some(labels.surface_world_describe)),
        semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::section::BODY_KEY => (labels.window_section, Some(labels.surface_section_describe)),
        semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::schedule::BODY_KEY => (labels.window_schedule, Some(labels.surface_schedule_describe)),
        semio_s_artifact_bim_model_dispatch_context::editor::bim::modes::edit::windows::family::BODY_KEY => (labels.window_family, Some(labels.surface_family_describe)),
        semio_s_artifact_bim_model_dispatch_context::editor::bim::modes::edit::windows::family::VIEW_BODY_KEY => (labels.window_family_view, Some(labels.surface_family_view_describe)),
        semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::sheet::BODY_KEY => (labels.window_sheet, Some(labels.surface_sheet_describe)),
        semio_s_artifact_bim_model_dispatch_context::editor::bim::panels::options::BODY_KEY => (labels.panel_options, None),
        semio_s_artifact_bim_model_dispatch_context::editor::bim::panels::outliner::BODY_KEY => (labels.panel_outliner, None),
        semio_s_artifact_bim_model_gestures::editor::bim::panels::properties::BODY_KEY => (labels.panel_properties, None),
        semio_s_artifact_bim_model_dispatch_context::editor::bim::panels::library::BODY_KEY => (labels.panel_library, None),
        semio_s_artifact_bim_model_gestures::editor::bim::panels::families::BODY_KEY => (labels.panel_family_browser, Some(labels.browser_surface_describe)),
        semio_s_artifact_bim_model_gestures::editor::bim::panels::classification::BODY_KEY => (labels.panel_classification, Some(labels.classification_surface_describe)),
        semio_s_artifact_bim_model_dispatch_context::editor::bim::panels::diagnostics::BODY_KEY => (labels.panel_diagnostics, Some(labels.diag_surface_describe)),
        semio_s_artifact_bim_model_coordination::editor::bim::panels::coordination::CLASHES_KEY => (labels.panel_clashes, Some(labels.clash_surface_describe)),
        semio_s_artifact_bim_model_coordination::editor::bim::panels::coordination::RULES_KEY => (labels.panel_rules, Some(labels.rules_surface_describe)),
        semio_s_artifact_bim_model_coordination::editor::bim::panels::coordination::ISSUES_KEY => (labels.panel_issues, Some(labels.issues_surface_describe)),
        _ => return Ok(node),
    };
    semio_s_artifact_bim_model_kit::editor::bim::kit::accessible(node, name.as_str(), description.as_ref().map(|description| description.as_str()))
}

impl ArtifactEditor for BimModelApp {
    fn fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
        bim_fault_notices()
    }

    type Snapshot = ModelSnapshot;
    type Mutation = ModelMutation;
    type Config = BimConfig;
    type ConfigMutation = BimConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = BimPresence;
    type PresenceMutation = BimPresenceMutation;
    type Transient = semio_plugin::NoTransient;
    type TransientMutation = semio_plugin::NoTransientMutation;
    type Command = BimCommand;

    const DIALECT: Dialect = BIM_MODEL_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = BIM_MODEL_DOCUMENT_SCHEMA;

    const FILE_ACTIONS: &'static [semio_plugin::FileActionSpec] = &[semio_s_artifact_bim_model_commands::editor::bim::commands::import_issues::FILE_ACTION];

    fn file_action_stream(action: &str, _args: Option<&DslValue>, snapshot: &Self::Snapshot) -> Result<Box<dyn semio_plugin::NaturalFileStream<Vec<Self::Mutation>>>, semio_plugin::MediaError> {
        use semio_s_artifact_bim_model_commands::editor::bim::commands::import_issues;
        match action {
            import_issues::ACTION => Ok(import_issues::stream(snapshot)),
            _ => Err(semio_plugin::MediaError::NotImplemented),
        }
    }

    fn natural_file_codec() -> Option<semio_plugin::NaturalFileCodec> {
        Some(semio_s_artifact_bim_model_io::standards::v1::subsets::any::io::natural::CODEC)
    }

    fn encode_natural_file(snapshot: &Self::Snapshot) -> Result<Vec<u8>, semio_plugin::MediaError> {
        semio_s_artifact_bim_model_io::standards::v1::subsets::any::io::natural::encode(snapshot)
    }

    fn decode_natural_file(bytes: &[u8]) -> Result<Self::Snapshot, semio_plugin::MediaError> {
        semio_s_artifact_bim_model_io::standards::v1::subsets::any::io::natural::decode(bytes)
    }

    fn build_natural_file_decode_owner(bytes: Vec<u8>, contract: semio_plugin::ToolExecutionContract) -> Result<semio_plugin::NaturalFileDecodeOwner<Self::Snapshot>, semio_plugin::MediaError> {
        Ok(semio_plugin::build_streamed_natural_decode(bytes, contract, semio_s_artifact_bim_model_io::standards::v1::subsets::any::io::natural::stream()))
    }

    fn admit_natural_file_decode_owner(bytes: &mut Option<Vec<u8>>, contract: semio_plugin::ToolExecutionContract, receiving: &mut Option<semio_plugin::NaturalFileDecodeOwner<Self::Snapshot>>, cx: &mut semio_plugin::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        semio_plugin::admit_streamed_natural_decode(bytes, &mut None, contract, semio_s_artifact_bim_model_io::standards::v1::subsets::any::io::natural::stream, receiving, cx)
    }

    const PAGED_NATURAL_SOURCE_MAXIMUM_BYTES: u32 = semio_s_artifact_bim_model_io::standards::v1::subsets::any::io::natural::PAGED_MAXIMUM_BYTES;

    fn admit_paged_natural_file_decode_owner(source: &mut Option<semio_plugin::NaturalFilePagedSource>, contract: semio_plugin::ToolExecutionContract, receiving: &mut Option<semio_plugin::NaturalFileDecodeOwner<Self::Snapshot>>, cx: &mut semio_plugin::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        semio_plugin::admit_streamed_natural_decode(&mut None, source, contract, semio_s_artifact_bim_model_io::standards::v1::subsets::any::io::natural::stream, receiving, cx)
    }

    fn document_store_owners_source_demands() -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        semio_plugin::cold_replay_document_store_owners_source_demands::<Self::Snapshot, Self::Mutation>()
    }

    fn build_document_store_owners(grant: semio_framework_value::RetainedCloneGrant) -> Option<Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::Snapshot, Self::Mutation>, semio_framework_value::RetainedCloneProgress), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Snapshot, Self::Mutation>>> {
        Some(semio_plugin::cold_replay_document_store_owners(grant))
    }

    fn bounded_first_step_tool_proofs() -> Vec<semio_plugin::ArtifactBoundedFirstStepProof> {
        type Owner = EditorApp<BimModelApp>;
        BIM_TOOL_IDS.iter().map(|&id| {
            let model_export = is_model_export_tool(id);
            let proof = semio_plugin::ArtifactBoundedFirstStepProof::new::<Owner>(
                "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
                BIM_EDITOR_APP_ID, "BimCommandJobFactory", id, "s.bim.model@1", bim_bounded_contract(model_export),
            );
            if model_export {
                proof.with_factory_type::<Owner, BimCommandJobFactory<true>>()
            } else {
                proof.with_factory_type::<Owner, BimCommandJobFactory<false>>()
            }
        }).collect()
    }

    fn register_tool_job_factories(registry: &mut ArtifactToolFactoryRegistry<'_, EditorApp<Self>>) -> Result<(), Fault> {
        let controller = registry.controller_id().to_string();
        registry.register(BimCommandJobFactory::<false>::new(&controller))?;
        registry.register(BimCommandJobFactory::<true>::new(&controller))
    }

    fn build_instance_operation_owner() -> Box<dyn semio_plugin::ArtifactInstanceOperationOwner> {
        Box::<semio_s_artifact_bim_model_gestures::editor::bim::gestures::GestureOwner>::default()
    }

    fn build_tool_job(request: &mut Option<ArtifactOwnedToolJobRequest<EditorApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction:&mut semio_plugin::__job::OriginalConstructionAdmission,cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
        if !BIM_TOOL_IDS.contains(&original.tool_id.as_str()) {
            return Ok(false);
        }
        if original.command.command_id() != original.tool_id || bim_bounded_extent(&original.command).is_none() {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "Bim command does not match its exact registered tool").into());
        }
        let tool_id = original.command.command_id();
        if matches!(&*original.command, BimCommand::ExportScheduleCsv(_)) {
            return semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, BimCommand::command_id, BIM_BOUNDED_RAW_BYTES, BIM_BOUNDED_WORK_ITEMS, false, |request| {
                export_schedule_csv::ScheduleCsvWork::new(tool_id, request.instance_operation_owner.clone())
            });
        }
        if matches!(&*original.command, BimCommand::ExportModel(command) if command.format == "gbxml") {
            return semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, BimCommand::command_id, BIM_BOUNDED_RAW_BYTES, BIM_BOUNDED_WORK_ITEMS, false, |request| {
                export_model::GbxmlExportWork::new(tool_id, request.instance_operation_owner.clone())
            });
        }
        semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, BimCommand::command_id, BIM_BOUNDED_RAW_BYTES, BIM_BOUNDED_WORK_ITEMS, false, |request| -> Box<dyn ArtifactCommandWork<EditorApp<Self>>> { match &*request.command {
            BimCommand::AnalyseModel(_) => Box::new(analyse_model::AnalyseWork::new(tool_id, request.instance_operation_owner.clone())),
            BimCommand::ExportModel(_) => Box::new(export_model::ModelExportWork::new(tool_id, request.instance_operation_owner.clone())),
            BimCommand::ExportSheets(_) => Box::new(export_sheets::SheetsExportWork::new(tool_id, request.instance_operation_owner.clone())),
            _ => Box::new(BimCommandWork::new(tool_id, request.instance_operation_owner.clone())),
        } })
    }

    fn app_schema() -> Option<::semio_framework_schema_registry::AppSchemaDescriptor> {
        Some(app_schema_descriptor())
    }

    fn reference_birth()->Option<fn()->Result<ModelSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(ModelSnapshot::default())
    })}

    fn io() -> Option<AppIo> {
        Some(bim_io())
    }

    fn build_artifact_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Snapshot, Self::Mutation>>> {
        Some(store::cold_mutation_apply_preparation_factory::<Self::Snapshot, Self::Mutation>())
    }

    fn build_config_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Config, Self::ConfigMutation>>> {
        Some(store::snapshot_clone_preparation::config_apply_preparation_factory::<BimConfig, BimConfigMutation>())
    }

    fn build_draft_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::DraftStore<Self::Draft, Self::DraftMutation>>>> {
        Some(semio_plugin::no_draft_store_disposer())
    }

    fn build_presence_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::ArtifactEphemeralOneItemPreparationFactory<Self::Presence, Self::PresenceMutation>>> {
        Some(semio_plugin::cold_transient_preparation_factory::<Self::Presence, Self::PresenceMutation>())
    }

    fn build_transient_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::TransientStore<Self::Transient, Self::TransientMutation>>>> {
        Some(semio_plugin::no_transient_store_disposer())
    }

    fn build_transient_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Transient>>> {
        Some(semio_plugin::no_transient_local_root_retirement_factory())
    }

    fn register_window_config_owners(registry: &mut semio_plugin::WindowConfigOwnerRegistry) -> Result<(), Fault> {
        semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan::config::register(registry)?;
        semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::config::register(registry)?;
        semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::section::config::register(registry)?;
        semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::schedule::config::register(registry)?;
        semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::sheet::config::register(registry)
    }

    fn register_window_transient_owners(registry: &mut semio_plugin::WindowTransientOwnerRegistry) -> Result<(), Fault> {
        semio_s_artifact_bim_model_dispatch_context::editor::bim::transient::register(registry)
    }

    fn mounted_job_maintenance_demands(_instance_id: u32, _body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        Ok(semio_framework_value::RetirementDemand::default())
    }

    fn mounted_job_maintenance_step(_instance_id: u32,cx:&mut semio_framework_job::StepContext<'_>,_grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Result<semio_plugin::PluginLifecycleStep,semio_plugin::PluginLifecycleFailure> {
        Ok(semio_plugin::PluginLifecycleStep::Complete(semio_framework_value::retained_clone::RetainedCloneProgress::default()))
    }

    fn mounted_job_close_demands(_instance_id: u32, _body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        Ok(semio_framework_value::RetirementDemand::default())
    }

    fn document_query(snapshot: &ModelSnapshot, _revision: u64, capability: &str, payload: &[u8], output: &mut [u8], admit: &mut dyn FnMut(u64) -> bool) -> Option<usize> {
        picks::answer(snapshot, capability, payload, output, admit)
    }

    fn entity_label(snapshot: &ModelSnapshot, _kinds: &[String], id: &str) -> Option<LocalizedLabel> {
        let name = kind_holding(snapshot, id).and_then(|row| (row.name)(snapshot, id))?;
        Some(LocalizedLabel::native(&name, &name))
    }

    fn interaction_topology(doc: &ArtifactView<'_, ModelSnapshot>, _cfg: &ConfigView<'_, BimConfig>) -> Result<protocol::InteractionTopology, semio_framework_value::ValueError> {
        Ok(semio_s_artifact_bim_model_interaction::editor::bim::interaction::topology(doc.snapshot))
    }

    fn clipboard_media_type() -> Option<semio_plugin::MediaType> {
        Some(semio_s_artifact_bim_model_move_storey::editor::bim::clipboard::media_type())
    }

    fn copy_fragment(doc: &ArtifactView<'_, ModelSnapshot>, cfg: &ConfigView<'_, BimConfig>, interaction: &InteractionView<'_>) -> Result<semio_plugin::kernel::ClipboardFragment, semio_plugin::kernel::ClipboardError> {
        let acted = clipboard_selection(doc, cfg, interaction, false).map_err(semio_plugin::kernel::ClipboardError::Refused)?;
        semio_s_artifact_bim_model_move_storey::editor::bim::clipboard::fragment(doc.snapshot, &acted)
    }

    fn cut_fragment(doc: &ArtifactView<'_, ModelSnapshot>, cfg: &ConfigView<'_, BimConfig>, interaction: &InteractionView<'_>) -> Result<semio_plugin::kernel::ClipboardFragment, semio_plugin::kernel::ClipboardError> {
        let acted = clipboard_selection(doc, cfg, interaction, true).map_err(semio_plugin::kernel::ClipboardError::Refused)?;
        semio_s_artifact_bim_model_move_storey::editor::bim::clipboard::fragment(doc.snapshot, &acted)
    }

    fn cut_operations(doc: &ArtifactView<'_, ModelSnapshot>, cfg: &ConfigView<'_, BimConfig>, interaction: &InteractionView<'_>) -> Vec<ModelMutation> {
        let acted = clipboard_selection(doc, cfg, interaction, true).unwrap_or_default();
        semio_s_artifact_bim_model_gestures::editor::bim::commands::delete_selection::plan(doc.snapshot, &semio_s_artifact_bim_model_move_storey::editor::bim::clipboard::placeable(doc.snapshot, &acted).unwrap_or_default()).mutations
    }

    fn paste_emit(doc: &ArtifactView<'_, ModelSnapshot>, _cfg: &ConfigView<'_, BimConfig>, fragment: &semio_plugin::kernel::ClipboardFragment, placement: &semio_plugin::kernel::PastePlacement) -> Result<Emit<ModelMutation, BimConfigMutation, Self::DraftMutation>, semio_plugin::kernel::ClipboardError> {
        semio_s_artifact_bim_model_move_storey::editor::bim::clipboard::paste(doc, fragment, placement)
    }

    fn command_id(command: &BimCommand) -> &'static str {
        command.command_id()
    }

    fn command_from_action(action: &str, args: &mut Option<DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
        let args = args.as_ref();
        args_bridge::command_from_action(action, args)
    }

    fn handle(
        command: &BimCommand,
        doc: &ArtifactView<'_, ModelSnapshot>,
        cfg: &ConfigView<'_, BimConfig>,
        interaction: &InteractionView<'_>,
        view_state: Option<&ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &EngineHandles,
    ) -> Result<Emit<ModelMutation, BimConfigMutation, Self::DraftMutation>, Fault> {
        let mut ctx = BimDispatchCtx::new(selection_ids(interaction, semio_s_artifact_bim_model_interaction::editor::bim::interaction::BIM_ELEMENT_DOMAIN), selection_ids(interaction, semio_s_artifact_bim_model_interaction::editor::bim::interaction::BIM_LIBRARY_DOMAIN), view_state, cfg.window, None).configured(cfg.snapshot);
        let emit = crate::editor::bim::dispatch_on_shown(command, doc, cfg, &mut ctx)?;
        Ok(refresh_scope::scoped(command, &ctx.window_kind, &ctx.window_transient, ctx.transient_out.as_ref(), emit))
    }

    fn interaction_scope(verb: semio_framework::InteractionVerb, domains: &[&str]) -> Option<semio_framework::kernel::UiDirtyScope> {
        refresh_scope::interaction_scope(verb, domains)
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, ModelSnapshot>, cfg: &ConfigView<'_, BimConfig>, view_state: &ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        render_body(None, body_key, doc, cfg, view_state, &[], &[], &[], &[], &Default::default(), &Default::default())
    }

    fn render_with_instance_operation_owner(owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle, body_key: &str, doc: &ArtifactView<'_, ModelSnapshot>, cfg: &ConfigView<'_, BimConfig>, view_state: &ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        render_body(Some(owner), body_key, doc, cfg, view_state, &[], &[], &[], &[], &Default::default(), &Default::default())
    }

    fn render_with_request_context(
        owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, ModelSnapshot>,
        cfg: &ConfigView<'_, BimConfig>,
        view_state: &ViewModel,
        transient: &semio_plugin::TransientView<'_, semio_plugin::NoTransient>,
        interaction: &InteractionView<'_>,
        cx:&mut semio_plugin::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree> {
        let rendered:semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree>=(||{
        use semio_s_artifact_bim_model_interaction::editor::bim::interaction::{BIM_ELEMENT_DOMAIN, BIM_LIBRARY_DOMAIN};
        let ghosts_before = owner.with_mut::<semio_s_artifact_bim_model_gestures::editor::bim::gestures::GestureOwner, _>(|owner| Ok(owner.ghosts_before())).unwrap_or_default();
        use semio_s_artifact_bim_model_dispatch_context::editor::bim::transient::{self, BimWindowTransient};
        let mut local = transient::current(transient);
        let cursor = BimWindowTransient { outline_anchor: std::mem::take(&mut local.outline_anchor), outline_offset: local.outline_offset, ..Default::default() };
        let preview = local.shown(ghosts_before);
        use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::{plan, schedule, section, sheet, world};
        let selected = selection_ids(interaction, BIM_ELEMENT_DOMAIN);
        let windows = [plan::BODY_KEY, world::BODY_KEY, section::BODY_KEY, sheet::BODY_KEY, schedule::BODY_KEY];
        let grouped;
        let elements = if windows.contains(&body_key) {
            grouped = semio_s_artifact_bim_model_dispatch_context::editor::bim::dispatch_context::grouped(doc.snapshot, &selected, &cfg.snapshot.entered_group);
            grouped.as_slice()
        } else { selected.as_slice() };
        render_body(Some(owner), body_key, doc, cfg, view_state, elements, &selected, &selection_ids(interaction, BIM_LIBRARY_DOMAIN), &hover_ids(interaction, BIM_ELEMENT_DOMAIN), &preview, &cursor)

        })();
        rendered.map(Some).map_err(Into::into)
        }

    fn context_menu_with_request_context(
        request: &ContextMenuRequest,
        _doc: &ArtifactView<'_, ModelSnapshot>,
        _cfg: &ConfigView<'_, BimConfig>,
        view_state: &ViewModel,
        interaction: &InteractionView<'_>,
        registry: &AppActionRegistry,
    ) -> Vec<ContextMenuItemSpec> {
        let selected = !selection_ids(interaction, interaction::BIM_ELEMENT_DOMAIN).is_empty();
        window_menu(request, view_state, registry, selected)
    }

    fn window_engagements(doc: &ArtifactView<'_, ModelSnapshot>, cfg: &ConfigView<'_, BimConfig>, view_state: &ViewModel) -> HashMap<String, WindowEngagement> {
        use semio_s_artifact_bim_model_dispatch_context::editor::bim::chrome;
        let (found, checking) = problems_of(doc);
        let facts = chrome::Facts { checking, ..chrome::facts(doc.snapshot, cfg, view_state) };
        chrome::engagements(doc.snapshot, view_state, &facts, found.as_ref())
    }

    fn window_engagements_with_request_context(
        doc: &ArtifactView<'_, ModelSnapshot>,
        cfg: &ConfigView<'_, BimConfig>,
        view_state: &ViewModel,
        transient: &semio_plugin::TransientView<'_, semio_plugin::NoTransient>,
        interaction: &InteractionView<'_>,
    ) -> HashMap<String, WindowEngagement> {
        use semio_s_artifact_bim_model_interaction::editor::bim::interaction::{BIM_ELEMENT_DOMAIN, BIM_LIBRARY_DOMAIN};
        use semio_s_artifact_bim_model_dispatch_context::editor::bim::chrome;
        let utility = semio_s_artifact_bim_model_kit::editor::bim::utilities::active(view_state);
        let (found, checking) = problems_of(doc);
        let facts = chrome::Facts {
            checking,
            selected: semio_s_artifact_bim_model_dispatch_context::editor::bim::dispatch_context::grouped(doc.snapshot, &selection_ids(interaction, BIM_ELEMENT_DOMAIN), &cfg.snapshot.entered_group).len(),
            library: selection_ids(interaction, BIM_LIBRARY_DOMAIN),
            stage: semio_s_artifact_bim_model_dispatch_context::editor::bim::transient::current(transient).gesture.of(utility),
            ..chrome::facts(doc.snapshot, cfg, view_state)
        };
        chrome::engagements(doc.snapshot, view_state, &facts, found.as_ref())
    }

    fn pending_effects(owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle, doc: &semio_plugin::ArtifactPendingView<'_, ModelSnapshot>, _cfg: &ConfigView<'_, BimConfig>, _view: Option<&ViewModel>) -> Vec<semio_framework::kernel::Effect> {
        if !claim_background(Some(owner), doc.render_operation().canonical_base_revision) {
            return Vec::new();
        }
        vec![semio_framework::kernel::Effect::DispatchAction { req: semio_plugin::RequestId(0), action: "analyseModel".into(), args: None, delay_ms: 0 }]
    }

    fn window_measures(doc: &ArtifactView<'_, ModelSnapshot>, cfg: &ConfigView<'_, BimConfig>, view_state: &ViewModel) -> HashMap<String, Vec<WindowMeasure>> {
        semio_s_artifact_bim_model_dispatch_context::editor::bim::chrome::measures(doc.snapshot, cfg, view_state)
    }
}
//#endregion 🔖️BimModelApp

#[cfg(test)]
#[path = "🧪️tests/🚧️declared-action-law/🦀️.rs"]
mod declared_action_law;
