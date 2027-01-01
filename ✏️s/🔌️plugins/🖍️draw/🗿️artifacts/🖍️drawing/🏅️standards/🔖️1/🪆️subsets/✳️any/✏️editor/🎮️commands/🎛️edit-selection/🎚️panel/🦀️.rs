//! 🎚️ The selection through the transform panel and the keyboard: typed geometry, alignment against the artboard or a
//! key object, exact spacing, stepping and group depth, finding layers, panel settings and repeating the last transform.
//! The key object is the first selected layer.
use super::{orient, EditSelection};
use semio_plugin::{Emit, Fault, NoConfigMutation};
use semio_s_artifact_draw_drawing_editor_interaction::panels::layers::FIND;
use semio_s_artifact_draw_drawing_editor_interaction::panels::properties::transform_section::{enclosing, last_transform, read, roots, union, Items, AGAIN};
use semio_s_artifact_draw_drawing_editor_tool::{interaction_select_effect, layer_chain, option_selection_effect, DrawingSession};
use semio_s_artifact_draw_drawing_geometry::arrangement::{arrange_within, space};
use semio_s_artifact_draw_drawing_geometry::pick_depth::step;
use semio_s_artifact_draw_drawing_geometry::handles::gradient::DrawingPaintSlot;
use semio_s_artifact_draw_drawing_geometry::transform_panel::{evaluate, option_ids, panel_matrix, panel_options, reference_point, PanelOptions};
use semio_s_artifact_draw_drawing_geometry::{inverse, multiply};
use semio_s_artifact_draw_drawing_model::affine::{drawing_matrix_to_transform, drawing_transform_to_matrix};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::{find_drawing_layer, layer_base, DrawingLayerNode, DrawingTransform};
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use std::collections::BTreeMap;

pub const FIELDS: [(&str, &str); 6] = [("setX", "x"), ("setY", "y"), ("setWidth", "width"), ("setHeight", "height"), ("setRotation", "rotation"), ("setSkew", "skew")];
const SPACINGS: [&str; 2] = ["spaceHorizontal", "spaceVertical"];
const IDENTITY: [f64; 6] = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

/// 📐️ Whether `operation` reads the bounds of the selection, so every text it reaches must be measured first.
pub fn measures(operation: &str) -> bool {
    FIELDS.iter().any(|(name, _)| *name == operation) || SPACINGS.contains(&operation) || operation.ends_with("ToArtboard") || operation.ends_with("ToKey")
}

/// 🧩️ Whether `operation` is one of this module's.
pub fn handles(operation: &str) -> bool {
    measures(operation) || matches!(operation, "duplicateAgain" | "option" | "find" | "searchLayers" | "renameLayer" | "moveIntoGroup" | "moveOutOfGroup" | "enterGroup" | "leaveGroup")
}

fn update(layer: &DrawingLayerNode, transform: DrawingTransform) -> DrawingMutation {
    semio_s_artifact_draw_drawing_transform::update_layer_transform::mutation::update_layer_transform(layer_base(layer).id.clone(), transform)
}

fn moved(items: &Items<'_>, matrices: impl IntoIterator<Item = [f64; 6]>) -> Result<Vec<DrawingMutation>, Fault> {
    let mut mutations = Vec::new();
    for ((layer, parent, _), world) in items.iter().zip(matrices) {
        let base = layer_base(layer);
        let transform = orient::reorient(&base.transform, *parent, world).ok_or_else(|| Fault::from("drawing.transform.cannot-transform-through-a-singular-or-nonfinite-transform"))?;
        if transform != base.transform { mutations.push(update(layer, transform)); }
    }
    Ok(mutations)
}

/// ↗️ Sets the shear of one layer while `point` stays, answering the new transform and the world motion.
fn skewed(local: &DrawingTransform, parent: [f64; 6], point: [f64; 2], degrees: f64) -> Option<(DrawingTransform, [f64; 6])> {
    if degrees.abs() >= 89.9 { return None; }
    let old = inverse(multiply(parent, drawing_transform_to_matrix(local)))?;
    let mut next = local.clone();
    next.shear = local.scale_y * degrees.to_radians().tan();
    let held = [old[0] * point[0] + old[2] * point[1] + old[4], old[1] * point[0] + old[3] * point[1] + old[5]];
    let new = multiply(parent, drawing_transform_to_matrix(&next));
    let off = [point[0] - (new[0] * held[0] + new[2] * held[1] + new[4]), point[1] - (new[1] * held[0] + new[3] * held[1] + new[5])];
    let back = inverse([parent[0], parent[1], parent[2], parent[3], 0.0, 0.0])?;
    next.x += back[0] * off[0] + back[2] * off[1];
    next.y += back[1] * off[0] + back[3] * off[1];
    let world = multiply(multiply(parent, drawing_transform_to_matrix(&next)), old);
    world.iter().all(|value| value.is_finite()).then_some((next, world))
}

/// 🎚️ The mutations one typed panel field asks for, and the world matrix they apply.
pub fn plan_field(document: &DrawingSnapshot, ids: &[String], field: &str, source: &str, options: &PanelOptions, texts: &BTreeMap<String, [f64; 4]>) -> Result<(Vec<DrawingMutation>, Option<[f64; 6]>), Fault> {
    let items = roots(document, ids, texts)?;
    let present = read(&items, options.reference).get(field);
    let angle = matches!(field, "rotation" | "skew");
    let value = evaluate(source, present, (!angle).then_some(options.unit)).ok_or_else(|| Fault::from("drawing.input.expression"))?;
    let shown = if angle { 1.0 } else { semio_s_artifact_draw_drawing_geometry::transform_panel::unit_factor(options.unit).unwrap_or(1.0) };
    if (value - present).abs() <= 0.0005 * shown { return Ok((Vec::new(), None)); }
    if let (true, [(layer, parent, bounds)]) = (field == "skew", items.as_slice()) {
        let (transform, world) = skewed(&layer_base(layer).transform, *parent, reference_point(*bounds, options.reference), value).ok_or_else(|| Fault::from("drawing.transform.cannot-skew-through-a-singular-transform"))?;
        return Ok((vec![update(layer, transform)], Some(world)));
    }
    let amount = if angle { value - present } else { value };
    let world = panel_matrix(field, union(&items), options.reference, options.lock, amount).ok_or_else(|| Fault::from("drawing.transform.that-value-would-collapse-the-selection"))?;
    Ok((moved(&items, std::iter::repeat(world))?, Some(world)))
}

fn translations(deltas: Vec<[f64; 2]>) -> impl Iterator<Item = [f64; 6]> { deltas.into_iter().map(|[x, y]| [1.0, 0.0, 0.0, 1.0, x, y]) }

/// 🎯️ Alignment against the artboard (`…ToArtboard`) or the first selected layer (`…ToKey`).
pub fn plan_aligned(document: &DrawingSnapshot, ids: &[String], operation: &str, texts: &BTreeMap<String, [f64; 4]>) -> Result<Vec<DrawingMutation>, Fault> {
    let items = roots(document, ids, texts)?;
    let bounds = items.iter().map(|(_, _, bounds)| *bounds).collect::<Vec<_>>();
    let (base, target) = if let Some(base) = operation.strip_suffix("ToArtboard") {
        let board = semio_s_artifact_draw_drawing_geometry::resolve_drawing_artboard_measured(document, texts).ok_or_else(|| Fault::from("drawing.artboard.missing"))?;
        (base, [0.0, 0.0, board.width, board.height])
    } else {
        let base = operation.strip_suffix("ToKey").filter(|base| base.starts_with("align")).ok_or_else(|| Fault::from("drawing.operation.unknown-alignment"))?;
        let key = ids.first().and_then(|key| items.iter().find(|(layer, _, _)| layer_base(layer).id.eq_str(key))).ok_or_else(|| Fault::from("drawing.selection.key-first"))?;
        if items.len() < 2 { return Err(Fault::from("drawing.selection.key-and-more")); }
        (base, key.2)
    };
    let deltas = arrange_within(&bounds, target, base).ok_or_else(|| Fault::from("drawing.selection.select-enough-layers-with-finite-bounds"))?;
    moved(&items, translations(deltas))
}

/// ↔️ Exactly `source` between neighbours, the key layer staying where it is.
pub fn plan_spaced(document: &DrawingSnapshot, ids: &[String], operation: &str, source: &str, options: &PanelOptions, texts: &BTreeMap<String, [f64; 4]>) -> Result<Vec<DrawingMutation>, Fault> {
    let items = roots(document, ids, texts)?;
    let bounds = items.iter().map(|(_, _, bounds)| *bounds).collect::<Vec<_>>();
    let gap = evaluate(source, 0.0, Some(options.unit)).ok_or_else(|| Fault::from("drawing.input.spacing"))?;
    let anchor = ids.first().and_then(|key| items.iter().position(|(layer, _, _)| layer_base(layer).id.eq_str(key))).unwrap_or(0);
    let deltas = space(&bounds, operation, gap, anchor).ok_or_else(|| Fault::from("drawing.selection.select-at-least-two-layers-to-space"))?;
    moved(&items, translations(deltas))
}

/// ⚙️ `settings` with `matrix` as the transform to repeat.
pub fn remembering(settings: &[String], matrix: [f64; 6]) -> Vec<String> {
    let mut next = settings.iter().filter(|id| !id.starts_with(AGAIN)).cloned().collect::<Vec<_>>();
    next.push(format!("{AGAIN}{}", matrix.map(|number| number.to_string()).join(",")));
    next
}

/// ⚙️ `settings` with the one setting `id` (`name:value`) replaced; an unknown or out of range one is refused.
pub fn choosing(settings: &[String], id: &str) -> Result<Vec<String>, Fault> {
    if DrawingPaintSlot::from_option_id(id).is_some() {
        let mut next = settings.iter().filter(|previous| DrawingPaintSlot::from_option_id(previous).is_none()).cloned().collect::<Vec<_>>();
        next.push(id.to_owned());
        return Ok(next);
    }
    let mut chosen = settings.iter().map(String::as_str).collect::<Vec<_>>();
    chosen.push(id);
    let options = option_ids(&panel_options(chosen.iter().copied()));
    if !options.iter().any(|known| known == id) { return Err(Fault::from("drawing.operation.unknown-panel-setting")); }
    let mut next = options.to_vec();
    next.extend(settings.iter().filter(|id| id.starts_with(AGAIN) || id.starts_with(FIND) || DrawingPaintSlot::from_option_id(id).is_some()).cloned());
    Ok(next)
}

/// 🔎️ `settings` with `query` as the layer search, none for a blank one.
pub fn searching(settings: &[String], query: &str) -> Vec<String> {
    let mut next = settings.iter().filter(|id| !id.starts_with(FIND)).cloned().collect::<Vec<_>>();
    if !query.trim().is_empty() { next.push(format!("{FIND}{query}")); }
    next
}

/// ✏️ The rename of the one layer `ids` to `name`, nothing when the name is unchanged; a locked layer is refused.
pub fn plan_renamed(document: &DrawingSnapshot, ids: &[String], name: &str) -> Result<Vec<DrawingMutation>, Fault> {
    let [id] = ids else { return Err(Fault::from("drawing.layer.rename-one")) };
    let layer = find_drawing_layer(document, id).ok_or_else(|| Fault::from("drawing.selection.layer-no-longer-exists"))?;
    if semio_s_artifact_draw_drawing_model::drawing_layer_is_locked(document, id) { return Err(Fault::from("drawing.layer.rename-locked")); }
    let name = name.trim();
    Ok(if layer_base(layer).name.eq_str(name) { Vec::new() } else { vec![semio_s_artifact_draw_drawing_metadata::rename_layer::mutation::rename_layer(layer_base(layer).id.clone(), name.to_string().into())] })
}

/// 🧭️ The world matrix of the groups around `id`.
pub fn parent_matrix(document: &DrawingSnapshot, id: &str) -> Result<[f64; 6], Fault> {
    let mut matrix = IDENTITY;
    let chain = layer_chain(document, id);
    for ancestor in chain.iter().take(chain.len().saturating_sub(1)) {
        let layer = find_drawing_layer(document, ancestor.as_str()).ok_or_else(|| Fault::from("drawing.selection.layer-no-longer-exists"))?;
        matrix = multiply(matrix, drawing_transform_to_matrix(&layer_base(layer).transform));
    }
    Ok(matrix)
}

/// 📋️ Copies the addressed layers in place and moves every copy by the world matrix `world`, as one edit; answers the
/// copies.
pub fn plan_repeated(document: &DrawingSnapshot, ids: &[String], world: [f64; 6], session: &mut DrawingSession, admission: &semio_plugin::AppOperationContext) -> Result<(Vec<DrawingMutation>, Vec<String>), Fault> {
    let copy_suffix = session.labels.copy_suffix.as_str();
    let mut mutations = session.with_identity_control(|control| super::plan_named(document, ids, "duplicate", admission, control, copy_suffix))?;
    let (mut copies, mut moves) = (Vec::new(), Vec::new());
    for mutation in &mutations {
        let DrawingMutation::DuplicateLayer(duplicate) = mutation else { continue };
        let Some(copy) = duplicate.identities.iter().find(|assignment| assignment.source == duplicate.layer_id) else { continue };
        let id = duplicate.layer_id.to_string_owner();
        let source = find_drawing_layer(document, id.as_str()).ok_or_else(|| Fault::from("drawing.selection.layer-no-longer-exists"))?;
        let parent = parent_matrix(document, &id)?;
        let placed = multiply(world, multiply(parent, drawing_transform_to_matrix(&layer_base(source).transform)));
        let transform = drawing_matrix_to_transform(multiply(inverse(parent).ok_or_else(|| Fault::from("drawing.transform.cannot-copy-through-a-singular-transform"))?, placed));
        copies.push(copy.target.to_string_owner());
        if world != IDENTITY { moves.push(semio_s_artifact_draw_drawing_transform::update_layer_transform::mutation::update_layer_transform(copy.target.clone(), transform)); }
    }
    mutations.extend(moves);
    Ok((mutations, copies))
}

/// ✋️ What a released layer drag adds: the drag becomes the transform to repeat, and with Alt held it moves copies
/// instead of the originals, still as one edit.
pub fn dragged(document: &DrawingSnapshot, session: &mut DrawingSession, admission: &semio_plugin::AppOperationContext, alt: bool, emit: &mut Emit<DrawingMutation, NoConfigMutation>) -> Result<(), Fault> {
    let [DrawingMutation::DragLayers(drag)] = emit.artifact_mutations.as_slice() else { return Ok(()) };
    let world = [1.0, 0.0, 0.0, 1.0, drag.dx, drag.dy];
    let targets = drag.targets.iter().map(|target| target.to_string_owner()).collect::<Vec<_>>();
    emit.effects.push(option_selection_effect(&remembering(&session.interaction.options, world)));
    if alt {
        let (mutations, copies) = plan_repeated(document, &targets, world, session, admission)?;
        emit.artifact_mutations = mutations;
        emit.effects.push(interaction_select_effect(&copies, "replace"));
    }
    Ok(())
}

/// 📚️ The visible, unlocked layers of `group` (the top level without one), topmost first.
fn members(document: &DrawingSnapshot, group: Option<&str>) -> Vec<String> {
    let children = match group {
        None => Some(&document.layers),
        Some(id) => match find_drawing_layer(document, id) { Some(DrawingLayerNode::Group(group)) => Some(&group.children), _ => None },
    };
    let mut members = children.map(|children| children.iter().filter(|layer| layer_base(layer).visible && !layer_base(layer).locked).map(|layer| layer_base(layer).id.to_string_owner()).collect::<Vec<_>>()).unwrap_or_default();
    members.reverse();
    members
}

/// 🔁️ The layer Tab (`backwards`: Shift+Tab) reaches among the siblings of the first selected one.
pub fn stepped(document: &DrawingSnapshot, ids: &[String], backwards: bool) -> Option<String> {
    let chain = ids.first().map(|id| layer_chain(document, id)).unwrap_or_default();
    let mut ancestors = &document.layers;
    let mut reachable = true;
    for id in chain.iter().take(chain.len().saturating_sub(1)) {
        match ancestors.iter().find(|layer| layer_base(layer).id.eq_str(id)) {
            Some(DrawingLayerNode::Group(group)) if group.base.visible && !group.base.locked => ancestors = &group.children,
            _ => { reachable = false; break; }
        }
    }
    let parent = reachable.then(|| chain.len().checked_sub(2).map(|at| chain[at].as_str())).flatten();
    let siblings = members(document, parent);
    let siblings = siblings.iter().map(String::as_str).collect::<Vec<_>>();
    let current = reachable.then(|| chain.last().map(String::as_str)).flatten();
    step(&siblings, current, backwards).map(str::to_string)
}

/// 🔎️ Every layer whose shown name contains `query`, ignoring case, in document order.
pub fn found(document: &DrawingSnapshot, labels: &semio_s_artifact_draw_drawing_editor_interaction::terminology::DrawingPlayLabels, query: &str) -> Vec<String> {
    let query = query.trim().to_lowercase();
    let mut matches = Vec::new();
    if query.is_empty() { return matches; }
    let mut stack = vec![document.layers.iter()];
    while let Some(layers) = stack.last_mut() {
        let Some(layer) = layers.next() else { stack.pop(); continue; };
        if semio_s_artifact_draw_drawing_editor_interaction::terminology::layer_display_name(layer, labels).to_lowercase().contains(&query) { matches.push(layer_base(layer).id.to_string_owner()); }
        if let DrawingLayerNode::Group(group) = layer { stack.push(group.children.iter()); }
    }
    matches
}

fn selecting(ids: &[String]) -> Emit<DrawingMutation, NoConfigMutation> {
    let mut emit = Emit::default();
    emit.effects.push(interaction_select_effect(ids, "replace"));
    emit
}

fn transformed(mutations: Vec<DrawingMutation>, settings: &[String], world: Option<[f64; 6]>) -> Emit<DrawingMutation, NoConfigMutation> {
    if mutations.is_empty() { return Emit::default(); }
    let mut emit = Emit::mutations(mutations);
    if let Some(world) = world { emit.effects.push(option_selection_effect(&remembering(settings, world))); }
    emit
}

/// 🎛️ One panel or keyboard operation on the selection `ids`.
pub fn apply(payload: &EditSelection, ids: &[String], document: &DrawingSnapshot, session: &mut DrawingSession, admission: Option<&semio_plugin::AppOperationContext>, texts: &BTreeMap<String, [f64; 4]>) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
    let operation = payload.operation.as_str();
    let settings = session.interaction.options.clone();
    let options = panel_options(settings.iter().map(String::as_str));
    if let Some((_, field)) = FIELDS.iter().find(|(name, _)| *name == operation) {
        let (mutations, world) = plan_field(document, ids, field, &payload.value, &options, texts)?;
        return Ok(transformed(mutations, &settings, world));
    }
    if SPACINGS.contains(&operation) { return Ok(transformed(plan_spaced(document, ids, operation, &payload.value, &options, texts)?, &settings, None)); }
    if measures(operation) { return Ok(transformed(plan_aligned(document, ids, operation, texts)?, &settings, None)); }
    match operation {
        "duplicateAgain" => {
            let world = last_transform(&settings).ok_or_else(|| Fault::from("drawing.transform.repeat-nothing"))?;
            let admission = admission.ok_or_else(|| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "Duplicating needs an admitted operation"))?;
            let (mutations, copies) = plan_repeated(document, ids, world, session, admission)?;
            let mut emit = Emit::mutations(mutations);
            emit.effects.push(interaction_select_effect(&copies, "replace"));
            Ok(emit)
        }
        "option" => {
            let mut emit = Emit::default();
            emit.effects.push(option_selection_effect(&choosing(&settings, &payload.value)?));
            Ok(emit)
        }
        "searchLayers" => {
            let mut emit = Emit::default();
            emit.effects.push(option_selection_effect(&searching(&settings, &payload.value)));
            Ok(emit)
        }
        "moveIntoGroup" | "moveOutOfGroup" => Ok(Emit::mutations(crate::move_layer::plan_nested(document, ids, operation == "moveIntoGroup")?)),
        "renameLayer" => {
            let mutations = plan_renamed(document, &payload.ids, &payload.value)?;
            Ok(if mutations.is_empty() { Emit::default() } else { Emit::mutations(mutations) })
        }
        "find" => Ok(selecting(&found(document, session.labels, &payload.value))),
        "enterGroup" => {
            let group = ids.first().ok_or_else(|| Fault::from("drawing.group.enter"))?;
            let first = members(document, Some(group)).into_iter().next().ok_or_else(|| Fault::from("drawing.mask.no-editable"))?;
            Ok(selecting(&[first]))
        }
        "leaveGroup" => Ok(enclosing(document, ids).map_or_else(Emit::default, |group| selecting(&[group]))),
        _ => Err(Fault::from("drawing.operation.unknown-selection-operation")),
    }
}
