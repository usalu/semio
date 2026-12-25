//! 🎬️ Every command that is not a pointer gesture: selection, properties, layers, blocks, layouts, view, find and tool options.

use super::*;
use crate::editor::dwg_ac1024::export;
use semio_s_artifact_stdio_dwg_snapshot_objects_entities::{DwgEntityColor, DwgEntityColorKind, DwgEntityCommon, DwgEntityReferenceMode};
use semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgTableRecordBody;

/// 🔍️ The factor one zoom step changes the scale by.
const ZOOM_STEP: f64 = 1.5;
const FRAME_PADDING: f64 = 32.0;

/// 🎨️ A colour as the properties show and read it.
pub fn color_text(color: &DwgEntityColor) -> String {
    match color.kind {
        DwgEntityColorKind::ByLayer => "bylayer".into(),
        DwgEntityColorKind::ByBlock => "byblock".into(),
        DwgEntityColorKind::Index => color.index.to_string(),
        DwgEntityColorKind::TrueColor => format!("#{:06x}", color.rgb & 0x00ff_ffff),
    }
}

/// ➖️ The linetype of an entity as the properties show and read it.
pub fn linetype_text(common: &DwgEntityCommon) -> String {
    match common.linetype {
        DwgEntityReferenceMode::ByLayer => "bylayer".into(),
        DwgEntityReferenceMode::ByBlock => "byblock".into(),
        DwgEntityReferenceMode::Continuous => "continuous".into(),
        DwgEntityReferenceMode::Explicit => common.linetype_handle.unwrap_or_default().to_string(),
    }
}

/// ▬️ The lineweight of an entity code as the properties show and read it.
pub fn lineweight_text(code: u8) -> String {
    match code {
        29 => "bylayer".into(),
        30 => "byblock".into(),
        31 => "default".into(),
        code => current::LINEWEIGHTS.get(usize::from(code)).map_or_else(|| "default".into(), |value| format_number(*value)),
    }
}

/// 🫙️ Whether a committed field holds nothing to apply: it is empty or still shows mixed values.
fn untouched(value: Option<&str>) -> bool {
    value.is_some_and(|value| value.trim().is_empty() || value.starts_with('*'))
}

fn bodies<'a>(context: &DwgToolContext<'a>, handles: &[u64]) -> Vec<&'a DwgEntityBody> {
    let wanted: BTreeSet<u64> = handles.iter().copied().collect();
    context.snapshot.drawing.objects.iter().filter(|object| wanted.contains(&object.handle)).filter_map(|object| match object.body.as_ref()? {
        DwgLogicalObjectBody::Entity(body) => Some(body),
        _ => None,
    }).collect()
}

/// 🔁️ Whether every selected object already shows `value`.
fn unchanged(context: &DwgToolContext<'_>, value: &str, shown: impl Fn(&DwgEntityBody) -> Option<String>) -> bool {
    let bodies = bodies(context, context.selection);
    !bodies.is_empty() && bodies.iter().all(|body| shown(body).is_some_and(|shown| shown.eq_ignore_ascii_case(value.trim())))
}

fn keep(edit: DwgEdit) -> Step {
    Ok(DwgOutcome { mutations: edit.mutations, ..DwgOutcome::default() })
}

/// 🗑️ The outcome of a command that removes `gone` from sight: the selection keeps only what remains.
fn shrunk(context: &DwgToolContext<'_>, gone: &[u64], edit: DwgEdit) -> Step {
    let selection = if edit.selection.is_empty() { context.selection.iter().copied().filter(|handle| !gone.contains(handle)).collect() } else { edit.selection };
    Ok(DwgOutcome { mutations: edit.mutations, selection: Some((DwgMerge::Replace, selection)), requests: Vec::new() })
}

fn hidden(context: &DwgToolContext<'_>) -> Vec<u64> {
    let locked: BTreeSet<u64> = panels::layer_records(context.snapshot).filter(|(_, layer)| layer.locked).map(|(handle, _)| handle).collect();
    context.snapshot.drawing.objects.iter().filter_map(|object| match object.body.as_ref()? {
        DwgLogicalObjectBody::Entity(body) if body.common().invisible != 0 && !locked.contains(&body.common().layer_handle) => Some(object.handle),
        _ => None,
    }).collect()
}

/// 🖼️ Frames `[width, height]` canvas units around the camera centre, `factor` times closer.
fn zoom_by(session: &mut DwgSession, factor: f64) {
    let zoom = session.zoom() * factor;
    let [x, y, _] = session.camera;
    let half = session.viewport.map(|extent| (extent - 2.0 * FRAME_PADDING).max(1.0) / zoom / 2.0);
    session.frame([x - half[0], y - half[1], x + half[0], y + half[1]]);
    session.camera[2] = zoom;
}

fn show_found(context: &DwgToolContext<'_>, session: &mut DwgSession) -> Step {
    let Some(&handle) = session.found.get(session.found_at as usize) else {
        session.tell("not-found", 0);
        return Ok(DwgOutcome::default());
    };
    if let Some(bounds) = context.scene.bounds_of(&[handle]) {
        let margin = (bounds[2] - bounds[0]).max(bounds[3] - bounds[1]).max(1.0);
        session.frame(canvas::canvas_bounds(context.scene.origin(), [bounds[0] - margin, bounds[1] - margin, bounds[2] + margin, bounds[3] + margin]));
    }
    session.measure = "find".into();
    session.measured = vec![f64::from(session.found_at + 1), session.found.len() as f64];
    select(DwgMerge::Replace, vec![handle])
}

fn set_option(session: &mut DwgSession, args: &DwgArgs<'_>) -> Result<(), DwgEditorFault> {
    let name = args.text("name").ok_or(DwgEditorFault::Input)?;
    let value = args.value("value").ok_or(DwgEditorFault::Input)?;
    let text = value.as_str();
    let numeric = || DwgArgs(args.0).number("value").ok_or(DwgEditorFault::Input);
    let flag = || Ok::<_, DwgEditorFault>(args.flag("value"));
    if text.is_some_and(|text| text.trim().is_empty()) && !matches!(name, "text" | "layerFilter") { return Ok(()); }
    let options = &mut session.options;
    match name {
        "sides" => options.sides = numeric()?.clamp(3.0, 1024.0) as u32,
        "radius" => options.radius = numeric()?.max(0.0),
        "distance" => options.distance = numeric()?.abs(),
        "distance2" => options.distance2 = numeric()?.abs(),
        "height" => options.height = Some(numeric()?.abs()).filter(|height| *height > 0.0).ok_or(DwgEditorFault::Input)?,
        "block" => options.block = args.handle("value").ok_or(DwgEditorFault::Input)?,
        "text" => options.text = text.ok_or(DwgEditorFault::Input)?.into(),
        "hatchPatterned" => options.hatch_patterned = flag()?,
        "hatchAngle" => options.hatch_angle = numeric()?,
        "hatchSpacing" => options.hatch_spacing = Some(numeric()?.abs()).filter(|spacing| *spacing > 0.0).ok_or(DwgEditorFault::Input)?,
        "eraseSource" => options.erase_source = flag()?,
        "circleMode" => options.circle_mode = match text.ok_or(DwgEditorFault::Input)? { mode @ ("2p" | "3p" | "ttr") => mode.into(), _ => String::new() },
        "circleRadius" => options.circle_radius = numeric()?.abs(),
        "arcMode" => options.arc_mode = if text == Some("sce") { "sce".into() } else { String::new() },
        "ellipseArc" => options.ellipse_arc = flag()?,
        "insertScale" => options.insert_scale = Some(numeric()?).filter(|scale| *scale != 0.0).ok_or(DwgEditorFault::Input)?,
        "insertRotation" => options.insert_rotation = numeric()?,
        "rows" => options.rows = numeric()?.max(1.0) as u32,
        "columns" => options.columns = numeric()?.max(1.0) as u32,
        "rowSpacing" => options.row_spacing = numeric()?,
        "columnSpacing" => options.column_spacing = numeric()?,
        "count" => options.count = numeric()?.max(2.0) as u32,
        "angle" => options.angle = numeric()?,
        "layerFilter" => { options.layer_filter = text.ok_or(DwgEditorFault::Input)?.trim().into(); options.layer_page = 0; }
        "layerPage" => options.layer_page = numeric()?.max(0.0) as u32,
        "layerOpen" => { let layer = args.handle("value").ok_or(DwgEditorFault::Input)?; options.layer_open = if options.layer_open == layer { 0 } else { layer }; }
        _ => return Err(DwgEditorFault::Input),
    }
    if name == "distance" { options.distance2 = 0.0; }
    Ok(())
}

/// 🎬️ Every other command.
pub fn command(context: &DwgToolContext<'_>, session: &mut DwgSession, action: &str, args: &DwgArgs<'_>) -> Step {
    let (drawing, header) = (&context.snapshot.drawing, &context.snapshot.header);
    let number = |key: &str| args.number(key).ok_or(DwgEditorFault::Input);
    let text = |key: &str| args.text(key).ok_or(DwgEditorFault::Input);
    let layer = || args.handle("layer").ok_or(DwgEditorFault::Input);
    let named = || args.text("name").map(str::trim).filter(|name| !name.is_empty());
    session.notice.clear();
    let edit = match action {
        "erase-selection" => {
            let handles = unlocked(context, session)?;
            return shrunk(context, &handles, erase_entities(drawing, header, &handles)?);
        }
        "duplicate-selection" => {
            let step = tolerance(session, 16.0);
            copy_entities(drawing, header, &unlocked(context, session)?, [step, -step])?
        }
        "explode-selection" => {
            let handles = unlocked(context, session)?;
            return shrunk(context, &handles, explode_entities(drawing, header, &handles)?);
        }
        "join-selection" => {
            let handles = unlocked(context, session)?;
            return shrunk(context, &handles, join_entities(drawing, header, &handles)?);
        }
        "reverse-selection" => reverse_entities(drawing, header, &unlocked(context, session)?)?,
        "bring-to-front" => reorder_entities(drawing, header, &unlocked(context, session)?, DwgEditOrder::Front)?,
        "send-to-back" => reorder_entities(drawing, header, &unlocked(context, session)?, DwgEditOrder::Back)?,
        "hide-selection" => {
            let handles = unlocked(context, session)?;
            let mut edit = set_visibility(drawing, header, &handles, false)?;
            edit.selection.clear();
            return shrunk(context, &handles, edit);
        }
        "isolate-selection" => {
            let chosen: BTreeSet<u64> = current_selection(context)?.iter().copied().collect();
            let others: Vec<u64> = selectable(context.scene).into_iter().filter(|&handle| !chosen.contains(&handle) && !locked(context, handle)).collect();
            if others.is_empty() { return Ok(DwgOutcome::default()); }
            return keep(set_visibility(drawing, header, &others, false)?);
        }
        "show-all-hidden" => {
            let handles = hidden(context);
            if handles.is_empty() { return Ok(DwgOutcome::default()); }
            return keep(set_visibility(drawing, header, &handles, true)?);
        }
        "match-properties" => {
            let handles = current_selection(context)?;
            let targets: Vec<u64> = handles[1..].iter().copied().filter(|&handle| !locked(context, handle)).collect();
            if targets.len() + 1 < handles.len() { session.tell("locked-skipped", handles.len() - 1 - targets.len()); }
            match_properties(drawing, header, handles[0], &targets)?
        }
        "array-rectangular" => {
            let options = session.options.clone();
            let handles = unlocked(context, session)?;
            array_rectangular(drawing, header, &handles,
                args.number("rows").map_or(options.rows, |rows| rows as u32), args.number("columns").map_or(options.columns, |columns| columns as u32),
                args.number("rowSpacing").unwrap_or(options.row_spacing), args.number("columnSpacing").unwrap_or(options.column_spacing))?
        }
        "array-polar" => {
            let options = session.options.clone();
            let handles = unlocked(context, session)?;
            let bounds = context.scene.bounds_of(&handles).ok_or(DwgEditFault::MissingObject)?;
            let center = [args.number("x").unwrap_or((bounds[0] + bounds[2]) / 2.0), args.number("y").unwrap_or((bounds[1] + bounds[3]) / 2.0)];
            array_polar(drawing, header, &handles, center, args.number("count").map_or(options.count, |count| count as u32), args.number("angle").unwrap_or(options.angle).to_radians(), true)?
        }
        "set-selection-layer" => {
            let target = layer()?;
            set_layer(drawing, header, &unlocked(context, session)?, target)?
        }
        "set-selection-color" => {
            let value = args.text("color");
            if untouched(value) || value.is_some_and(|value| unchanged(context, value, |body| Some(color_text(&body.common().color)))) { return Ok(DwgOutcome::default()); }
            let chosen = parse_color(value.ok_or(DwgEditorFault::Input)?)?;
            set_color(drawing, header, &unlocked(context, session)?, chosen)?
        }
        "set-selection-linetype" => {
            let value = args.text("linetype");
            if untouched(value) || value.is_some_and(|value| unchanged(context, value, |body| Some(linetype_text(body.common())))) { return Ok(DwgOutcome::default()); }
            let chosen = parse_linetype(value.ok_or(DwgEditorFault::Input)?)?;
            set_linetype(drawing, header, &unlocked(context, session)?, chosen)?
        }
        "set-selection-linetype-scale" => {
            let value = args.text("value");
            if untouched(value) || value.is_some_and(|value| unchanged(context, value, |body| Some(format_number(body.common().linetype_scale)))) { return Ok(DwgOutcome::default()); }
            let scale = number("value")?;
            set_linetype_scale(drawing, header, &unlocked(context, session)?, scale)?
        }
        "set-selection-lineweight" => {
            let value = args.text("lineweight");
            if untouched(value) || value.is_some_and(|value| unchanged(context, value, |body| Some(lineweight_text(body.common().lineweight)))) { return Ok(DwgOutcome::default()); }
            let chosen = parse_lineweight(value.ok_or(DwgEditorFault::Input)?)?;
            set_lineweight(drawing, header, &unlocked(context, session)?, chosen)?
        }
        "set-selection-property" => {
            let (property, value) = (text("property")?, text("value")?);
            let shown = |body: &DwgEntityBody| panels::geometry_fields(body).into_iter().find(|field| field.0 == property).map(|field| field.3);
            if (property != "textOverride" && untouched(Some(value))) || value.starts_with('*') || unchanged(context, value, shown) { return Ok(DwgOutcome::default()); }
            let handles = unlocked(context, session)?;
            if property == "textOverride" {
                if unchanged(context, value, |body| current::dimension(body).map(|dimension| dimension.user_text.clone())) { return Ok(DwgOutcome::default()); }
                let mut mutations = Vec::new();
                for &handle in &handles { mutations.extend(current::override_dimension(context.snapshot, handle, value)?.mutations); }
                return Ok(DwgOutcome { mutations, ..DwgOutcome::default() });
            }
            set_property(drawing, header, &handles, parse_property(property, value)?)?
        }
        "add-layer" => {
            let Some(name) = named().or_else(|| args.text("value").filter(|name| !name.trim().is_empty())) else { return Ok(DwgOutcome::default()) };
            return keep(add_layer(drawing, header, name, args.value("color").and_then(|color| color.as_str()).filter(|color| !color.is_empty()).map(parse_color).transpose()?.unwrap_or(DwgEditColor::Aci(7)))?);
        }
        "rename-layer" => {
            let target = layer()?;
            let Some(name) = args.text("name").map(str::trim).filter(|name| !name.is_empty()) else { return Ok(DwgOutcome::default()) };
            if panels::layer_records(context.snapshot).any(|(handle, record)| handle == target && record.common.name == name) { return Ok(DwgOutcome::default()); }
            return keep(rename_layer(drawing, header, target, name)?);
        }
        "delete-layer" => return keep(delete_layer(drawing, header, layer()?, args.handle("moveTo").ok_or(DwgEditorFault::Input)?)?),
        "set-current-layer" => {
            let target = layer()?;
            if panels::layer_records(context.snapshot).any(|(handle, record)| handle == target && record.frozen) { return Err(DwgEditorFault::Refused("frozen-current")); }
            return keep(set_current_layer(drawing, header, target)?);
        }
        "set-layer-color" => {
            let target = layer()?;
            let value = args.text("color");
            let shown = panels::layer_records(context.snapshot).find(|(handle, _)| *handle == target).map(|(_, record)| panels::layer_hex(record));
            if untouched(value) || value.is_some_and(|value| shown.is_some_and(|shown| shown.eq_ignore_ascii_case(value))) { return Ok(DwgOutcome::default()); }
            return keep(set_layer_color(drawing, header, target, parse_color(value.ok_or(DwgEditorFault::Input)?)?)?);
        }
        "set-layer-linetype" => return keep(set_layer_linetype(drawing, header, layer()?, args.handle("linetype").ok_or(DwgEditorFault::Input)?)?),
        "set-layer-lineweight" => {
            let value = args.text("lineweight");
            let target = layer()?;
            if untouched(value) || panels::layer_records(context.snapshot).any(|(handle, record)| handle == target && value.is_some_and(|value| lineweight_text(record.lineweight) == value.trim())) { return Ok(DwgOutcome::default()); }
            return keep(set_layer_lineweight(drawing, header, target, parse_lineweight(value.ok_or(DwgEditorFault::Input)?)?)?);
        }
        "toggle-layer-on" => return keep(set_layer_on(drawing, header, layer()?, args.flag("value"))?),
        "toggle-layer-frozen" => return keep(set_layer_frozen(drawing, header, layer()?, args.flag("value"))?),
        "toggle-layer-locked" => return keep(set_layer_locked(drawing, header, layer()?, args.flag("value"))?),
        "toggle-layer-plottable" => return keep(set_layer_plottable(drawing, header, layer()?, args.flag("value"))?),
        "create-block" => {
            let Some(name) = named().or_else(|| args.text("value").filter(|name| !name.trim().is_empty())) else { return Ok(DwgOutcome::default()) };
            let handles = unlocked(context, session)?;
            let bounds = context.scene.bounds_of(&handles).ok_or(DwgEditFault::MissingObject)?;
            create_block(drawing, header, name, &handles, [bounds[0], bounds[1]], DwgBlockSource::Convert)?
        }
        "rename-block" => {
            let block = args.handle("block").ok_or(DwgEditorFault::Input)?;
            let Some(name) = args.text("name").map(str::trim).filter(|name| !name.is_empty()) else { return Ok(DwgOutcome::default()) };
            if panels::blocks(context.snapshot).iter().any(|(handle, kept, _)| *handle == block && kept == name) { return Ok(DwgOutcome::default()); }
            return keep(rename_block(drawing, header, block, name)?);
        }
        "delete-block" => return keep(delete_block(drawing, header, args.handle("block").ok_or(DwgEditorFault::Input)?)?),
        "purge-unused" => return keep(purge_unused(drawing, header)?),
        "add-layout" => {
            let Some(name) = named().or_else(|| args.text("value").filter(|name| !name.trim().is_empty())) else { return Ok(DwgOutcome::default()) };
            return keep(add_layout(drawing, header, name)?);
        }
        "rename-layout" => {
            let layout = args.handle("layout").ok_or(DwgEditorFault::Input)?;
            let Some(name) = args.text("name").map(str::trim).filter(|name| !name.is_empty()) else { return Ok(DwgOutcome::default()) };
            if panels::layouts(context.snapshot).iter().any(|(handle, kept)| *handle == layout && kept == name) { return Ok(DwgOutcome::default()); }
            return keep(rename_layout(drawing, header, layout, name)?);
        }
        "move-layout" => {
            let layout = args.handle("layout").ok_or(DwgEditorFault::Input)?;
            let mut order: Vec<u64> = panels::layouts(context.snapshot).into_iter().map(|(handle, _)| handle).collect();
            let at = order.iter().position(|handle| *handle == layout).ok_or(DwgEditFault::MissingObject)?;
            let to = at.saturating_add_signed(number("by")? as isize).min(order.len() - 1);
            if to == at { return Ok(DwgOutcome::default()); }
            order.remove(at);
            order.insert(to, layout);
            return keep(reorder_layouts(drawing, header, &order)?);
        }
        "delete-layout" => {
            let layout = args.handle("layout").ok_or(DwgEditorFault::Input)?;
            let edit = delete_layout(drawing, header, layout)?;
            if session.space == layout { session.space = 0; }
            return keep(edit);
        }
        "select-all-objects" => return select(DwgMerge::Replace, selectable(context.scene)),
        "invert-selection" => {
            let chosen: BTreeSet<u64> = context.selection.iter().copied().collect();
            return select(DwgMerge::Replace, selectable(context.scene).into_iter().filter(|handle| !chosen.contains(handle)).collect());
        }
        "select-similar" => return select(DwgMerge::Replace, similar(context, current_selection(context)?)),
        "find-text" => {
            let query = args.text("query").unwrap_or_default();
            if query.trim().is_empty() { return Ok(DwgOutcome::default()); }
            let found = find_text(context.scene, query);
            session.found_at = if found == session.found && !found.is_empty() { (session.found_at + 1) % found.len() as u32 } else { 0 };
            session.found = found;
            return show_found(context, session);
        }
        "find-next" | "find-previous" => {
            let count = session.found.len() as u32;
            if count > 0 { session.found_at = (session.found_at + if action == "find-next" { 1 } else { count - 1 }) % count; }
            return show_found(context, session);
        }
        "zoom-extents" => {
            if let Some(bounds) = context.scene.bounds() { session.frame(canvas::canvas_bounds(context.scene.origin(), bounds)); }
            return Ok(DwgOutcome::default());
        }
        "zoom-selection" => {
            let bounds = context.scene.bounds_of(current_selection(context)?).ok_or(DwgEditFault::MissingObject)?;
            session.frame(canvas::canvas_bounds(context.scene.origin(), bounds));
            return Ok(DwgOutcome::default());
        }
        "zoom-in" => { zoom_by(session, ZOOM_STEP); return Ok(DwgOutcome::default()); }
        "zoom-out" => { zoom_by(session, 1.0 / ZOOM_STEP); return Ok(DwgOutcome::default()); }
        "set-camera" => {
            let camera = args.value("camera").ok_or(DwgEditorFault::Input)?;
            let camera = DwgArgs(Some(camera));
            session.camera = [camera.number("x").ok_or(DwgEditorFault::Input)?, camera.number("y").ok_or(DwgEditorFault::Input)?, camera.number("zoom").filter(|zoom| *zoom > 0.0).ok_or(DwgEditorFault::Input)?];
            return Ok(DwgOutcome::default());
        }
        "toggle-ortho" => { session.ortho = !session.ortho; session.polar &= !session.ortho; return Ok(DwgOutcome::default()); }
        "toggle-polar" => { session.polar = !session.polar; session.ortho &= !session.polar; return Ok(DwgOutcome::default()); }
        "toggle-object-snap" => { session.osnap = !session.osnap; return Ok(DwgOutcome::default()); }
        "toggle-grid-snap" => { session.snap_grid = !session.snap_grid; return Ok(DwgOutcome::default()); }
        "toggle-grid" => { session.grid = !session.grid; return Ok(DwgOutcome::default()); }
        "toggle-lineweights" => { session.lineweights = !session.lineweights; return Ok(DwgOutcome::default()); }
        "cycle-background" => {
            session.background = match session.background.as_str() { "" => "dark", "dark" => "light", _ => "" }.into();
            return Ok(DwgOutcome::default());
        }
        "switch-space" => {
            session.cancel();
            session.space = args.handle("space").unwrap_or(0);
            session.frame_revision = 0;
            session.found.clear();
            return select(DwgMerge::Replace, Vec::new());
        }
        "open-input" => {
            session.open_entry("", String::new());
            return Ok(DwgOutcome::default());
        }
        "set-tool-option" => {
            set_option(session, args)?;
            return Ok(DwgOutcome::default());
        }
        "set-current-color" => {
            let value = args.text("color").unwrap_or_default().trim();
            if !value.is_empty() { parse_color(value)?; }
            if !value.starts_with('*') { session.current_color = value.into(); }
            return Ok(DwgOutcome::default());
        }
        "set-current-linetype" => {
            let value = args.text("linetype").unwrap_or_default().trim();
            if !value.is_empty() { parse_linetype(value)?; }
            session.current_linetype = value.into();
            return Ok(DwgOutcome::default());
        }
        "set-current-lineweight" => {
            let value = args.text("lineweight").unwrap_or_default().trim();
            if !value.is_empty() { parse_lineweight(value)?; }
            session.current_lineweight = value.into();
            return Ok(DwgOutcome::default());
        }
        "set-dimension-style" => {
            let style = args.handle("value").or_else(|| args.handle("style")).ok_or(DwgEditorFault::Input)?;
            let known = context.snapshot.drawing.objects.iter().any(|object| object.handle == style && matches!(object.body.as_ref(), Some(DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::DimensionStyle(_)))));
            session.dimension_style = if known { style } else { 0 };
            return Ok(DwgOutcome::default());
        }
        "set-dimension-text" => {
            session.dimension_text = args.text("value").unwrap_or_default().into();
            return Ok(DwgOutcome::default());
        }
        "insert-block" => {
            session.cancel();
            session.options.block = args.handle("block").ok_or(DwgEditorFault::Input)?;
            return arm("insert");
        }
        "export-svg" => {
            let svg = context.scene.svg(semio_s_artifact_stdio_dwg_scene::DwgSvgOptions { width: 2400, height: 1800, dark: false });
            return Ok(download("drawing.svg", "image/svg+xml", svg, None));
        }
        "export-png" => return export::png(context.scene).map(|png| exported(export::DwgExportKind::Png, png)).map_err(DwgEditorFault::Export),
        "export-pdf" => return export::pdf(context.scene).map(|pdf| exported(export::DwgExportKind::Pdf, pdf)).map_err(DwgEditorFault::Export),
        "export-dxf" => return Ok(download("drawing.dxf", "image/vnd.dxf", export::dxf(context.snapshot, context.scene, session.space), None)),
        SAVE_COPY_ACTION => {
            let bytes = semio_s_artifact_stdio_dwg_write::standards::v_ac1024::subsets::any::io::export::encode_dwg(&context.snapshot.without_not_loaded()).map_err(|error| DwgEditorFault::Export(error.to_string()))?;
            return Ok(download("drawing-without-missing-content.dwg", "image/vnd.dwg", semio_framework_io_base64::base64_standard_encode(bytes), Some("base64")));
        }
        other => return Err(DwgEditorFault::Action(other.into())),
    };
    Ok(applied(edit))
}

/// 📤️ The download of a finished raster or page export.
pub fn exported(kind: export::DwgExportKind, file: Vec<u8>) -> DwgOutcome {
    let (name, media_type) = match kind {
        export::DwgExportKind::Png => ("drawing.png", "image/png"),
        export::DwgExportKind::Pdf => ("drawing.pdf", "application/pdf"),
    };
    download(name, media_type, semio_framework_io_base64::base64_standard_encode(file), Some("base64"))
}

fn download(filename: &'static str, media_type: &'static str, data: String, encoding: Option<&'static str>) -> DwgOutcome {
    DwgOutcome { requests: vec![DwgHostRequest::Download { filename, media_type, data, encoding }], ..DwgOutcome::default() }
}

/// 🧬️ Objects of the same kind and layer as any of `selection`.
pub fn similar(context: &DwgToolContext<'_>, selection: &[u64]) -> Vec<u64> {
    let kinds: HashMap<u64, (u16, &str)> = context.snapshot.drawing.objects.iter().map(|object| (object.handle, (object.type_code, object.class_name.as_str()))).collect();
    let mut layers = HashMap::new();
    for item in context.scene.items() { layers.entry(item.handle).or_insert(item.layer_handle); }
    let key = |handle: &u64| (kinds.get(handle).copied(), layers.get(handle).copied());
    let wanted: Vec<_> = selection.iter().map(key).collect();
    selectable(context.scene).into_iter().filter(|handle| wanted.contains(&key(handle))).collect()
}

/// 🔎️ Objects whose drawn text holds `query`, ignoring case.
pub fn find_text(scene: &DwgScene, query: &str) -> Vec<u64> {
    let query = query.to_lowercase();
    let mut seen = BTreeSet::new();
    if query.is_empty() { return Vec::new(); }
    scene.items().iter()
        .filter(|item| item.handle != 0 && item.texts.iter().any(|text| text.runs.iter().map(|run| run.text.as_str()).collect::<String>().to_lowercase().contains(&query)))
        .map(|item| item.handle).filter(|handle| seen.insert(*handle)).collect()
}

/// 🎨️ `bylayer`, `byblock`, `#rrggbb` or an ACI number.
pub fn parse_color(text: &str) -> Result<DwgEditColor, DwgEditorFault> {
    let text = text.trim().to_ascii_lowercase();
    Ok(match text.as_str() {
        "bylayer" => DwgEditColor::ByLayer,
        "byblock" => DwgEditColor::ByBlock,
        _ => match text.strip_prefix('#') {
            Some(hex) if hex.len() == 6 => DwgEditColor::True(u32::from_str_radix(hex, 16).map_err(|_| DwgEditorFault::Input)?),
            _ => DwgEditColor::Aci(text.parse().ok().filter(|index| *index > 0).ok_or(DwgEditorFault::Input)?),
        },
    })
}

/// ➖️ `bylayer`, `byblock`, `continuous` or a linetype record handle.
pub fn parse_linetype(text: &str) -> Result<DwgEditLinetype, DwgEditorFault> {
    Ok(match text.trim().to_ascii_lowercase().as_str() {
        "bylayer" => DwgEditLinetype::ByLayer,
        "byblock" => DwgEditLinetype::ByBlock,
        "continuous" => DwgEditLinetype::Continuous,
        handle => DwgEditLinetype::Named(handle.parse().map_err(|_| DwgEditorFault::Input)?),
    })
}

/// ▬️ `bylayer`, `byblock`, `default` or millimetres.
pub fn parse_lineweight(text: &str) -> Result<DwgEditLineweight, DwgEditorFault> {
    Ok(match text.trim().to_ascii_lowercase().as_str() {
        "bylayer" => DwgEditLineweight::ByLayer,
        "byblock" => DwgEditLineweight::ByBlock,
        "default" => DwgEditLineweight::Default,
        millimetres => DwgEditLineweight::Millimetres(millimetres.parse().map_err(|_| DwgEditorFault::Input)?),
    })
}

/// 🧩️ A typed geometry value of the properties panel; angles are typed in degrees.
pub fn parse_property(property: &str, value: &str) -> Result<DwgEditProperty, DwgEditorFault> {
    let number = || value.trim().parse::<f64>().ok().filter(|number| number.is_finite()).ok_or(DwgEditorFault::Input);
    let point = || input::parse_point(value, None, None).ok_or(DwgEditorFault::Input);
    let angle = || number().map(f64::to_radians);
    let integer = || value.trim().parse::<u16>().map_err(|_| DwgEditorFault::Input);
    Ok(match property {
        "start" => DwgEditProperty::Start(point()?),
        "end" => DwgEditProperty::End(point()?),
        "center" => DwgEditProperty::Center(point()?),
        "position" => DwgEditProperty::Position(point()?),
        "radius" => DwgEditProperty::Radius(number()?),
        "startAngle" => DwgEditProperty::StartAngle(angle()?),
        "endAngle" => DwgEditProperty::EndAngle(angle()?),
        "majorAxis" => DwgEditProperty::MajorAxis(point()?),
        "axisRatio" => DwgEditProperty::AxisRatio(number()?),
        "value" => DwgEditProperty::Value(value.into()),
        "height" => DwgEditProperty::Height(number()?),
        "rotation" => DwgEditProperty::Rotation(angle()?),
        "widthFactor" => DwgEditProperty::WidthFactor(number()?),
        "oblique" => DwgEditProperty::Oblique(angle()?),
        "horizontalAlignment" => DwgEditProperty::HorizontalAlignment(integer()?),
        "verticalAlignment" => DwgEditProperty::VerticalAlignment(integer()?),
        "scale" => DwgEditProperty::Scale(point()?),
        "closed" => DwgEditProperty::Closed(value.trim() == "true"),
        "constantWidth" => DwgEditProperty::ConstantWidth(number()?),
        "elevation" => DwgEditProperty::Elevation(number()?),
        "thickness" => DwgEditProperty::Thickness(number()?),
        _ => return Err(DwgEditorFault::Input),
    })
}
