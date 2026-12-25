//! 🧭️ Dispatch and artifact editor: the command dispatch, the render body and the `ArtifactEditor` implementation with its transient render. See [`super`].

use super::*;
use crate::editor::wfc2d::collapse_view::collapse_view;

//#region 🔖️Editor
/// ✏️ The whole command→emission rule set, as a free function over plain values. `ArtifactEditor::handle`
/// only adapts the framework's view bundle onto this: `InteractionView` has `pub(crate)` fields, so
/// this crate's own tests cannot construct one and would otherwise have no way to exercise dispatch
/// at all (cad's own test-harness precedent, `📐️cad/…/✏️editor/🧪️tests/🔬️unit/🦀️.rs`).
///
/// A pin gesture reads the PANE's armed tile rather than a global one, so two panes can pin different
/// tiles. Camera and armed-tile verbs go to the pane config and never touch the document lanes. A node-graph gesture
/// commits through the drag tool as ONE transaction minted from `authoring_seed` (the admission's; empty for a view
/// without command authority, which publishes plainly).
pub fn dispatch(command: &Wfc2dEditorCommand, document: &Wfc2dSnapshot, config: &Wfc2dConfig, authoring_seed: &str) -> Result<Emit<Wfc2dMutation, Wfc2dConfigMutation>, Fault> {
    dispatch_shown(command, document, config, authoring_seed, &Default::default(), None, None)
}

/// ✏️ [`dispatch`] with the assignment the preview shows, which `keep-preview` turns into pins.
fn dispatch_shown(command: &Wfc2dEditorCommand, document: &Wfc2dSnapshot, config: &Wfc2dConfig, authoring_seed: &str, shown: &std::collections::BTreeMap<String, String>, window_id: Option<&str>, locale: Option<semio_ui_locale::Locale>) -> Result<Emit<Wfc2dMutation, Wfc2dConfigMutation>, Fault> {
    let mutation = match command {
        Wfc2dEditorCommand::ChangeCamera { x, y, zoom } => {
            let mutations = vec![Wfc2dConfigMutation::ChangeCamera(crate::editor::wfc2d::config::ChangeCamera { x: *x, y: *y, zoom: *zoom })];
            return Ok(Emit::config(mutations));
        }
        Wfc2dEditorCommand::SyncCamera { surface_id, x, y, zoom } => {
            if !preview::owns_surface(surface_id) || !(x.is_finite() && y.is_finite() && zoom.is_finite() && *zoom > 0.0) {
                return Ok(Emit::default());
            }
            return Ok(Emit::config(vec![Wfc2dConfigMutation::ChangeCamera(crate::editor::wfc2d::config::ChangeCamera { x: *x, y: *y, zoom: *zoom })]));
        }
        Wfc2dEditorCommand::ChangeActiveTile { tile_id } => {
            let mutations = vec![Wfc2dConfigMutation::ChangeActiveTile(crate::editor::wfc2d::config::ChangeActiveTile { tile_id: tile_id.clone() })];
            return Ok(Emit::config(mutations));
        }
        Wfc2dEditorCommand::Solve => {
            return Ok(Emit { effects: fill::start_fill_effects(window_id), ..Default::default() });
        }
        Wfc2dEditorCommand::CommitFill { .. } => {
            return Ok(Emit::default());
        }
        Wfc2dEditorCommand::PinSlots { ids, tile_id } => {
            let tile = if tile_id.is_empty() { wfc2d_active_tile_id(config, document) } else { Some(tile_id.clone()) };
            let Some(tile) = tile else {
                return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc2d.tile.unknown-pin"), "No tile is armed and the document declares none."));
            };
            require_tile(document, &tile)?;
            let mutations = manual_collapse::pin_slots(document, require_chosen(ids)?, &tile)
                .map_err(|barring| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc2d.pin.tile-excluded"), "a restriction excludes the tile; change or lift the restriction first").with_param("count", barring.to_string()))?;
            return Ok(Emit::mutations(mutations));
        }
        Wfc2dEditorCommand::RestrictSlots { ids, tile_ids } => {
            for tile in tile_ids {
                require_tile(document, tile)?;
            }
            if tile_ids.is_empty() {
                return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc2d.restrict.no-tile"), "a restriction must keep at least one tile"));
            }
            return Ok(Emit::mutations(manual_collapse::restrict_slots(document, require_chosen(ids)?, tile_ids)));
        }
        Wfc2dEditorCommand::ReleaseSlots { ids } => return Ok(Emit::mutations(manual_collapse::release_slots(document, require_chosen(ids)?))),
        Wfc2dEditorCommand::KeepPreview { ids } => {
            let mutations = manual_collapse::keep_slots(document, ids, shown);
            if mutations.is_empty() {
                return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc2d.keep.nothing-shown"), "no solved slot of the choice is left to pin; solve first"));
            }
            return Ok(Emit::mutations(mutations));
        }
        Wfc2dEditorCommand::CollapseSelectedSlots { ids } => {
            require_chosen(ids)?;
            return Ok(Emit { effects: fill::start_fill_effects(window_id), ..Default::default() });
        }
        Wfc2dEditorCommand::CanvasPointerDown {} | Wfc2dEditorCommand::CanvasPointerMove {} | Wfc2dEditorCommand::CanvasPointerUp { cancelled: true, .. } => return Ok(Emit::default()),
        Wfc2dEditorCommand::CanvasPointerUp { x, y, drag_x, drag_y, merge, .. } => {
            let zoom = if config.camera_zoom.is_finite() && config.camera_zoom > 0.0 { config.camera_zoom } else { 1.0 };
            let dragged = drag_x.hypot(*drag_y) >= WFC_2D_DRAG_TRAVEL;
            let picked: Vec<String> = match dragged {
                true => preview::preview_pick_rect(document, [x - drag_x / zoom, y - drag_y / zoom], [*x, *y]),
                false => preview::preview_pick(document, *x, *y, zoom).into_iter().collect(),
            };
            if picked.is_empty() && merge != "replace" {
                return Ok(Emit::default());
            }
            return Ok(Emit::effect(wfc2d_select_effect(&picked, merge, if dragged { "rectangle" } else { "pick" })?));
        }
        Wfc2dEditorCommand::SelectNeighbours { ids } => return Ok(Emit::effect(wfc2d_select_effect(&slot_facts::with_neighbours(document, require_chosen(ids)?), "replace", "pick")?)),
        Wfc2dEditorCommand::SelectConnected { ids } => return Ok(Emit::effect(wfc2d_select_effect(&slot_facts::connected(document, require_chosen(ids)?), "replace", "pick")?)),
        Wfc2dEditorCommand::NodeGraphEdit { operations_json } => {
            let gesture = wfc2d_node_graph_edit(document, operations_json)?;
            return Ok(drag::wfc2d_drag_tool(WFC_2D_NODE_GRAPH_EDIT, authoring_seed, document, gesture.prepared, &gesture.records, wfc2d_graph_scale(document)).into());
        }
        Wfc2dEditorCommand::SetActiveExample { example_id } => {
            let Some(next) = wfc2d_example_document(example_id) else {
                return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc2d.example.unknown"), format!("wfc 2d has no example '{example_id}'")));
            };
            let content = crate::schema::mutations::replace_content::Wfc2dContent::of(&next);
            return Ok(if content.is_held_by(document) { Emit::default() } else { Emit::mutations(vec![crate::mutations::replace_content(content)]) });
        }
        Wfc2dEditorCommand::ExportMedia { format } => return media::export(document, shown, format, locale),
        Wfc2dEditorCommand::LoadMediaRequest {} => return Ok(media::request()),
        Wfc2dEditorCommand::ImportMediaFile { name, payload } => return media::import(document, name, payload),
        Wfc2dEditorCommand::ChangeSeed { seed } => change_seed(*seed),
        Wfc2dEditorCommand::ChangeSolver { heuristic, max_backtracks, restart, restart_base, restart_factor, max_attempts } => {
            let solver = crate::schema::snapshot::Wfc2dSolver::from_parts(heuristic, *max_backtracks, restart, *restart_base, *restart_factor, *max_attempts).map_err(|reason| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc2d.solver.invalid"), reason))?;
            crate::schema::mutations::change_solver::change_solver(solver)
        },
        Wfc2dEditorCommand::CreateSlot { id, x, y, width, height } => {
            let id = if id.is_empty() { wfc2d_fresh_id("slot", |candidate| document.slots.iter().any(|slot| slot.id == candidate))? } else { id.clone() };
            require_fresh(document.slots.iter().any(|slot| slot.id == id), "slot", &id)?;
            create_slot(Wfc2dSlot { id, x: *x, y: *y, width: *width, height: *height, pinned_tile_id: None, allowed_tile_ids: Vec::new() })
        }
        Wfc2dEditorCommand::DeleteSlot { id } => {
            require_slot(document, id)?;
            delete_slot(id.clone())
        }
        Wfc2dEditorCommand::MoveSlot { id, x, y } => {
            require_slot(document, id)?;
            move_slot(id.clone(), *x, *y)
        }
        Wfc2dEditorCommand::ResizeSlot { id, width, height } => {
            require_slot(document, id)?;
            resize_slot(id.clone(), *width, *height)
        }
        Wfc2dEditorCommand::ConnectSlots { id, from_slot_id, to_slot_id, relation } => {
            require_slot(document, from_slot_id)?;
            require_slot(document, to_slot_id)?;
            let id = if id.is_empty() { wfc2d_fresh_edge_id(document, from_slot_id, to_slot_id) } else { id.clone() };
            require_fresh(document.edges.iter().any(|edge| edge.id == id), "adjacency", &id)?;
            connect_slots(Wfc2dSlotEdge {
                id,
                from_slot_id: from_slot_id.clone(),
                to_slot_id: to_slot_id.clone(),
                relation: if relation.is_empty() { crate::schema::snapshot::WFC_2D_DEFAULT_RELATION.into() } else { relation.clone() },
            })
        }
        Wfc2dEditorCommand::DisconnectSlots { id } => {
            require_edge(document, id)?;
            disconnect_slots(id.clone())
        }
        Wfc2dEditorCommand::PinSlot { id, tile_id } => {
            require_slot(document, id)?;
            let tile = if tile_id.is_empty() { wfc2d_active_tile_id(config, document) } else { Some(tile_id.clone()) };
            let Some(tile) = tile else {
                return Err(Fault::new(semio_plugin::FaultOrigin::Plugin, semio_plugin::FaultCode::new("wfc2d.tile.unknown-pin"), "No tile is armed and the document declares none."));
            };
            require_tile(document, &tile)?;
            if document.slots.iter().any(|slot| &slot.id == id && slot.excludes(&tile)) {
                return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc2d.pin.tile-excluded"), "a restriction excludes the tile; change or lift the restriction first").with_param("count", "1".to_string()));
            }
            pin_slot(id.clone(), tile.clone())
        }
        Wfc2dEditorCommand::UnpinSlot { id } => {
            require_slot(document, id)?;
            unpin_slot(id.clone())
        }
        Wfc2dEditorCommand::CreateTile { id, label, weight, shape, color } => {
            let id = if id.is_empty() { wfc2d_fresh_id("tile", |candidate| document.tiles.iter().any(|tile| tile.id == candidate))? } else { id.clone() };
            require_fresh(document.tiles.iter().any(|tile| tile.id == id), "tile", &id)?;
            create_tile(Wfc2dTile { id, label: label.clone(), weight: *weight, media: wfc2d_authored_media(shape, color)? })
        }
        Wfc2dEditorCommand::DeleteTile { id } => {
            require_tile(document, id)?;
            delete_tile(id.clone())
        }
        Wfc2dEditorCommand::ChangeTileWeight { tile_id, weight } => {
            require_tile(document, tile_id)?;
            change_tile_weight(tile_id.clone(), *weight)
        }
        Wfc2dEditorCommand::ChangeTileLabel { tile_id, label } => {
            require_tile(document, tile_id)?;
            change_tile_label(tile_id.clone(), label.clone())
        }
        Wfc2dEditorCommand::ChangeTileMedia { tile_id, shape, color } => {
            require_tile(document, tile_id)?;
            change_tile_media(tile_id.clone(), wfc2d_authored_media(shape, color)?)
        }
        Wfc2dEditorCommand::CreateRule { id, tile_a_id, tile_b_id, relation, allowed } => {
            require_tile(document, tile_a_id)?;
            require_tile(document, tile_b_id)?;
            let id = if id.is_empty() { wfc2d_fresh_id("rule", |candidate| document.rules.iter().any(|rule| rule.id == candidate))? } else { id.clone() };
            require_fresh(document.rules.iter().any(|rule| rule.id == id), "rule", &id)?;
            create_rule(Wfc2dRule { id, tile_a_id: tile_a_id.clone(), tile_b_id: tile_b_id.clone(), relation: relation.clone(), allowed: *allowed })
        }
        Wfc2dEditorCommand::ChangeRule { id, tile_a_id, tile_b_id, relation, allowed } => {
            require_rule(document, id)?;
            require_tile(document, tile_a_id)?;
            require_tile(document, tile_b_id)?;
            change_rule(id.clone(), tile_a_id.clone(), tile_b_id.clone(), relation.clone(), *allowed)
        }
        Wfc2dEditorCommand::DeleteRule { id } => {
            require_rule(document, id)?;
            delete_rule(id.clone())
        }
        Wfc2dEditorCommand::ChangeEdgeRelation { id, relation } => {
            require_edge(document, id)?;
            change_edge_relation(id.clone(), relation.clone())
        }
    };
    Ok(Emit::mutations(vec![mutation]))
}

/// 📏️ How far a press must travel on the preview, in surface pixels, to be a rectangle rather than a click.
const WFC_2D_DRAG_TRAVEL: f64 = 4.0;

/// 🔲️ The surface vector of a released drag: from where the canvas's `path` began to the release point; none without a path.
fn wfc2d_drag(args: Option<&semio_framework_value::DslValue>) -> (f64, f64) {
    let Some(semio_framework_value::DslValue::Object(entries)) = args else { return (0.0, 0.0) };
    let start = entries.iter().find(|(name, _)| name == "path").and_then(|(_, path)| match path {
        semio_framework_value::DslValue::Array(points) => match points.first() {
            Some(semio_framework_value::DslValue::Array(point)) if point.len() >= 2 => point[0].as_f64().zip(point[1].as_f64()),
            _ => None,
        },
        _ => None,
    });
    start.map_or((0.0, 0.0), |(x, y)| (arg_f64(args, "x", x) - x, arg_f64(args, "y", y) - y))
}

/// 🎯️ The ids one interaction domain currently selects, empty when the domain was never selected.
pub fn wfc2d_selection(interaction: &protocol::InteractionState, domain: &str) -> Vec<String> {
    interaction.selection.get(domain).map(|selection| artifact_panel::editor_ids(&selection.ids)).unwrap_or_default()
}

/// 🎯️ The `nth` selected id of one kind: a slot id is bare, every other entity carries its `kind:` prefix.
fn wfc2d_pick(ids: &[String], prefix: &str, nth: usize) -> Option<String> {
    match prefix.is_empty() {
        true => ids.iter().filter(|id| !WFC_2D_ENTITY_PREFIXES.iter().any(|prefix| id.starts_with(prefix))).nth(nth).cloned(),
        false => ids.iter().filter_map(|id| id.strip_prefix(prefix)).nth(nth).map(str::to_string),
    }
}

/// 🎯️ The slots a batch verb acts on: the ones it names, else the selected ones.
pub fn wfc2d_targets(document: &Wfc2dSnapshot, ids: &[String], selection: &[String]) -> Vec<String> {
    let named = if ids.is_empty() { selection } else { ids };
    document.slots.iter().filter(|slot| named.contains(&slot.id)).map(|slot| slot.id.clone()).collect()
}

fn require_chosen(ids: &[String]) -> Result<&[String], Fault> {
    match ids.is_empty() {
        false => Ok(ids),
        true => Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc2d.selection.no-slot"), "select at least one slot first")),
    }
}

/// 🧮️ The set algebra of a preview click: shift adds, ctrl or meta takes away, both invert.
pub fn wfc2d_merge(shift: bool, command: bool) -> semio_plugin::MergeMode {
    match (shift, command) {
        (true, true) => semio_plugin::MergeMode::Invertive,
        (true, false) => semio_plugin::MergeMode::Additive,
        (false, true) => semio_plugin::MergeMode::Subtractive,
        (false, false) => semio_plugin::MergeMode::Replace,
    }
}

/// 🕹️ Writes `ids` into the artifact's one selection through the framework's own interaction verb; each id's prefix names its granularity.
fn wfc2d_select_effect(ids: &[String], merge: &str, method: &str) -> Result<semio_framework::kernel::Effect, Fault> {
    let text = |value: &str| semio_framework_pack_json::Value::String(value.into());
    let targets: Vec<semio_framework_pack_json::Value> = ids
        .iter()
        .map(|id| {
            let granularity = if id.starts_with("edge:") { artifact_panel::WFC_2D_GRANULARITY_EDGE } else { artifact_panel::WFC_2D_GRANULARITY_SLOT };
            semio_framework_pack_json::object([("granularity".into(), text(granularity)), ("id".into(), text(&artifact_panel::target_of(id)))])
        })
        .collect();
    let args = semio_framework_pack_json::object([("domainId".into(), text(WFC_2D_SLOT_DOMAIN)), ("targets".into(), text(&semio_framework_pack_json::to_string(&semio_framework_pack_json::array(targets)))), ("merge".into(), text(merge)), ("method".into(), text(method))]);
    Ok(semio_framework::kernel::Effect::DispatchAction { req: semio_plugin::RequestId(0), action: semio_plugin::INTERACTION_SELECT_ACTION_ID.into(), args: Some(semio_framework_pack_json::to_dsl_value(&args)), delay_ms: 0 })
}

fn wfc2d_fill(target: &mut String, found: Option<String>) {
    if target.is_empty() {
        if let Some(found) = found {
            *target = found;
        }
    }
}

/// 🎯️ Names the entity a verb left blank from what the human selected. A verb that already names its
/// entity is untouched, so an agent addressing ids explicitly never reads the selection. The first two
/// selected slots are an adjacency's ends, the first two selected tiles a rule's pair.
fn wfc2d_with_selection(mut command: Wfc2dEditorCommand, document: &Wfc2dSnapshot, selection: &[String]) -> Wfc2dEditorCommand {
    let slot = |nth: usize| wfc2d_pick(selection, "", nth);
    let tile = |nth: usize| wfc2d_pick(selection, "tile:", nth);
    match &mut command {
        Wfc2dEditorCommand::DeleteSlot { id } | Wfc2dEditorCommand::MoveSlot { id, .. } | Wfc2dEditorCommand::ResizeSlot { id, .. } | Wfc2dEditorCommand::UnpinSlot { id } => wfc2d_fill(id, slot(0)),
        Wfc2dEditorCommand::PinSlot { id, tile_id } => {
            wfc2d_fill(id, slot(0));
            wfc2d_fill(tile_id, tile(0));
        }
        Wfc2dEditorCommand::ConnectSlots { from_slot_id, to_slot_id, .. } => {
            wfc2d_fill(from_slot_id, slot(0));
            wfc2d_fill(to_slot_id, slot(1));
        }
        Wfc2dEditorCommand::DisconnectSlots { id } | Wfc2dEditorCommand::ChangeEdgeRelation { id, .. } => wfc2d_fill(id, wfc2d_pick(selection, "edge:", 0)),
        Wfc2dEditorCommand::DeleteTile { id } => wfc2d_fill(id, tile(0)),
        Wfc2dEditorCommand::ChangeTileWeight { tile_id, .. } | Wfc2dEditorCommand::ChangeTileLabel { tile_id, .. } | Wfc2dEditorCommand::ChangeTileMedia { tile_id, .. } | Wfc2dEditorCommand::ChangeActiveTile { tile_id } => wfc2d_fill(tile_id, tile(0)),
        Wfc2dEditorCommand::CreateRule { tile_a_id, tile_b_id, .. } => {
            wfc2d_fill(tile_a_id, tile(0));
            wfc2d_fill(tile_b_id, tile(1));
        }
        Wfc2dEditorCommand::ChangeRule { id, tile_a_id, tile_b_id, .. } => {
            wfc2d_fill(id, wfc2d_pick(selection, "rule:", 0));
            wfc2d_fill(tile_a_id, tile(0));
            wfc2d_fill(tile_b_id, tile(1));
        }
        Wfc2dEditorCommand::DeleteRule { id } => wfc2d_fill(id, wfc2d_pick(selection, "rule:", 0)),
        Wfc2dEditorCommand::PinSlots { ids, tile_id } => {
            *ids = wfc2d_targets(document, ids, selection);
            wfc2d_fill(tile_id, tile(0));
        }
        Wfc2dEditorCommand::RestrictSlots { ids, .. } | Wfc2dEditorCommand::ReleaseSlots { ids } | Wfc2dEditorCommand::KeepPreview { ids } | Wfc2dEditorCommand::CollapseSelectedSlots { ids } | Wfc2dEditorCommand::SelectNeighbours { ids } | Wfc2dEditorCommand::SelectConnected { ids } => *ids = wfc2d_targets(document, ids, selection),
        _ => {}
    }
    command
}

/// ✏️ [`dispatch`] after naming the blanks of `command` from the selection.
pub fn dispatch_selected(command: &Wfc2dEditorCommand, document: &Wfc2dSnapshot, config: &Wfc2dConfig, authoring_seed: &str, selection: &[String], shown: &std::collections::BTreeMap<String, String>, window_id: Option<&str>, locale: Option<semio_ui_locale::Locale>) -> Result<Emit<Wfc2dMutation, Wfc2dConfigMutation>, Fault> {
    dispatch_shown(&wfc2d_with_selection(command.clone(), document, selection), document, config, authoring_seed, shown, window_id, locale)
}

/// 🪟️ The window a solve runs in, one per view so that every window addresses the same run: the dispatching or focused
/// preview, else the first preview, else (with no preview open) the dispatching or focused window.
pub fn wfc2d_run_window(view_state: Option<&semio_plugin::ViewModel>) -> Option<&str> {
    let view = view_state?;
    let dispatching = view.window_id.as_deref().or(view.focused_window_id.as_deref());
    let mut previews = view.window_instances.iter().filter(|window| window.window_kind_id == preview::WFC_2D_PREVIEW_WINDOW).map(|window| window.id.as_str());
    let first = previews.clone().next();
    previews.find(|id| Some(*id) == dispatching).or(first).or(dispatching)
}

/// 🖼️ The whole render rule set, likewise free of the framework's view bundle so a test can call it.
pub fn render_body(
    body_key: &str,
    document: &Wfc2dSnapshot,
    config: &Wfc2dConfig,
    transient: &Wfc2dTransient,
    tool_run: Option<semio_plugin::OriginalToolRunView<'_>>,
    revision: Option<[u8;32]>,
    view: &semio_plugin::ViewModel,
) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
    render_body_selected(body_key, document, config, transient, tool_run, revision, view, &[])
}

/// 🖼️ [`render_body`] with the canvas selection the `wfc-graph` window highlights.
#[allow(clippy::too_many_arguments)]
pub fn render_body_selected(
    body_key: &str,
    document: &Wfc2dSnapshot,
    config: &Wfc2dConfig,
    transient: &Wfc2dTransient,
    tool_run: Option<semio_plugin::OriginalToolRunView<'_>>,
    revision: Option<[u8;32]>,
    view: &semio_plugin::ViewModel,
    selected: &[String],
) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
    let fill = preview::live_fill_payload(tool_run.filter(|run| revision.is_some_and(|revision| run.identity.base_revision == revision)));
    render_body_with_selection(body_key, document, config, transient, fill, revision, view, selected)
}

pub fn render_body_with_payload(body_key:&str,document:&Wfc2dSnapshot,config:&Wfc2dConfig,transient:&Wfc2dTransient,fill:Option<crate::editor::wfc2d::modes::edit::tools::fill::Wfc2dFillTickPayload>,revision:Option<[u8;32]>,view:&semio_plugin::ViewModel)->semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree>{
    render_body_with_selection(body_key, document, config, transient, fill, revision, view, &[])
}

#[allow(clippy::too_many_arguments)]
fn render_body_with_selection(body_key:&str,document:&Wfc2dSnapshot,config:&Wfc2dConfig,transient:&Wfc2dTransient,fill:Option<crate::editor::wfc2d::modes::edit::tools::fill::Wfc2dFillTickPayload>,revision:Option<[u8;32]>,view:&semio_plugin::ViewModel,selected:&[String])->semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree>{
    let locale = view.locale;
    let empty = Wfc2dTransient::default();
    let transient = if crate::editor::wfc2d::transient::source_matches(&transient.source_revision, revision.as_ref()) { transient } else { &empty };
    match body_key {
        artifact_panel::WFC_2D_BODY_ARTIFACT => artifact_panel::render(document, view).map(semio_plugin::built_to_component_tree),
        graph::WFC_GRAPH_BODY => {
            let camera = graph::GraphCamera::default();
            let overlay = wfc2d_graph_overlay(document, &collapse_view(document, transient, fill.as_ref()), selected, locale);
            graph::render(&Wfc2dGraphView(document), camera, WFC_2D_SLOT_DOMAIN, &overlay, locale).map(semio_plugin::built_to_component_tree)
        }
        inspection_panel::WFC_2D_BODY_INSPECTION => inspection_panel::render(document, &collapse_view(document, transient, fill.as_ref()), fill.as_ref(), transient.contradiction, selected, view).map(semio_plugin::built_to_component_tree),
        preview::WFC_2D_PREVIEW_BODY => preview::render_with_payload(document, transient, fill.as_ref(), selected, config.camera_x, config.camera_y, config.camera_zoom, locale).map(semio_plugin::built_to_component_tree),
        _ => semio_plugin::built_text_to_component_tree(Label::data(wfc2d_unknown_body(body_key, locale))),
    }
}

/// 📏️ The most bytes the wire of one command may take: an opened file with its name, a part of a finished solve with its head up to what the route admits; everything else keeps the runtime's bound.
pub fn wfc2d_command_wire_maximum(command: &Wfc2dEditorCommand) -> usize {
    match command {
        Wfc2dEditorCommand::ImportMediaFile { .. } => semio_s_plugin_wfc_engine::file_command_wire_bytes(media::WFC_2D_FILE_BYTES as usize),
        Wfc2dEditorCommand::CommitFill { .. } => WFC_2D_RETAINED_RAW_BYTES,
        _ => semio_plugin::RUNTIME_COMMAND_WIRE_MAXIMUM,
    }
}

impl ArtifactEditor for Wfc2dEditor {
    fn mounted_job_close_demands(_instance_id: u32, _body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        Ok(semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<u32>(), depth: 1, ..Default::default() })
    }

    fn mounted_job_close_step(instance_id: u32, cx: &mut semio_framework_job::StepContext<'_>, grant: semio_framework_value::RetainedCloneGrant) -> Result<semio_plugin::PluginLifecycleStep, semio_plugin::PluginLifecycleFailure> {
        let bytes = std::mem::size_of::<u32>();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < bytes || grant.maximum_depth == 0 || cx.should_yield() {
            return Ok(semio_plugin::PluginLifecycleStep::Progress(Default::default()));
        }
        let progress = semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() };
        cx.consume_retained(progress)?;
        cx.consume_fuel(1);
        fill::Wfc2dSolveSession::release(instance_id);
        Ok(semio_plugin::PluginLifecycleStep::Complete(progress))
    }

    fn mounted_jobs_terminal_is_empty(instance_id: u32) -> bool {
        !fill::Wfc2dSolveSession::holds(instance_id)
    }

    /// 📢️ The localized notices of this editor's user-reachable refusals (design §20.12).
    fn fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
        use semio_ui_locale::LocalizedLabel;
        static NOTICES: std::sync::LazyLock<Vec<(&str, LocalizedLabel)>> = std::sync::LazyLock::new(|| {
            let mut notices = vec![
            ("wfc2d.tile.unknown-tile", LocalizedLabel::native("This tile does not exist.", "Diese Kachel existiert nicht.")),
            ("wfc2d.tile.unknown-pin", LocalizedLabel::native("This pin does not exist.", "Diese Anheftung existiert nicht.")),
            ("wfc2d.slot.unknown-slot", LocalizedLabel::native("This slot does not exist.", "Dieser Slot existiert nicht.")),
            ("wfc2d.rule.unknown-rule", LocalizedLabel::native("This rule does not exist.", "Diese Regel existiert nicht.")),
            ("wfc2d.edge.unknown-edge", LocalizedLabel::native("This edge does not exist.", "Diese Kante existiert nicht.")),
            ("wfc2d.id.taken", LocalizedLabel::native("This id is already in use.", "Diese Id ist bereits vergeben.")),
            ("wfc2d.example.unknown", LocalizedLabel::native("This example does not exist.", "Dieses Beispiel existiert nicht.")),
            ("wfc2d.retained.route", LocalizedLabel::native("This action cannot run at this point. Try it again.", "Diese Aktion kann an dieser Stelle nicht laufen. Erneut versuchen.")),
            ("wfc2d.solve.closing", LocalizedLabel::native("The cancelled solve is still closing. Try again in a moment.", "Der abgebrochene Lösevorgang wird noch beendet. Gleich erneut versuchen.")),
            ("wfc2d.solver.invalid", LocalizedLabel::native("These solver settings are not valid.", "Diese Solver-Einstellungen sind ungültig.")),
            ("wfc2d.retained.extent", LocalizedLabel::native("This action is not available for this document.", "Diese Aktion ist für dieses Dokument nicht verfügbar.")),
            ("wfc2d.media.invalid", LocalizedLabel::native("The tile look needs a shape (square, diamond, triangle, bitmap) and a colour like #rrggbb.", "Das Kachelaussehen braucht eine Form (Quadrat, Raute, Dreieck, Bitmap) und eine Farbe wie #rrggbb.")),
            ("wfc2d.node-graph.row", LocalizedLabel::native("The graph edit could not be applied.", "Die Graphbearbeitung konnte nicht angewendet werden.")),
            ("wfc2d.action.unknown", LocalizedLabel::native("This action is not known to the 2D editor.", "Diese Aktion kennt der 2D-Editor nicht.")),
            ("wfc2d.fill.args", LocalizedLabel::native("The fill result is missing.", "Das Füllergebnis fehlt.")),
            ("wfc2d.fill.payload", LocalizedLabel::native("The fill result could not be read.", "Das Füllergebnis konnte nicht gelesen werden.")),
            ("wfc2d.selection.no-slot", LocalizedLabel::native("Select at least one slot first.", "Zuerst mindestens einen Slot auswählen.")),
            ("wfc2d.pin.tile-excluded", LocalizedLabel::native("Restrictions of {count} selected slot(s) exclude this tile. Change or lift them first.", "Einschränkungen von {count} gewählten Slot(s) schließen diese Kachel aus. Zuerst ändern oder aufheben.")),
            ("wfc2d.restrict.no-tile", LocalizedLabel::native("Keep at least one tile.", "Mindestens eine Kachel behalten.")),
            ("wfc2d.keep.nothing-shown", LocalizedLabel::native("Nothing left to keep. Solve first.", "Nichts zu übernehmen. Zuerst lösen.")),
            ("wfc2d.keep.stale", LocalizedLabel::native("The document changed after this solve. Solve again, then keep the result.", "Das Dokument wurde nach dieser Lösung geändert. Erneut lösen und das Ergebnis dann übernehmen.")),
            ];
            notices.extend(crate::standards::v1::subsets::any::io::exchange::REFUSALS.iter().map(|(code, en, de)| (*code, LocalizedLabel::native(*en, *de))));
            notices.extend(fill::WFC_2D_REFUSALS.iter().map(|refusal| (refusal.notice, refusal.label())));
            notices
        });
        &*NOTICES
    }

    type Snapshot = Wfc2dSnapshot;
    type Mutation = Wfc2dMutation;
    type Config = Wfc2dConfig;
    type ConfigMutation = Wfc2dConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = Wfc2dTransient;
    type TransientMutation = Wfc2dTransientMutation;
    type Command = Wfc2dEditorCommand;

    fn document_store_owners_source_demands() -> Result<semio_plugin::__value::RetirementDemand, semio_plugin::__value::ValueError> {
        semio_plugin::cold_replay_document_store_owners_source_demands::<Self::Snapshot, Self::Mutation>()
    }

    fn build_document_store_owners(
        grant: semio_plugin::__value::retained_clone::RetainedCloneGrant,
    ) -> Option<Result<
        (store::os_store::document_store_owners::DocumentStoreOwners<Self::Snapshot, Self::Mutation>, semio_plugin::__value::retained_clone::RetainedCloneProgress),
        store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Snapshot, Self::Mutation>,
    >> {
        Some(semio_plugin::cold_replay_document_store_owners::<Self::Snapshot, Self::Mutation>(grant).map(|(mut owners, progress)| {
            owners.operation_wire = owners.operation_wire.with_original_target(|operation| Some(operation)).with_original_receiving();
            (owners, progress)
        }))
    }

    const DIALECT: Dialect = WFC_2D_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = WFC_2D_DOCUMENT_SCHEMA;

    /// 👥️🫧️ The close ladder retires the presence and transient ROOTS through installed factories and
    /// refuses to teardown without them; this editor carries no presence at all, so the `No*` factories
    /// are its exact terminal.
    fn build_presence_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin::no_presence_local_root_retirement_factory())
    }

    fn build_presence_peer_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin::no_presence_peer_retirement_factory())
    }

    /// 🗃️ The bounded retirement catalog every store lane is released THROUGH: a store built without
    /// owners answers `artifact store has no owner-supplied bounded disposer` the moment the close
    /// ladder reaches it, so the owners and the disposer below are one declaration in two halves.



    /// ♻️ The instance close ladder walks one owned store lane per stage and faults the whole close
    /// with `interactive-job.close-owned-disposer-missing` the moment a lane answers `None`, so an
    /// editor must declare how EVERY store it types is released, not only the ones it edits.
    fn build_document_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ArtifactStore<Self::Snapshot, Self::Mutation>>>> {
        Some(semio_plugin::bounded_document_store_disposer::<Self::Snapshot, Self::Mutation>())
    }

    fn build_config_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ConfigStore<Self::Config, Self::ConfigMutation>>>> {
        Some(semio_plugin::bounded_config_store_disposer::<Self::Config, Self::ConfigMutation>())
    }

    fn build_draft_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::DraftStore<Self::Draft, Self::DraftMutation>>>> {
        Some(semio_plugin::no_draft_store_disposer())
    }

    fn build_presence_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::PresenceStore<Self::Presence, Self::PresenceMutation>>>> {
        Some(semio_plugin::no_presence_store_disposer())
    }

    /// 🫧️ `Wfc2dTransient` carries the solved assignment, so its lane needs the BOUNDED disposer that
    /// retires a real root, not the `NoTransient` shim.
    fn build_transient_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::TransientStore<Self::Transient, Self::TransientMutation>>>> {
        Some(semio_plugin::bounded_transient_store_disposer::<Self::Transient, Self::TransientMutation>())
    }

    /// 📬️ The document lane's one-item retained preparation. Without one, EVERY route declaring
    /// `ArtifactToolPublicationLane::Artifact` is registered with an unsupported publication contract
    /// and stays dispatch-dead however it is classified.
    fn build_artifact_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Snapshot, Self::Mutation>>> {
        Some(store::cold_mutation_apply_preparation_factory::<Self::Snapshot, Self::Mutation>())
    }

    /// 📬️ The same, for the pane config the camera and armed-tile verbs publish into.
    fn build_config_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Config, Self::ConfigMutation>>> {
        Some(store::snapshot_clone_preparation::config_apply_preparation_factory::<Self::Config, Self::ConfigMutation>())
    }

    /// 🫧️ The transient lane's own preparation and root retirement — `solve` declares
    /// `ArtifactToolPublicationLane::Transient`, and the lane is refused as unsupported unless BOTH
    /// exist.
    fn build_transient_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::ArtifactEphemeralOneItemPreparationFactory<Self::Transient, Self::TransientMutation>>> {
        Some(semio_plugin::bounded_transient_preparation_factory::<Self::Transient, Self::TransientMutation>())
    }

    fn build_transient_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Transient>>> {
        Some(semio_plugin::bounded_transient_root_retirement_factory::<Self::Transient>())
    }

    fn build_tool_run_job(request: ToolRunJobRequest<'_, EditorApp<Self>>) -> Result<Option<ToolRunJob>, Fault> {
        fill::build_tool_run_job(request)
    }

    fn reference_birth()->Option<fn()->Result<Wfc2dSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(crate::examples::two_room_corridor::document())
    })}

    fn command_id(command: &Self::Command) -> &'static str {
        wfc2d_command_id(command)
    }

    /// 🕹️ The `slot` domain's addressable ids — the framework validates every selection write against
    /// this, so a node the canvas picks is only ever selectable while the document still declares it.
    /// Flat: adjacency is a peer relation, never a parent one.
    fn interaction_topology(doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>) -> Result<protocol::InteractionTopology, semio_framework_value::ValueError> {
 Ok((||{
        artifact_panel::interaction_topology(doc.snapshot)
})())
}

    fn original_action_command_producer() -> Option<&'static dyn semio_plugin::ArtifactOriginalCommandProducerFactory<Wfc2dEditorCommand>> {
        Some(&semio_plugin::OriginalActionCommandBridge(<Self as ArtifactEditor>::command_from_action, wfc2d_command_wire_maximum))
    }

    fn import_maximum_bytes(action: &str) -> usize {
        if action == "importMediaFile" { media::WFC_2D_FILE_BYTES as usize } else { semio_framework::kernel::IMPORT_STAGING_MAXIMUM_BYTES }
    }

    /// 🌉️ The args bridge every UI dispatch crosses — typed against `semio_framework_value::DslValue`, never
    /// `serde_json::Value`: without this override the trait's own default answers
    /// `app.command.unsupported` and every button in every pane is inert.
    fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
        let args = args.as_ref();
        Ok(match action {
            "change-seed" => Wfc2dEditorCommand::ChangeSeed { seed: arg_u64(args, "seed", 0) },
            "change-solver" => Wfc2dEditorCommand::ChangeSolver { heuristic: arg_string(args, "heuristic"), max_backtracks: arg_optional_string(args, "maxBacktracks").and_then(|v| v.parse().ok()), restart: arg_string(args, "restart"), restart_base: arg_optional_string(args, "restartBase").and_then(|v| v.parse().ok()), restart_factor: arg_optional_string(args, "restartFactor").and_then(|v| v.parse().ok()), max_attempts: arg_u64(args, "maxAttempts", 1) },
            "create-slot" => Wfc2dEditorCommand::CreateSlot {
                id: arg_string(args, "id"),
                x: arg_f64(args, "x", 0.0),
                y: arg_f64(args, "y", 0.0),
                width: arg_f64(args, "width", 1.0),
                height: arg_f64(args, "height", 1.0),
            },
            "delete-slot" => Wfc2dEditorCommand::DeleteSlot { id: arg_string(args, "id") },
            "move-slot" => Wfc2dEditorCommand::MoveSlot { id: arg_string(args, "id"), x: arg_f64(args, "x", 0.0), y: arg_f64(args, "y", 0.0) },
            "resize-slot" => Wfc2dEditorCommand::ResizeSlot { id: arg_string(args, "id"), width: arg_f64(args, "width", 1.0), height: arg_f64(args, "height", 1.0) },
            "connect-slots" => Wfc2dEditorCommand::ConnectSlots {
                id: arg_string(args, "id"),
                from_slot_id: arg_string(args, "fromSlotId"),
                to_slot_id: arg_string(args, "toSlotId"),
                relation: arg_string(args, "relation"),
            },
            "disconnect-slots" => Wfc2dEditorCommand::DisconnectSlots { id: arg_string(args, "id") },
            "pin-slot" => Wfc2dEditorCommand::PinSlot { id: arg_string(args, "id"), tile_id: arg_string(args, "tileId") },
            "unpin-slot" => Wfc2dEditorCommand::UnpinSlot { id: arg_string(args, "id") },
            "create-tile" => Wfc2dEditorCommand::CreateTile { id: arg_string(args, "id"), label: arg_optional_string(args, "label"), weight: arg_f64(args, "weight", 1.0), shape: arg_string(args, "shape"), color: arg_string(args, "color") },
            "delete-tile" => Wfc2dEditorCommand::DeleteTile { id: arg_string(args, "id") },
            "change-tile-weight" => Wfc2dEditorCommand::ChangeTileWeight { tile_id: arg_string(args, "tileId"), weight: arg_f64(args, "weight", 1.0) },
            "change-tile-label" => Wfc2dEditorCommand::ChangeTileLabel { tile_id: arg_string(args, "tileId"), label: arg_optional_string(args, "label") },
            "change-tile-media" => Wfc2dEditorCommand::ChangeTileMedia { tile_id: arg_string(args, "tileId"), shape: arg_string(args, "shape"), color: arg_string(args, "color") },
            "create-rule" => Wfc2dEditorCommand::CreateRule {
                id: arg_string(args, "id"),
                tile_a_id: arg_string(args, "tileAId"),
                tile_b_id: arg_string(args, "tileBId"),
                relation: arg_optional_string(args, "relation"),
                allowed: arg_bool(args, "allowed", true),
            },
            "change-rule" => Wfc2dEditorCommand::ChangeRule {
                id: arg_string(args, "id"),
                tile_a_id: arg_string(args, "tileAId"),
                tile_b_id: arg_string(args, "tileBId"),
                relation: arg_optional_string(args, "relation"),
                allowed: arg_bool(args, "allowed", true),
            },
            "delete-rule" => Wfc2dEditorCommand::DeleteRule { id: arg_string(args, "id") },
            "change-edge-relation" => Wfc2dEditorCommand::ChangeEdgeRelation { id: arg_string(args, "id"), relation: arg_string(args, "relation") },
            "change-camera" => Wfc2dEditorCommand::ChangeCamera { x: arg_f64(args, "x", 0.0), y: arg_f64(args, "y", 0.0), zoom: arg_f64(args, "zoom", 1.0) },
            "change-active-tile" => Wfc2dEditorCommand::ChangeActiveTile { tile_id: arg_string(args, "tileId") },
            "solve" => Wfc2dEditorCommand::Solve,
            "pin-slots" => Wfc2dEditorCommand::PinSlots { ids: arg_list(args, "ids"), tile_id: arg_string(args, "tileId") },
            "restrict-slots" => Wfc2dEditorCommand::RestrictSlots { ids: arg_list(args, "ids"), tile_ids: arg_list(args, "tileIds") },
            "release-slots" => Wfc2dEditorCommand::ReleaseSlots { ids: arg_list(args, "ids") },
            "keep-preview" => Wfc2dEditorCommand::KeepPreview { ids: arg_list(args, "ids") },
            "collapse-selected-slots" => Wfc2dEditorCommand::CollapseSelectedSlots { ids: arg_list(args, "ids") },
            "canvasPointerDown" => Wfc2dEditorCommand::CanvasPointerDown {},
            "canvasPointerMove" => Wfc2dEditorCommand::CanvasPointerMove {},
            "canvasPointerUp" => {
                let (drag_x, drag_y) = wfc2d_drag(args);
                Wfc2dEditorCommand::CanvasPointerUp {
                    x: arg_f64(args, "worldX", 0.0),
                    y: arg_f64(args, "worldY", 0.0),
                    drag_x,
                    drag_y,
                    merge: wfc2d_merge(arg_bool(args, "shift", false), arg_bool(args, "ctrl", false) || arg_bool(args, "meta", false)).wire_label().into(),
                    cancelled: arg_bool(args, "cancelled", false),
                }
            }
            "setCamera" => {
                let camera = arg(args, "camera");
                Wfc2dEditorCommand::SyncCamera { surface_id: arg_string(args, "surfaceId"), x: arg_f64(camera, "x", 0.0), y: arg_f64(camera, "y", 0.0), zoom: arg_f64(camera, "zoom", 1.0) }
            }
            "select-neighbours" => Wfc2dEditorCommand::SelectNeighbours { ids: arg_list(args, "ids") },
            "select-connected" => Wfc2dEditorCommand::SelectConnected { ids: arg_list(args, "ids") },
            fill::COMMIT_FILL_ACTION_ID => {
                let payload_json = {
                    let camel = arg_string(args, "payloadJson");
                    if !camel.is_empty() {
                        camel
                    } else {
                        let snake = arg_string(args, "payload_json");
                        if !snake.is_empty() {
                            snake
                        } else {
                            arg_string(args, "value")
                        }
                    }
                };
                if payload_json.is_empty() {
                    return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc2d.fill.args"), "the fill commit carries no payload"));
                }
                Wfc2dEditorCommand::CommitFill { payload_json }
            },
            WFC_2D_NODE_GRAPH_EDIT => Wfc2dEditorCommand::NodeGraphEdit { operations_json: arg_string(args, "operations") },
            WFC_2D_SET_ACTIVE_EXAMPLE => Wfc2dEditorCommand::SetActiveExample { example_id: arg_string(args, "exampleId") },
            "exportMedia" => Wfc2dEditorCommand::ExportMedia { format: arg_string(args, "format") },
            "loadMediaRequest" => Wfc2dEditorCommand::LoadMediaRequest {},
            "importMediaFile" => Wfc2dEditorCommand::ImportMediaFile { name: arg_string(args, "name"), payload: arg_string(args, "payload") },
            other => return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc2d.action.unknown"), format!("the wfc2d editor has no action {other}"))),
        })
    }

    fn register_tool_job_factories(registry: &mut ArtifactToolFactoryRegistry<'_, EditorApp<Self>>) -> Result<(), Fault> {
        let controller = registry.controller_id().to_string();
        registry.register(Wfc2dRetainedCommandJobFactory::new(&controller))
    }

    fn build_tool_job(request: &mut Option<ArtifactOwnedToolJobRequest<EditorApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction:&mut semio_plugin::__job::OriginalConstructionAdmission,cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
        if !WFC_2D_RETAINED_TOOL_IDS.contains(&original.tool_id.as_str()) {
            return Ok(false);
        }
        let tool_id = wfc2d_command_id(&original.command);
        if tool_id != original.tool_id {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "WFC 2D command does not match its exact registered tool").into());
        }
        if wfc2d_retained_extent(&original.command, &original.snapshot).is_none() {
            return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc2d.retained.extent"), "wfc2d.retained.extent").into());
        }
        semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, wfc2d_command_id, WFC_2D_RETAINED_RAW_BYTES, WFC_2D_RETAINED_WORK_ITEMS, false, |request| Wfc2dCommandWork::new(tool_id))
    }

    semio_plugin::bounded_first_step_tool_proofs! {
        owner: EditorApp<Wfc2dEditor>,
        owner_file: "✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.wfc.wfc2d@1/*#editor",
        artifact_schema: "s.wfc.wfc2d",
        factory: "Wfc2dRetainedCommandJobFactory",
        factory_type: Wfc2dRetainedCommandJobFactory,
        contract: ToolExecutionContract::bounded_first_step(WFC_2D_RETAINED_RAW_BYTES, WFC_2D_RETAINED_WORK_ITEMS, 1, WFC_2D_RETAINED_OUTPUT_BYTES, 7_500),
        tools: [
            "change-seed", "create-slot", "delete-slot", "move-slot", "resize-slot", "connect-slots", "disconnect-slots", "pin-slot", "unpin-slot",
            "pin-slots", "restrict-slots", "release-slots", "keep-preview", "collapse-selected-slots", "canvasPointerDown", "canvasPointerMove", "canvasPointerUp", "setCamera", "select-neighbours", "select-connected",
            "change-solver", "create-tile", "delete-tile", "change-tile-weight", "change-tile-label", "change-tile-media", "create-rule", "change-rule", "delete-rule", "change-edge-relation",
            "change-camera", "change-active-tile", "solve", "commit-fill", "setActiveExample", "nodeGraphEdit",
            "exportMedia", "loadMediaRequest", "importMediaFile"
        ]
    }

    fn handle(
        command: &Self::Command,
        doc: &ArtifactView<'_, Self::Snapshot>,
        cfg: &ConfigView<'_, Self::Config>,
        interaction: &semio_plugin::app::InteractionView<'_>,
        view_state: Option<&semio_plugin::ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &EngineHandles,
    ) -> Result<Emit<Self::Mutation, Self::ConfigMutation>, Fault> {
        dispatch_selected(command, doc.snapshot, cfg.snapshot, doc.operation_optional().map(|operation| operation.authoring_seed.as_str()).unwrap_or_default(), &artifact_panel::editor_ids(&interaction.selection(WFC_2D_SLOT_DOMAIN).ids), &Default::default(), wfc2d_run_window(view_state), view_state.map(|view| view.locale))
    }

    /// 🫧️ The bare `render` is the trait's transient-LESS entry point: its signature carries no
    /// transient lane at all, so this path can only paint what the DOCUMENT says (authored pins).
    /// Every host request goes through `render_with_request_context` below, which does carry the
    /// lane; this exists for callers that have no request context to offer.
    fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        render_body(body_key, doc.snapshot, cfg.snapshot, &Wfc2dTransient::default(), None, None, view_state)
    }

    /// 🫧️ The HOST-FACING render: the framework hands the app-local transient store in here, so this
    /// is where the solved assignment actually reaches `wfc-2d-preview`. Delegates to the free
    /// `render_with_transient` below so a test can drive the same code without an `InteractionView`
    /// (whose fields are `pub(crate)` in the framework crate and cannot be built from here).
    fn render_with_request_context(
        _owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, Self::Snapshot>,
        cfg: &ConfigView<'_, Self::Config>,
        view_state: &semio_plugin::ViewModel,
        transient: &semio_plugin::TransientView<'_, Self::Transient>,
        interaction: &semio_plugin::app::InteractionView<'_>,
        cx:&mut semio_plugin::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree> {
        let rendered:semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree>=(||{
        render_with_selection(body_key, doc, cfg, transient, view_state, &artifact_panel::editor_ids(&interaction.selection(WFC_2D_SLOT_DOMAIN).ids))

        })();
        rendered.map(Some).map_err(Into::into)
        }
}

/// 🫧️ The exact projection `render_with_request_context` performs, minus the two arguments a test
/// cannot construct. `transient.snapshot` IS the app-local `Wfc2dTransient` the solve job publishes
/// into, so the preview window paints the LAST SOLVE here and authored pins only where the solve has
/// not reached yet.
pub fn render_with_transient(
    body_key: &str,
    doc: &ArtifactView<'_, Wfc2dSnapshot>,
    cfg: &ConfigView<'_, Wfc2dConfig>,
    transient: &semio_plugin::TransientView<'_, Wfc2dTransient>,
    view: &semio_plugin::ViewModel,
) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
    render_with_selection(body_key, doc, cfg, transient, view, &[])
}

/// 🫧️ [`render_with_transient`] with the canvas selection the graph window highlights.
pub fn render_with_selection(
    body_key: &str,
    doc: &ArtifactView<'_, Wfc2dSnapshot>,
    cfg: &ConfigView<'_, Wfc2dConfig>,
    transient: &semio_plugin::TransientView<'_, Wfc2dTransient>,
    view: &semio_plugin::ViewModel,
    selected: &[String],
) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
    render_body_selected(body_key, doc.snapshot, cfg.snapshot, transient.snapshot, doc.original_tool_run(), doc.render_operation_ref().map(|operation| operation.canonical_base_revision), view, selected)
}
//#endregion 🔖️Editor

#[cfg(test)]
mod declared_action_law {
    /// 🚧️ No declared action of this editor leads nowhere.
    #[semio_framework_async_macros::async_test]
    async fn every_declared_action_has_a_handler() {
        semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::EditorApp<super::Wfc2dEditor>>(crate::editor::wfc2d::create_wfc2d_editor).await;
    }
}

#[cfg(test)]
mod undo_merge_law {
    use super::Wfc2dEditorCommand;

    async fn manifest() -> semio_plugin::App {
        semio_plugin::App { definition: crate::editor::wfc2d::create_wfc2d_editor(), examples: Vec::new() }
    }

    /// ⚖️ A lifts a restriction and takes that back while B pins `slot`: the freed one, or one elsewhere.
    async fn replicas_converge(channel: &str, slot: &str) {
        let pair = semio_plugin::artifact_app_laws::UndoMergePair {
            setup: vec![Wfc2dEditorCommand::RestrictSlots { ids: vec!["room-a".into()], tile_ids: vec!["corridor".into()] }],
            first: Wfc2dEditorCommand::ReleaseSlots { ids: vec!["room-a".into()] },
            second: Wfc2dEditorCommand::PinSlot { id: slot.into(), tile_id: "room".into() },
        };
        semio_plugin::artifact_app_laws::assert_undo_keeps_replicas_converged::<semio_plugin::EditorApp<super::Wfc2dEditor>, _, _, _>(
            channel,
            manifest,
            &pair,
            |app| app.snapshot().expect("snapshot"),
            semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT,
            &mut semio_plugin::artifact_app_laws::fixture_identity(),
        )
        .await;
    }

    #[semio_framework_async_macros::async_test]
    async fn an_undone_release_beside_a_pin_of_the_freed_slot_converges() {
        replicas_converge("mem://wfc2d-undo-merge-dependent", "room-a").await;
    }

    #[semio_framework_async_macros::async_test]
    async fn an_undone_release_beside_a_pin_elsewhere_converges() {
        replicas_converge("mem://wfc2d-undo-merge-independent", "room-b").await;
    }
}
