//! 🧭️ The pure command reducer: one command over the document, the pane settings, the gesture and the selection.

use super::*;
use operations::fields::{changed_part, changed_stock, finite, flag, number, optional_number, optional_text, refused};
pub use operations::fields::{parse_orientation, refusal};
use crate::inferences::linear::Nest2dLinearResult;
use std::collections::{BTreeMap, BTreeSet};

/// 🧾️ What a command reads besides itself.
#[derive(Clone, Copy)]
pub struct Session<'a> {
    pub document: &'a Nest2dSnapshot,
    pub config: &'a Nest2dConfig,
    pub transient: &'a Nest2dTransient,
    pub selection: &'a [String],
    pub preview: &'a [Nest2dPlacement],
    pub held_reservations: &'a [Nest2dInstanceKey],
    pub linear: Option<&'a Nest2dLinearResult>,
    pub linear_provisional: bool,
    pub nest_run: Option<tools::nest::RunKind>,
    pub window_id: Option<&'a str>,
    pub locale: Option<Locale>,
}

/// 📬️ What a command publishes: one history entry and the client's ephemeral changes.
#[derive(Default)]
pub struct Outcome {
    pub emit: Emit<Nest2dMutation, Nest2dConfigMutation>,
    pub transient: Vec<Nest2dTransientMutation>,
    pub presence: Vec<Nest2dPresenceMutation>,
}

impl Outcome {
    fn document(mutations: Vec<Nest2dMutation>) -> Self {
        Self { emit: if mutations.is_empty() { Emit::default() } else { Emit::mutations(mutations) }, ..Self::default() }
    }

    fn effect(effect: semio_framework::kernel::Effect) -> Self {
        Self { emit: Emit::effect(effect), ..Self::default() }
    }
}

fn selection_step(document: &Nest2dSnapshot, selection: &[String], forward: bool) -> Option<String> {
    if let Some(plan) = &document.rules.linear {
        let target = "linear:target";
        let current = if selection.iter().any(|id| id == target) {
            Some(0)
        } else {
            let selected: BTreeSet<_> = selection.iter().filter_map(|id| scene::interaction::parse_linear(id)).collect();
            if selected.is_empty() { None } else {
                plan.elements.iter().position(|row| selected.contains(&(row.part_id.as_str(), row.copy))).map(|index| index + 1)
            }
        };
        let next = match (current, forward) {
            (Some(index), true) if index < plan.elements.len() => index + 1,
            (Some(index), false) if index > 0 => index - 1,
            (_, true) => 0,
            (_, false) => plan.elements.len(),
        };
        return Some(next.checked_sub(1).map_or_else(|| target.into(), |index| {
            let element = &plan.elements[index];
            scene::interaction::linear_id(&element.part_id, element.copy)
        }));
    }
    use scene::contour_handles::{anchor_count, parse_target_id, target_id};
    let stock_target = |row: &Nest2dStock| format!("stock:{}", row.id);
    let anchor_count = |row: &Nest2dStock| match &row.outline {
        Nest2dStockOutline::Contour(contour) => u32::try_from(anchor_count(contour)).unwrap_or(0),
        _ => 0,
    };
    let last_stock_target = |row: &Nest2dStock| match anchor_count(row).checked_sub(1) {
        Some(anchor) => target_id(&row.id, anchor),
        None => stock_target(row),
    };
    let first_part = || document.parts.first().map(|row| scene::interaction::copy_id(&row.id, 0));
    let first = || document.stock.first().map(stock_target).or_else(first_part);
    let last_stock = || document.stock.last().map(last_stock_target);
    let last = || document.parts.last().map(|row| scene::interaction::copy_id(&row.id, row.quantity - 1)).or_else(last_stock);
    for id in selection {
        let target = parse_target_id(id).map(|(stock, anchor)| (stock, Some(anchor)))
            .or_else(|| id.strip_prefix("stock:").map(|stock| (stock, None)));
        if let Some((stock, anchor)) = target {
            if let Some(index) = document.stock.iter().position(|row| row.id == stock) {
                let row = &document.stock[index];
                let count = anchor_count(row);
                let anchor = anchor.filter(|&anchor| anchor < count);
                if forward {
                    let next = anchor.map_or(0, |anchor| anchor + 1);
                    if next < count { return Some(target_id(stock, next)); }
                    return document.stock.get(index + 1).map(stock_target).or_else(first_part).or_else(first);
                }
                if let Some(anchor) = anchor {
                    return Some(anchor.checked_sub(1).map_or_else(|| stock_target(row), |previous| target_id(stock, previous)));
                }
                return index.checked_sub(1).map(|previous| last_stock_target(&document.stock[previous])).or_else(last);
            }
        }
        if let Some(part) = id.strip_prefix("part:") {
            if let Some(index) = document.parts.iter().position(|row| row.id == part) {
                return if forward {
                    Some(scene::interaction::copy_id(part, 0))
                } else {
                    index.checked_sub(1).map(|previous| { let row = &document.parts[previous]; scene::interaction::copy_id(&row.id, row.quantity - 1) }).or_else(last_stock).or_else(last)
                };
            }
        }
        if let Some(key) = operations::parse_instance(id) {
            if let Some(index) = document.parts.iter().position(|row| row.id == key.part_id && key.copy < row.quantity) {
                let part = &document.parts[index];
                return if forward { if key.copy + 1 < part.quantity { Some(scene::interaction::copy_id(&part.id, key.copy + 1)) } else { document.parts.get(index + 1).map(|row| scene::interaction::copy_id(&row.id, 0)).or_else(first) } } else if key.copy > 0 { Some(scene::interaction::copy_id(&part.id, key.copy - 1)) } else { index.checked_sub(1).map(|previous| { let row = &document.parts[previous]; scene::interaction::copy_id(&row.id, row.quantity - 1) }).or_else(last_stock).or_else(last) };
            }
        }
    }
    if forward { first() } else { last() }
}

fn guard_transform(document: &Nest2dSnapshot, mutations: Vec<Nest2dMutation>) -> Vec<Nest2dMutation> {
    match mutations.as_slice() {
        [Nest2dMutation::MovePlacements(change)] => operations::guarded_moves(document, change.placements.clone()),
        _ => mutations,
    }
}

fn named(keys: &[String], selection: &[String]) -> Vec<String> {
    if keys.is_empty() { selection.to_vec() } else { keys.to_vec() }
}

fn part_id(document: &Nest2dSnapshot, id: &str, selection: &[String]) -> Result<String, Fault> {
    let part = |id: &str| crate::schema::snapshot::part(document, id);
    let selected = if id.is_empty() {
        selection.iter().find_map(|selected| {
            if let Some(id) = selected.strip_prefix("part:") { return part(id); }
            let key = operations::parse_instance(selected)?;
            crate::schema::snapshot::part(document, &key.part_id).filter(|part| key.copy < part.quantity)
        })
    } else {
        part(id)
    };
    selected.map(|part| part.id.clone()).ok_or_else(|| refusal("nest2d.part.unknown", "no such part"))
}

fn stock_id(document: &Nest2dSnapshot, id: &str, selection: &[String]) -> Result<String, Fault> {
    let chosen = if id.is_empty() { scene::selected_stock_target(selection.iter().map(String::as_str)).map(|(id, _)| id) } else { Some(id) };
    chosen.filter(|id| document.stock.iter().any(|stock| stock.id == *id)).map(str::to_owned)
        .ok_or_else(|| refusal("nest2d.stock.unknown", "no such stock"))
}

fn fresh_id<'a>(requested: &str, prefix: &str, mut ids: impl Iterator<Item = &'a str>) -> Result<String, Fault> {
    if requested.is_empty() {
        let taken: BTreeSet<_> = ids.collect();
        return (1..=u32::MAX).map(|n| format!("{prefix}-{n}")).find(|id| !taken.contains(id.as_str())).ok_or_else(|| refusal("nest2d.id.taken", "no free id"));
    }
    if ids.any(|id| id == requested) {
        return Err(refusal("nest2d.id.taken", "the id is already in use"));
    }
    Ok(requested.to_string())
}

fn rectangle(width: f64, height: f64) -> Nest2dContour {
    Nest2dContour { start: [0.0, 0.0], segments: [[width, 0.0], [width, height], [0.0, height]].into_iter().map(|to| Nest2dSegment::Line(Nest2dLineSegment { to })).collect() }
}

fn inventory_create_quantity(quantity: u64, locale: Option<Locale>) -> Result<u32, Fault> {
    u32::try_from(quantity).ok().filter(|count| *count > 0).ok_or_else(|| {
        let en = "Enter a quantity from 1 to 4,294,967,295.";
        let de = "Geben Sie eine Anzahl zwischen 1 und 4.294.967.295 ein.";
        let message = locale.map_or_else(|| format!("{en} / {de}"), |locale| semio_plugin::surface_name(locale, en, de).to_string());
        refusal("nest2d.value.invalid", message)
    })
}

fn new_part(id: String, label: Option<String>, width: f64, height: f64, quantity: u32) -> Result<Nest2dMutation, Fault> {
    let part = Nest2dPart { id, label: label.filter(|label| !label.is_empty()), outline: rectangle(width, height), holes: Vec::new(), quantity, priority: 0, value: 0.0, orientation: Nest2dOrientation::Step(Nest2dStepOrientation { degrees: 90.0 }), mirrorable: false, grain_degrees: None, material: None, thickness: None, spacing: None, allowed_stock_ids: Vec::new(), group: None, minimum_grade: None };
    validate_part(&part).map_err(refused)?;
    Ok(Nest2dMutation::CreatePart(CreatePart { part, placements: Vec::new(), reservations: Vec::new(), counterpart_sources: Vec::new() }))
}

fn new_stock(id: String, label: Option<String>, width: f64, height: f64, quantity: u32, cost: f64) -> Result<Nest2dMutation, Fault> {
    let stock = Nest2dStock { label: label.filter(|label| !label.is_empty()), id, outline: Nest2dStockOutline::Rectangle(Nest2dRectangle { width, height }), holes: Vec::new(), zones: Vec::new(), quantity, cost, material: None, thickness: None, grain_degrees: None, remnant: false, margin: Nest2dMargin { left: 0.0, right: 0.0, top: 0.0, bottom: 0.0 } };
    validate_stock(&stock).map_err(refused)?;
    Ok(Nest2dMutation::CreateStock(CreateStock { stock, placements: Vec::new(), counterpart_sources: Vec::new() }))
}

fn linear_vertex_edit(value: &str) -> Result<(u32, [f64; 2]), Fault> {
    let mut fields = value.split(',');
    let index = number::<u32>(fields.next().unwrap_or(""))?.checked_sub(1).ok_or_else(|| refusal("nest2d.value.invalid", "unknown linear vertex"))?;
    let point = [finite(fields.next().unwrap_or(""))?, finite(fields.next().unwrap_or(""))?];
    if fields.next().is_some() { return Err(refusal("nest2d.value.invalid", "a vertex requires number,x,y")); }
    Ok((index, point))
}

fn changed_rules(mut rules: Nest2dRules, field: &str, value: &str) -> Result<Nest2dRules, Fault> {
    match field {
        "spacing" => rules.spacing = finite(value)?,
        "kerf" => rules.kerf = finite(value)?,
        "objective" => rules.objective = Nest2dObjective::from_token(value).ok_or_else(|| refusal("nest2d.value.invalid", "unknown objective"))?,
        "startCorner" => rules.start_corner = Nest2dCorner::from_token(value).ok_or_else(|| refusal("nest2d.value.invalid", "unknown corner"))?,
        "partInHole" => rules.part_in_hole = flag(value)?,
        "commonLine" => rules.common_line = flag(value)?,
        "guillotine" => rules.guillotine = flag(value)?,
        "seed" => rules.seed = number(value)?,
        "workLimit" => rules.work_limit = optional_text(value).as_deref().map(number).transpose()?,
        "searchLanes" => rules.search_lanes = optional_text(value).as_deref().map(number).transpose()?,
        "curveTolerance" => rules.curve_tolerance = optional_number(value)?,
        "linearEnabled" => rules.linear = if flag(value)? { Some(rules.linear.unwrap_or(Nest2dLinearSnapshot { priority: Default::default(), curve: vec![[0.0, 0.0], [1000.0, 0.0]], elements: Vec::new(), gap: 0.0 })) } else { None },
        "linearGap" => rules.linear.as_mut().ok_or_else(|| refusal("nest2d.value.invalid", "linear mode is disabled"))?.gap = finite(value)?,
        "linearPriority" => {
            let priority = Nest2dLinearPriority::from_token(value).ok_or_else(|| refusal("nest2d.value.invalid", "unknown Curve processing order / Unbekannte Sortierreihenfolge für die Kurve"))?;
            rules.linear.as_mut().ok_or_else(|| refusal("nest2d.value.invalid", "Curve mode is disabled / Kurvenmodus ist deaktiviert"))?.priority = priority;
        }
        "linearVertex" => {
            let (index, point) = linear_vertex_edit(value)?;
            let plan = rules.linear.as_mut().ok_or_else(|| refusal("nest2d.value.invalid", "linear mode is disabled"))?;
            *plan.curve.get_mut(index as usize).ok_or_else(|| refusal("nest2d.value.invalid", "unknown linear vertex"))? = point;
        }
        "linearCurve" => {
            let mut curve = Vec::new();
            for point in value.split(';') {
                let mut coordinates = point.split(',');
                let x = finite(coordinates.next().unwrap_or(""))?;
                let y = finite(coordinates.next().unwrap_or(""))?;
                if coordinates.next().is_some() { return Err(refusal("nest2d.value.invalid", "a point requires x,y")); }
                curve.push([x, y]);
            }
            rules.linear.as_mut().ok_or_else(|| refusal("nest2d.value.invalid", "linear mode is disabled"))?.curve = curve;
        }
        field if field.starts_with("linearGroup") => {
            let (property, id) = field.strip_prefix("linearGroup").unwrap().split_once(':').ok_or_else(|| refusal("nest2d.value.invalid", "missing linear group"))?;
            let plan = rules.linear.as_mut().ok_or_else(|| refusal("nest2d.value.invalid", "linear mode is disabled"))?;
            let mut indices: Vec<_> = plan.elements.iter().enumerate().filter(|(_, element)| element.part_id == id).map(|(index, _)| index).collect();
            if indices.is_empty() { return Err(refusal("nest2d.value.invalid", "unknown linear group")); }
            if property == "Quantity" {
                let quantity: usize = number(value)?;
                if quantity > 20_000 || plan.elements.len() - indices.len() + quantity > 20_000 { return Err(refusal("nest2d.value.invalid", "too many linear segments")); }
                indices.sort_by_key(|&index| plan.elements[index].copy);
                let template = plan.elements[indices[0]].clone();
                let mut copies: std::collections::BTreeSet<u32> = indices.iter().map(|&index| plan.elements[index].copy).collect();
                if quantity < indices.len() {
                    let removed: std::collections::BTreeSet<_> = indices[quantity..].iter().map(|&index| plan.elements[index].copy).collect();
                    plan.elements.retain(|element| element.part_id != id || !removed.contains(&element.copy));
                } else {
                    let mut copy = 0;
                    for _ in indices.len()..quantity {
                        while copies.contains(&copy) { copy += 1; }
                        copies.insert(copy);
                        let mut element = template.clone();
                        element.copy = copy;
                        element.pinned_distance = None;
                        plan.elements.push(element);
                    }
                }
            } else {
                let coordinate = finite(value)?;
                for index in indices {
                    let element = &mut plan.elements[index];
                    match property {
                        "StartX" => element.start[0] = coordinate,
                        "StartY" => element.start[1] = coordinate,
                        "EndX" => element.end[0] = coordinate,
                        "EndY" => element.end[1] = coordinate,
                        _ => return Err(refusal("nest2d.value.invalid", "unknown linear group field")),
                    }
                }
            }
        }
        "linearElements" => {
            let plan = rules.linear.as_mut().ok_or_else(|| refusal("nest2d.value.invalid", "linear mode is disabled"))?;
            let pins: BTreeMap<_, _> = plan.elements.iter().filter_map(|row| row.pinned_distance.map(|distance| ((row.part_id.as_str(), row.copy), distance))).collect();
            let mut elements = Vec::new();
            for row in value.split(';').filter(|row| !row.trim().is_empty()) {
                let mut fields = row.split(',').map(str::trim);
                let id = fields.next().filter(|id| !id.is_empty()).ok_or_else(|| refusal("nest2d.value.invalid", "an element requires part,copy,x1,y1,x2,y2"))?;
                let copy = number(fields.next().unwrap_or(""))?;
                let start = [finite(fields.next().unwrap_or(""))?, finite(fields.next().unwrap_or(""))?];
                let end = [finite(fields.next().unwrap_or(""))?, finite(fields.next().unwrap_or(""))?];
                if fields.next().is_some() { return Err(refusal("nest2d.value.invalid", "an element requires part,copy,x1,y1,x2,y2")); }
                elements.push(Nest2dLinearElement { part_id: id.into(), copy, start, end, pinned_distance: pins.get(&(id, copy)).copied() });
            }
            plan.elements = elements;
        }
        _ => return Err(refusal("nest2d.value.invalid", format!("there is no rule '{field}'"))),
    }
    validate_rules(&rules).map_err(refused)?;
    Ok(rules)
}

/// 🕹️ Writes `ids` into the one selection through the framework's interaction verb.
pub fn select_effect(ids: &[String], merge: &str) -> semio_framework::kernel::Effect {
    let text = |value: &str| semio_framework_pack_json::Value::String(value.into());
    let targets: Vec<semio_framework_pack_json::Value> = ids.iter().map(|id| semio_framework_pack_json::object([("granularity".into(), text(panels::artifact::granularity(id))), ("id".into(), text(id))])).collect();
    let args = semio_framework_pack_json::object([("domainId".into(), text(DOMAIN)), ("targets".into(), text(&semio_framework_pack_json::to_string(&semio_framework_pack_json::array(targets)))), ("merge".into(), text(merge)), ("method".into(), text("pick"))]);
    semio_framework::kernel::Effect::DispatchAction { req: semio_plugin::RequestId(0), action: semio_plugin::INTERACTION_SELECT_ACTION_ID.into(), args: Some(semio_framework_pack_json::to_dsl_value(&args)), delay_ms: 0 }
}

fn hover_effect(id: &str) -> semio_framework::kernel::Effect {
    let text = |value: &str| semio_framework_pack_json::Value::String(value.into());
    let targets = if id.is_empty() { Vec::new() } else { vec![semio_framework_pack_json::object([("granularity".into(), text(panels::artifact::granularity(id))), ("id".into(), text(id))])] };
    let args = semio_framework_pack_json::object([("domainId".into(), text(DOMAIN)), ("channel".into(), text("pointer")), ("targets".into(), text(&semio_framework_pack_json::to_string(&semio_framework_pack_json::array(targets))))]);
    semio_framework::kernel::Effect::DispatchAction { req: semio_plugin::RequestId(0), action: semio_plugin::INTERACTION_HOVER_ACTION_ID.into(), args: Some(semio_framework_pack_json::to_dsl_value(&args)), delay_ms: 0 }
}

fn download(filename: &str, mime: &str, data: String) -> Outcome {
    Outcome::effect(semio_framework::kernel::Effect::DownloadMediaExport { filename: filename.into(), mime_type: mime.into(), data, encoding: None })
}

fn gesture(next: SetGesture) -> Vec<Nest2dTransientMutation> {
    vec![Nest2dTransientMutation::SetGesture(next)]
}

fn resting() -> SetGesture {
    SetGesture { drag_keys: Vec::new(), drag_linear_base: Vec::new(), drag_linear_distances: Vec::new(), drag_from: Vec::new(), drag_to: Vec::new(), measure: Vec::new(), turn: Vec::new(), drop: Vec::new() }
}

pub(super) fn held_projection(document: &Nest2dSnapshot, transient: &Nest2dTransient) -> Option<scene::Projection> {
    scene::restore_projection(document, &transient.projection_stock, &transient.projection_copy, &transient.projection_fit, &transient.projection_offsets)
}

pub(super) fn displayed_document<'a>(base: &'a Nest2dSnapshot, preview: &[Nest2dPlacement]) -> std::borrow::Cow<'a, Nest2dSnapshot> {
    scene::with_preview(base, preview, &Default::default())
}

impl Session<'_> {
    pub(super) fn displayed_document(&self) -> std::borrow::Cow<'_, Nest2dSnapshot> {
        displayed_document(self.document, self.preview)
    }

    fn displayed_rows(&self) -> std::borrow::Cow<'_, [Nest2dPlacement]> {
        scene::preview_placements(self.document, self.preview, &Default::default(), &Default::default())
    }

    fn pick_rows(&self) -> std::borrow::Cow<'_, [Nest2dPlacement]> {
        let held = self.held_reservations.iter().cloned().collect();
        scene::preview_placements(self.document, self.preview, &Default::default(), &held)
    }

    fn pin_rows(&self, pinned: bool) -> std::borrow::Cow<'_, [Nest2dPlacement]> {
        if pinned {
            scene::preview_placements(self.document, self.preview, &Default::default(), &Default::default())
        } else {
            std::borrow::Cow::Borrowed(&self.document.placements)
        }
    }

    fn set_pinned(&self, ids: &[String], pinned: bool) -> Vec<Nest2dMutation> {
        operations::pin_copies(self.document, &self.pin_rows(pinned), ids, pinned)
    }

    fn set_all_pinned(&self, pinned: bool) -> Vec<Nest2dMutation> {
        let rows = self.pin_rows(pinned);
        let ids = rows.iter().filter(|row| row.pinned != pinned).map(|row| operations::instance_target(&row.key()))
            .chain(self.document.waiting_reservations.iter().filter(|_| !pinned).map(operations::instance_target))
            .collect::<Vec<_>>();
        operations::pin_copies(self.document, &rows, &ids, pinned)
    }

    pub(super) fn projection(&self) -> scene::Projection {
        held_projection(self.document, self.transient).unwrap_or_else(|| {
            if self.held_reservations.is_empty() { return scene::project(self.document, self.preview); }
            let held = self.held_reservations.iter().cloned().collect();
            let displayed = scene::with_preview_reserved(self.document, self.preview, &Default::default(), &held);
            scene::project(&displayed, &[])
        })
    }

    fn hold_projection(&self, outcome: &mut Outcome, projection: &scene::Projection) {
        if self.transient.projection_fit.is_empty() {
            outcome.transient.push(Nest2dTransientMutation::SetProjection(SetProjection {
                projection_stock: projection.sheets.iter().map(|sheet| self.document.stock[sheet.stock].id.clone()).collect(),
                projection_copy: projection.sheets.iter().map(|sheet| sheet.copy).collect(),
                projection_fit: vec![projection.fit.scale, projection.fit.offset[0], projection.fit.offset[1]],
                projection_offsets: projection.sheets.iter().flat_map(|sheet| sheet.offset).collect(),
            }));
        }
    }
}

/// 🫳️ The part a drag out of the parts window carries.
#[derive(semio_framework_value_derive::FromValue)]
#[value(rename_all = "camelCase")]
struct PartDrag {
    part_id: String,
    #[value(default)]
    copy: Option<String>,
}

fn dropped_at(config: &Nest2dConfig, fit: scene::Fit, screen: [f64; 2], size: [f64; 2]) -> [f64; 2] {
    let zoom = if config.camera_zoom > 0.0 { config.camera_zoom } else { 1.0 };
    fit.layout([(screen[0] - size[0] / 2.0) / zoom + config.camera_x, (screen[1] - size[1] / 2.0) / zoom + config.camera_y])
}

fn turn_pressed(session: &Session<'_>, shapes: &[scene::Shape], selected_rows: &[Nest2dPlacement], fit: scene::Fit, point: [f64; 2]) -> Option<Outcome> {
    let selected = session.selection.iter().filter_map(|id| operations::parse_instance(id)).collect();
    let handle = scene::rotate_handle(shapes, &selected, fit.scale)?;
    if (point[0] - handle.knob[0]).hypot(point[1] - handle.knob[1]) * fit.scale > scene::HANDLE_REACH {
        return None;
    }
    let keys: Vec<String> = selected_rows.iter().map(|placement| operations::instance_target(&placement.key())).collect();
    Some(Outcome {
        presence: vec![Nest2dPresenceMutation::SetHeld { keys: keys.clone() }],
        transient: gesture(SetGesture { drag_keys: keys, drag_from: point.to_vec(), drag_to: point.to_vec(), turn: handle.pivot.to_vec(), ..resting() }),
        ..Outcome::default()
    })
}

fn stretches(tool: &str) -> bool {
    [tools::measure::TOOL_ID, tools::add_part::TOOL_ID, tools::add_stock::TOOL_ID].contains(&tool)
}

/// ➕️ What a released add tool creates: a sheet or a part as large as the drag, the command's default size for a click; a part's first copy lands where the drag started.
fn created(session: &Session<'_>, sheets: &[scene::Sheet], from: [f64; 2], to: [f64; 2]) -> Result<Vec<Nest2dMutation>, Fault> {
    let document = session.document;
    let drawn = [(to[0] - from[0]).abs().round(), (to[1] - from[1]).abs().round()];
    let size = |fallback: [f64; 2]| if drawn[0] >= 1.0 && drawn[1] >= 1.0 { drawn } else { fallback };
    if session.config.active_tool == tools::add_stock::TOOL_ID {
        let id = fresh_id("", "stock", document.stock.iter().map(|row| row.id.as_str()))?;
        let [width, height] = size([1000.0, 500.0]);
        return Ok(vec![new_stock(id, None, width, height, 1, 0.0)?]);
    }
    let id = fresh_id("", "part", document.parts.iter().map(|row| row.id.as_str()))?;
    let [width, height] = size([100.0, 100.0]);
    let create = new_part(id.clone(), None, width, height, 1)?;
    let mut next = document.clone();
    if let Nest2dMutation::CreatePart(CreatePart { part, .. }) = &create {
        next.parts.push(part.clone());
    }
    let at = if drawn[0] >= 1.0 && drawn[1] >= 1.0 { [from[0].min(to[0]) + width / 2.0, from[1].min(to[1]) + height / 2.0] } else { from };
    let mut mutations = vec![create];
    mutations.extend(operations::place_part(&next, sheets, &id, at, session.config.pin_on_drop, session.config.snapping));
    Ok(mutations)
}

pub(super) use crate::scene::linear_preview as linear_frame;

pub(super) fn linear_command_preview<'a>(run: &'a tools::nest::Nest2dRunView, command: &Nest2dEditorCommand) -> Option<&'a Nest2dLinearResult> {
    match command {
        Nest2dEditorCommand::CanvasPointerDown { .. } | Nest2dEditorCommand::CanvasPointerMove { .. }
        | Nest2dEditorCommand::CanvasPointerUp { cancelled: false, .. } => run.linear_for_display(),
        _ => run.linear.as_ref(),
    }
}

fn linear_distance_index(result: &Nest2dLinearResult) -> BTreeMap<(&str, u32), f64> {
    result.placements.iter().map(|row| ((row.instance.part_id.as_str(), row.instance.copy), row.distance)).collect()
}

fn linear_key(id: &str) -> Option<(&str, u32)> {
    scene::interaction::parse_linear(id)
}

fn linear_pin(session: &Session<'_>, ids: &[String], pinned: bool) -> Result<Vec<Nest2dMutation>, Fault> {
    if pinned && session.linear_provisional { return Ok(Vec::new()); }
    let document = session.document;
    let Some(plan) = document.rules.linear.as_ref() else { return Ok(Vec::new()) };
    let keys: BTreeSet<_> = ids.iter().filter_map(|id| linear_key(id)).collect();
    if keys.is_empty() { return Ok(Vec::new()); }
    let frame = if pinned { linear_frame(document, session.linear) } else { None };
    let distances: BTreeMap<_, _> = frame.iter().flat_map(|frame| &frame.placements)
        .map(|row| ((row.instance.part_id.as_str(), row.instance.copy), row.distance))
        .filter(|(key, _)| keys.contains(key)).collect();
    if pinned && distances.is_empty() { return Ok(Vec::new()); }
    let changes = plan.elements.iter().filter_map(|element| {
        let key = (element.part_id.as_str(), element.copy);
        if !keys.contains(&key) { return None; }
        let replacement = if pinned { distances.get(&key).copied().or(element.pinned_distance) } else { None };
        (element.pinned_distance != replacement).then(|| crate::schema::mutations::change_linear::LinearPinChange { expected: element.clone(), replacement })
    }).collect::<Vec<_>>();
    if changes.is_empty() { return Ok(Vec::new()); }
    let expected_curve = changes.iter().any(|change| change.replacement.is_some()).then(|| crate::schema::snapshot::linear_curve_identity(&plan.curve));
    let edit = crate::schema::mutations::change_linear::SetLinearPins { changes, expected_curve };
    edit.successor::<Nest2dMutation>(document).map_err(refused)?;
    Ok(vec![Nest2dMutation::SetLinearPins(edit)])
}

pub(super) use operations::linear::{linear_base, linear_drag_base, linear_drag_begin, linear_drag_leaf, staged_tolerance};
#[cfg(test)]
use operations::linear::linear_drag;

fn move_linear(session: &Session<'_>, keys: &[String], delta: [f64; 2]) -> Vec<Nest2dMutation> {
    let document = session.document;
    let base = linear_base(document, keys);
    if base.is_empty() { return Vec::new(); }
    let distances = if matches!(keys, [key] if key == "linear:target") {
        Vec::new()
    } else {
        let Some(frame) = linear_frame(document, session.linear) else { return Vec::new() };
        let index = linear_distance_index(&frame);
        let Some(distances) = keys.iter().map(|id| index.get(&linear_key(id)?).copied()).collect::<Option<Vec<_>>>() else { return Vec::new() };
        distances
    };
    linear_drag_leaf(document, keys, &base, &distances, [0.0, 0.0], delta).into_iter().collect()
}

pub(super) use operations::stock::{stock_resize, stock_resize_leaf};

fn stock_outline_point_hit(session: &Session<'_>, projection: &scene::Projection, point: [f64; 2]) -> Option<String> {
    if stretches(&session.config.active_tool) || session.config.active_tool == tools::pin::TOOL_ID { return None; }
    scene::stock_outline_point_hit(session.document, projection, session.selection.iter().map(String::as_str), point)
}

fn stock_resize_pressed(session: &Session<'_>, projection: &scene::Projection, point: [f64; 2]) -> Option<Outcome> {
    for sheet in projection.sheets.iter().rev() {
        let stock = session.document.stock.get(sheet.stock)?;
        if !session.selection.contains(&format!("stock:{}", stock.id)) { continue; }
        let Nest2dStockOutline::Rectangle(size) = &stock.outline else { continue };
        for (axis, handle) in scene::stock_handles(sheet) {
            if (point[0] - handle[0]).hypot(point[1] - handle[1]) * projection.fit.scale <= scene::HANDLE_REACH {
                return Some(Outcome {
                    presence: vec![Nest2dPresenceMutation::SetHeld { keys: vec![format!("stock:{}", stock.id)] }],
                    transient: gesture(SetGesture { drag_keys: vec![format!("stock-resize:{axis}:{}", stock.id)], drag_linear_base: vec![size.width.to_string(), size.height.to_string()], drag_from: point.to_vec(), drag_to: point.to_vec(), ..resting() }),
                    ..Outcome::default()
                });
            }
        }
    }
    None
}

fn linear_edit_vertex(session: &Session<'_>, curve: &[[f64; 2]], point: [f64; 2], scale: f64) -> Option<usize> {
    if session.config.active_tool != tools::transform::TOOL_ID { return None; }
    let reach = 8.0 / scale;
    if scene::linear_target_grip(curve, scale).is_some_and(|grip| scene::linear_vertex_hit(&[grip], point, reach).is_some()) {
        return Some(0);
    }
    session.selection.iter().any(|id| id == "linear:target").then(|| scene::linear_vertex_hit(curve, point, reach)).flatten()
}

fn linear_target_move_hit(session: &Session<'_>, curve: &[[f64; 2]], point: [f64; 2], scale: f64) -> bool {
    session.config.active_tool == tools::transform::TOOL_ID && scene::linear_target_move_grip(curve, scale)
        .is_some_and(|grip| scene::linear_vertex_hit(&[grip], point, 8.0 / scale).is_some())
}

fn linear_target_pressed(session: &Session<'_>, key: String, point: [f64; 2]) -> Outcome {
    let targets = vec!["linear:target".into()];
    let drag_keys = vec![key];
    let drag_linear_base = linear_base(session.document, &drag_keys);
    Outcome {
        emit: Emit::effect(select_effect(&targets, "replace")),
        transient: gesture(SetGesture {
            drag_keys,
            drag_linear_base,
            drag_from: point.to_vec(),
            drag_to: point.to_vec(),
            ..resting()
        }),
        presence: vec![Nest2dPresenceMutation::SetHeld { keys: targets }],
        ..Outcome::default()
    }
}

fn pressed(session: &Session<'_>, projection: &scene::Projection, at: [f64; 2], shift: bool, command: bool) -> Outcome {
    let point = projection.fit.layout(at);
    if stretches(&session.config.active_tool) {
        return Outcome { transient: gesture(SetGesture { measure: vec![point[0], point[1]], ..resting() }), ..Outcome::default() };
    }
    if let Some(plan) = &session.document.rules.linear {
        let vertex = linear_edit_vertex(session, &plan.curve, point, projection.fit.scale);
        let move_grip = linear_target_move_hit(session, &plan.curve, point, projection.fit.scale);
        if !shift && !command {
            if move_grip { return linear_target_pressed(session, "linear:target".into(), point); }
            if let Some(vertex) = vertex { return linear_target_pressed(session, format!("linear:vertex:{vertex}"), point); }
        }
        let frame = linear_frame(session.document, session.linear);
        let staged_hit = scene::staging::marker_at(plan, frame.as_deref(), &session.selection.iter().cloned().collect(), None, point, 4.0 / projection.fit.scale);
        let target = (move_grip || vertex.is_some()).then(|| "linear:target".to_string()).or_else(|| staged_hit.clone())
            .or_else(|| scene::linear_hit(session.document, frame.as_deref(), point, 8.0 / projection.fit.scale));
        let merge = match (shift, command) { (true, true) => "invertive", (true, false) => "additive", (false, true) => "subtractive", (false, false) => "replace" };
        if !shift && !command && target.as_deref() == Some("linear:target") && session.config.active_tool == tools::transform::TOOL_ID {
            return linear_target_pressed(session, "linear:target".into(), point);
        }
        let ids: Vec<_> = target.into_iter().collect();
        let held = ids.first().is_some_and(|id| session.selection.contains(id));
        let pointer_anchor = session.linear_provisional || staged_hit.is_some();
        let drag = !command
            && session.config.active_tool != tools::pin::TOOL_ID && ids.first().is_some_and(|id| id != "linear:target");
        let mut keys = ids.clone();
        if drag && held && !pointer_anchor {
            keys.extend(session.selection.iter().filter(|id| scene::interaction::parse_linear(id).is_some() && !ids.contains(id)).cloned());
        }
        let emit = if held && !shift && !command { Emit::default() } else { Emit::effect(select_effect(&ids, merge)) };
        let mut distances = if drag && pointer_anchor { operations::linear::staged_distances(8.0 / projection.fit.scale) } else { Vec::new() };
        if let (true, false, Some(frame)) = (drag, pointer_anchor, frame.as_deref()) {
            let index = linear_distance_index(frame);
            keys.retain(|id| {
                let Some(distance) = linear_key(id).and_then(|key| index.get(&key)) else { return false };
                distances.push(*distance);
                true
            });
        }
        let drag_linear_base = if distances.is_empty() { Vec::new() } else { linear_base(session.document, &keys) };
        let drag = !drag_linear_base.is_empty();
        return Outcome { emit, presence: if drag { vec![Nest2dPresenceMutation::SetHeld { keys: keys.clone() }] } else { Vec::new() }, transient: gesture(if drag { SetGesture { drag_keys: keys, drag_linear_base, drag_linear_distances: distances, drag_from: point.to_vec(), drag_to: point.to_vec(), ..resting() } } else { resting() }), ..Outcome::default() };
    }
    if !shift && !command && session.config.active_tool != tools::pin::TOOL_ID {
        if let Some(outcome) = stock_resize_pressed(session, projection, point) { return outcome; }
    }
    let merge = match (shift, command) {
        (true, true) => "invertive",
        (true, false) => "additive",
        (false, true) => "subtractive",
        (false, false) => "replace",
    };
    if let Some(target) = stock_outline_point_hit(session, projection, point) {
        let drag = (!shift && !command).then(|| operations::stock::capture_outline_drag(session.document, &projection.sheets, &target, point)).flatten();
        let held = drag.as_ref().map(|_| Nest2dPresenceMutation::SetHeld { keys: vec![target.clone()] });
        return Outcome {
            transient: gesture(drag.map_or_else(resting, |drag| SetGesture { drag_keys: vec![drag.gesture_target()], drag_linear_base: drag.gesture_base(), drag_from: point.to_vec(), drag_to: point.to_vec(), ..resting() })),
            presence: held.into_iter().collect(),
            ..Outcome::effect(select_effect(&[target], merge))
        };
    }
    if let Some(stock) = scene::stock_heading_hit(session.document, projection, point) {
        return Outcome { transient: gesture(resting()), ..Outcome::effect(select_effect(&[stock], merge)) };
    }
    let pinning = session.config.active_tool == tools::pin::TOOL_ID;
    let displayed = session.pick_rows();
    if !shift && !command && !pinning && !session.selection.is_empty() {
        let editable = session.displayed_rows();
        let selected = operations::targets_in(&editable, session.selection);
        let shapes = scene::shapes_for_rows(session.document, &projection.sheets, &selected);
        if let Some(outcome) = turn_pressed(session, &shapes, &selected, projection.fit, point) { return outcome; }
    }
    let Some(placement) = scene::hit_placement(session.document, &projection.sheets, &displayed, point) else {
        let target = scene::sheet_hit(session.document, &projection.sheets, point).map(|sheet| format!("stock:{}", session.document.stock[sheet.stock].id));
        let picked = if let Some(target) = target { Outcome::effect(select_effect(&[target], merge)) } else if shift || command || session.selection.is_empty() { Outcome::default() } else { Outcome::effect(select_effect(&[], "replace")) };
        return Outcome { transient: gesture(resting()), ..picked };
    };
    let id = operations::instance_target(&placement.key());
    if session.held_reservations.contains(&placement.key()) {
        return Outcome { emit: Emit::effect(select_effect(std::slice::from_ref(&id), merge)), transient: gesture(resting()), ..Outcome::default() };
    }
    if pinning {
        return Outcome { emit: Emit::effect(select_effect(std::slice::from_ref(&id), "replace")), transient: gesture(resting()), ..Outcome::default() };
    }
    let held = session.selection.contains(&id);
    let keys = if held && !command { operations::targets_in(&displayed, session.selection).iter().map(|placement| operations::instance_target(&placement.key())).collect() } else { vec![id.clone()] };
    let emit = if held && !shift && !command { Emit::default() } else { Emit::effect(select_effect(std::slice::from_ref(&id), merge)) };
    Outcome {
        emit,
        presence: if command { Vec::new() } else { vec![Nest2dPresenceMutation::SetHeld { keys: keys.clone() }] },
        transient: gesture(if command { resting() } else { SetGesture { drag_keys: keys, drag_from: vec![point[0], point[1]], drag_to: vec![point[0], point[1]], ..resting() } }),
    }
}

fn moved(session: &Session<'_>, at: [f64; 2]) -> Outcome {
    let transient = session.transient;
    if transient.drag_keys.is_empty() && (!stretches(&session.config.active_tool) || transient.measure.len() < 2) {
        let projection = session.projection();
        let point = projection.fit.layout(at);
        let hovered = if let Some(plan) = &session.document.rules.linear {
            let frame = linear_frame(session.document, session.linear);
            (linear_target_move_hit(session, &plan.curve, point, projection.fit.scale)
                || linear_edit_vertex(session, &plan.curve, point, projection.fit.scale).is_some()).then(|| "linear:target".to_string())
                .or_else(|| scene::staging::marker_at(plan, frame.as_deref(), &session.selection.iter().cloned().collect(), None, point, 4.0 / projection.fit.scale))
                .or_else(|| scene::linear_hit(session.document, frame.as_deref(), point, 8.0 / projection.fit.scale))
        } else if let Some(stock) = stock_outline_point_hit(session, &projection, point)
            .or_else(|| scene::stock_heading_hit(session.document, &projection, point)) {
            Some(stock)
        } else {
            let displayed = session.pick_rows();
            scene::hit_placement(session.document, &projection.sheets, &displayed, point).map(|row| operations::instance_target(&row.key())).or_else(|| {
                scene::sheet_hit(session.document, &projection.sheets, point).map(|sheet| format!("stock:{}", session.document.stock[sheet.stock].id))
            })
        }.unwrap_or_default();
        return Outcome { emit: Emit::effect(hover_effect(&hovered)), presence: vec![Nest2dPresenceMutation::SetPointer { hovered, cursor: point.to_vec() }], ..Outcome::default() };
    }
    let fit = scene::Fit::from_frozen(&transient.projection_fit).unwrap_or_else(|| session.projection().fit);
    let point = fit.layout(at);
    let current = SetGesture { drag_keys: transient.drag_keys.clone(), drag_linear_base: transient.drag_linear_base.clone(), drag_linear_distances: transient.drag_linear_distances.clone(), drag_from: transient.drag_from.clone(), drag_to: transient.drag_to.clone(), measure: transient.measure.clone(), turn: transient.turn.clone(), drop: transient.drop.clone() };
    let next = if !current.drag_keys.is_empty() {
        SetGesture { drag_to: vec![point[0], point[1]], ..current }
    } else {
        SetGesture { measure: vec![current.measure[0], current.measure[1], point[0], point[1]], ..current }
    };
    Outcome { transient: gesture(next), presence: vec![Nest2dPresenceMutation::SetPointer { hovered: String::new(), cursor: vec![point[0], point[1]] }], ..Outcome::default() }
}

fn released(session: &Session<'_>, at: [f64; 2], cancelled: bool) -> Result<Outcome, Fault> {
    let transient = session.transient;
    let release = vec![Nest2dPresenceMutation::SetHeld { keys: Vec::new() }];
    if transient.drag_keys.first().is_some_and(|key| scene::contour_handles::parse_target_id(key).is_some()) {
        let mutations = match transient.drag_from.as_slice() {
            [x, y] if !cancelled => {
                let fit = scene::Fit::from_frozen(&transient.projection_fit).unwrap_or_else(|| session.projection().fit);
                let from = [*x, *y];
                let point = fit.layout(at);
                let moved = (point[0] - from[0]).hypot(point[1] - from[1]) * fit.scale >= 2.0;
                moved.then(|| operations::stock::outline_drag(&transient.drag_keys, &transient.drag_linear_base, from))
                    .flatten().and_then(|drag| drag.release(session.document, point)).map(Nest2dMutation::MoveStockAnchor).into_iter().collect()
            }
            _ => Vec::new(),
        };
        return Ok(Outcome { transient: gesture(resting()), presence: release, ..Outcome::document(mutations) });
    }
    let projection = session.projection();
    let point = projection.fit.layout(at);
    if [tools::add_part::TOOL_ID, tools::add_stock::TOOL_ID].contains(&session.config.active_tool.as_str()) {
        let mutations = match transient.measure.as_slice() {
            [ax, ay, ..] if !cancelled => created(session, &projection.sheets, [*ax, *ay], point)?,
            _ => Vec::new(),
        };
        return Ok(Outcome { transient: gesture(resting()), presence: release, ..Outcome::document(mutations) });
    }
    if let Some(plan) = session.document.rules.linear.as_ref().filter(|_| session.config.active_tool == tools::pin::TOOL_ID) {
        let mutations = if cancelled { Vec::new() } else {
            let frame = linear_frame(session.document, session.linear);
            let target = scene::staging::marker_at(plan, frame.as_deref(), &session.selection.iter().cloned().collect(), None, point, 4.0 / projection.fit.scale)
                .or_else(|| scene::linear_hit(session.document, frame.as_deref(), point, 8.0 / projection.fit.scale));
            if let Some(id) = target {
                if let Some(key) = linear_key(&id) {
                    let pinned = plan.elements.iter().any(|e| (e.part_id.as_str(), e.copy) == key && e.pinned_distance.is_some());
                    linear_pin(session, &[id], !pinned)?
                } else { Vec::new() }
            } else { Vec::new() }
        };
        return Ok(Outcome { transient: gesture(resting()), presence: release, ..Outcome::document(mutations) });
    }
    if session.config.active_tool == tools::pin::TOOL_ID {
        let displayed = session.displayed_rows();
        let toggled = (!cancelled).then(|| scene::hit_placement(session.document, &projection.sheets, &displayed, point)).flatten();
        let mutations = toggled.map_or_else(Vec::new, |row| {
            operations::pin_copies(session.document, &displayed, &[operations::instance_target(&row.key())], !row.pinned)
        });
        return Ok(Outcome { transient: gesture(resting()), presence: release, ..Outcome::document(mutations) });
    }
    if transient.drag_keys.is_empty() {
        let measure = match transient.measure.as_slice() {
            [ax, ay, ..] if !cancelled => vec![*ax, *ay, point[0], point[1]],
            _ => Vec::new(),
        };
        return Ok(Outcome { transient: gesture(SetGesture { measure, ..resting() }), ..Outcome::default() });
    }
    if let Some((pivot, from, _)) = transient.turning() {
        let displayed = session.displayed_document();
        let degrees = operations::turn_angle(&displayed, &transient.drag_keys, scene::turn_degrees(pivot, from, point), session.config.snapping);
        let mutations = if cancelled { Vec::new() } else { guard_transform(session.document, operations::turn(&displayed, &transient.drag_keys, degrees, session.config.pin_on_drop)) };
        return Ok(Outcome { transient: gesture(resting()), presence: release, ..Outcome::document(mutations) });
    }
    let from = match transient.drag_from.as_slice() {
        [x, y] => [*x, *y],
        _ => point,
    };
    let still = (point[0] - from[0]).hypot(point[1] - from[1]) * projection.fit.scale < 2.0;
    if transient.drag_keys.first().is_some_and(|key| key.starts_with("stock-resize:")) {
        let mutations = if cancelled || still { Vec::new() } else {
            stock_resize_leaf(session.document, &transient.drag_keys, &transient.drag_linear_base, from, point).into_iter().collect()
        };
        return Ok(Outcome { transient: gesture(resting()), presence: release, ..Outcome::document(mutations) });
    }
    if session.document.rules.linear.is_some() {
        let mutations = if cancelled || still { Vec::new() } else { linear_drag_leaf(session.document, &transient.drag_keys, &transient.drag_linear_base, &transient.drag_linear_distances, from, point).into_iter().collect() };
        return Ok(Outcome { transient: gesture(resting()), presence: release, ..Outcome::document(mutations) });
    }
    let mutations = if cancelled || still {
        Vec::new()
    } else {
        let displayed = session.displayed_document();
        let grabbed = operations::targets(&displayed, &transient.drag_keys);
        let intent = operations::DragIntent::Drop { pin: session.config.pin_on_drop, snap: session.config.snapping };
        let rows = operations::drag_positions_at(&displayed, &projection.sheets, &grabbed, from, point, intent);
        operations::guarded_moves(session.document, rows)
    };
    Ok(Outcome { transient: gesture(resting()), presence: release, ..Outcome::document(mutations) })
}

fn start_nest(session: &Session<'_>) -> Result<Outcome, Fault> {
    let window = session.window_id.ok_or_else(|| refusal("nest2d.window.missing", "a run starts from a window"))?;
    Ok(Outcome::effect(tools::nest::start_effect(window)))
}

fn fill_remaining(session: &Session<'_>) -> Result<Outcome, Fault> {
    let document = session.document;
    if let Some(plan) = &document.rules.linear {
        if let Some(run) = session.nest_run {
            let (code, en, de) = if run == tools::nest::RunKind::CurveFill {
                ("nest2d.fill.already-running", "Curve fill is already running.", "Das Füllen der Kurve läuft bereits.")
            } else {
                ("nest2d.fill.active-unavailable", "Finish or stop nesting before filling the curve.", "Beenden oder stoppen Sie das Nesting, bevor Sie die Kurve füllen.")
            };
            let message = session.locale.map_or_else(|| format!("{en} / {de}"), |locale| semio_plugin::surface_name(locale, en, de).to_string());
            return Err(refusal(code, message));
        }
        if document.linear_result.as_ref().is_some_and(|saved| {
            saved.result.unplaced.is_empty() && saved.source == crate::schema::snapshot::linear_source_identity(plan)
        }) {
            return Ok(Outcome::default());
        }
        let window = session.window_id.ok_or_else(|| refusal("nest2d.window.missing", "a run starts from a window"))?;
        return Ok(Outcome::effect(tools::nest::start_curve_fill(window)));
    }
    if session.nest_run == Some(tools::nest::RunKind::SheetFill) {
        let (en, de) = ("Sheet fill is already running.", "Das Füllen des Materials läuft bereits.");
        let message = session.locale.map_or_else(|| format!("{en} / {de}"), |locale| semio_plugin::surface_name(locale, en, de).to_string());
        return Err(refusal("nest2d.fill.sheet-already-running", message));
    }
    if let Some(window) = session.window_id.filter(|_| session.nest_run.is_none()) {
        return Ok(Outcome::effect(tools::nest::start_sheet_fill(window)));
    }
    Ok(Outcome::document(operations::fill_remaining(document, session.preview)
        .map_err(|error| refusal("nest2d.fill.refused", error.to_string()))?))
}

fn duplicate_linear(document: &Nest2dSnapshot, plan: &Nest2dLinearSnapshot, ids: &[String]) -> Result<Vec<Nest2dMutation>, Fault> {
    let selected: BTreeSet<_> = ids.iter().filter_map(|id| linear_key(id)).collect();
    let occupied: BTreeSet<_> = plan.elements.iter().map(|row| (row.part_id.as_str(), row.copy)).collect();
    let mut next = BTreeMap::<&str, u32>::new();
    let mut added = Vec::new();
    for row in plan.elements.iter().filter(|row| selected.contains(&(row.part_id.as_str(), row.copy))) {
        let copy = next.entry(row.part_id.as_str()).or_default();
        while occupied.contains(&(row.part_id.as_str(), *copy)) { *copy += 1; }
        added.push(Nest2dLinearElement { copy: *copy, pinned_distance: None, ..row.clone() });
        *copy += 1;
    }
    if added.is_empty() { return Ok(Vec::new()); }
    let mut replacement = plan.clone();
    replacement.elements.extend(added);
    validate_linear(&replacement).map_err(refused)?;
    Ok(operations::change_linear(document, Some(replacement)))
}

/// 🛠️ The settings under the tool the shell has armed: the tool bar is view state of the host, so it outranks the stored tool; a tool without a canvas gesture of its own keeps moving and rotating.
pub fn armed(config: &Nest2dConfig, tool: Option<&str>) -> Nest2dConfig {
    let active_tool = match tool {
        Some("measure") => tools::measure::TOOL_ID,
        Some("pin") => tools::pin::TOOL_ID,
        Some("add-part") => tools::add_part::TOOL_ID,
        Some("add-stock") => tools::add_stock::TOOL_ID,
        Some(_) => tools::transform::TOOL_ID,
        None => return config.clone(),
    };
    Nest2dConfig { active_tool: active_tool.into(), ..config.clone() }
}

fn guard_solver_rule_draft(rules: &Nest2dRules, field: &str, expected: Option<&str>, locale: Option<Locale>) -> Result<(), Fault> {
    match field {
        "seed" => guard_input_baseline(Some(rules.seed), expected, locale),
        "workLimit" => guard_input_baseline(rules.work_limit, expected, locale),
        "searchLanes" => guard_input_baseline(rules.search_lanes, expected, locale),
        "curveTolerance" => guard_input_baseline(rules.curve_tolerance, expected, locale),
        _ => Ok(()),
    }
}

fn guard_input_baseline<T: std::str::FromStr + PartialEq>(current: Option<T>, expected: Option<&str>, locale: Option<Locale>) -> Result<(), Fault> {
    let Some(expected) = expected else { return Ok(()) };
    let expected = (!expected.is_empty()).then(|| number::<T>(expected)).transpose()?;
    if expected != current { return Err(draft_conflict(locale)); }
    Ok(())
}

fn part_pinned(locale: Option<Locale>) -> Fault {
    let (en, de) = ("Unpin the affected copies before removing them.", "Lösen Sie die Fixierung der betroffenen Exemplare, bevor Sie diese entfernen.");
    let message = locale.map_or_else(|| format!("{en} / {de}"), |locale| semio_plugin::surface_name(locale, en, de).to_string());
    refusal("nest2d.part.pinned", message)
}

fn draft_conflict(locale: Option<Locale>) -> Fault {
    let message = locale.map_or("This field changed during the edit. / Dieses Feld wurde während der Bearbeitung geändert.", |locale|
        semio_plugin::surface_name(locale, "This field changed during the edit.", "Dieses Feld wurde während der Bearbeitung geändert."));
    refusal("nest2d.document.invalid", message)
}

/// ✏️ Runs one command.
pub fn dispatch(command: &Nest2dEditorCommand, session: &Session<'_>) -> Result<Outcome, Fault> {
    use Nest2dEditorCommand as C;
    let document = session.document;
    let selection = session.selection;
    let config = session.config;
    let settings = |pin_on_drop: bool, snapping: bool, show_labels: bool, active_tool: String| Outcome { emit: Emit::config(vec![Nest2dConfigMutation::ChangeSettings(ChangeSettings { pin_on_drop, snapping, show_labels, active_tool })]), ..Outcome::default() };
    let mut outcome = match command {
        C::AddPart { id, label, width, height, quantity } => {
            let quantity = inventory_create_quantity(*quantity, session.locale)?;
            let id = fresh_id(id, "part", document.parts.iter().map(|row| row.id.as_str()))?;
            Outcome::document(vec![new_part(id, label.clone(), *width, *height, quantity)?])
        }
        C::DeletePart { id } => {
            let edit = DeletePart::from_snapshot(document, part_id(document, id, selection)?).map_err(refused)?;
            if edit.expected_placements.as_ref().is_some_and(|rows| rows.iter().any(|row| row.pinned)) || edit.expected_reservations.as_ref().is_some_and(|rows| !rows.is_empty()) {
                return Err(part_pinned(session.locale));
            }
            Outcome::document(vec![Nest2dMutation::DeletePart(edit)])
        },
        C::ChangePart { id, field, value, expected_value } if field == "quantity" => {
            let id = part_id(document, id, selection)?;
            if let Some(expected) = expected_value.as_deref() {
                let current = crate::schema::snapshot::part(document, &id).ok_or_else(|| refusal("nest2d.part.unknown", "no such part"))?;
                guard_input_baseline(Some(current.quantity), Some(expected), session.locale)?;
            }
            let edit = crate::schema::mutations::set_part_quantity::SetPartQuantity::from_snapshot(document, id, number(value)?).map_err(refused)?;
            if edit.as_ref().is_some_and(|edit| edit.expected_pruned.as_ref().is_some_and(|rows| rows.iter().any(|row| row.pinned)) || edit.expected_pruned_reservations.as_ref().is_some_and(|rows| !rows.is_empty())) {
                return Err(part_pinned(session.locale));
            }
            Outcome::document(edit.map(Nest2dMutation::SetPartQuantity).into_iter().collect())
        }
        C::ChangePart { id, field, value, .. } => {
            let id = part_id(document, id, selection)?;
            let Some(before) = document.parts.iter().find(|part| part.id == id) else { return Ok(Outcome::default()) };
            let part = changed_part(before.clone(), field, value)?;
            if field == "allowedStockIds" {
                let missing = part.allowed_stock_ids.iter().find(|candidate| {
                    !before.allowed_stock_ids.contains(candidate) && crate::schema::snapshot::stock(document, candidate).is_none()
                });
                if let Some(id) = missing {
                    return Err(refusal("nest2d.stock.unknown", format!("stock '{id}' does not exist")));
                }
            }
            let mutations = if part == *before { Vec::new() } else { ChangePart::between(before, &part, field).map(Nest2dMutation::ChangePart).into_iter().collect() };
            Outcome::document(mutations)
        }
        C::AddStock { id, label, width, height, quantity, cost } => {
            let quantity = inventory_create_quantity(*quantity, session.locale)?;
            let id = fresh_id(id, "stock", document.stock.iter().map(|row| row.id.as_str()))?;
            Outcome::document(vec![new_stock(id, label.clone(), *width, *height, quantity, *cost)?])
        }
        C::DeleteStock { id } => {
            let edit = DeleteStock::from_snapshot(document, stock_id(document, id, selection)?).map_err(refused)?;
            if edit.expected_placements.as_ref().is_some_and(|rows| rows.iter().any(|row| row.pinned)) {
                let message = session.locale.map_or("Unpin placements on this stock before deleting it. / Lösen Sie die Fixierung der Platzierungen auf diesem Material, bevor Sie es löschen.", |locale|
                    semio_plugin::surface_name(locale, "Unpin placements on this stock before deleting it.", "Lösen Sie die Fixierung der Platzierungen auf diesem Material, bevor Sie es löschen."));
                return Err(refusal("nest2d.stock.pinned", message));
            }
            Outcome::document(vec![Nest2dMutation::DeleteStock(edit)])
        },
        C::ChangeStock { id, field, value, expected_value } if field == "quantity" => {
            let id = stock_id(document, id, selection)?;
            if let Some(expected) = expected_value.as_deref() {
                let current = crate::schema::snapshot::stock(document, &id).ok_or_else(|| refusal("nest2d.stock.unknown", "no such stock"))?;
                guard_input_baseline(Some(current.quantity), Some(expected), session.locale)?;
            }
            let edit = crate::schema::mutations::set_stock_quantity::SetStockQuantity::from_snapshot(document, id, number(value)?).map_err(refused)?;
            if edit.as_ref().and_then(|edit| edit.expected_pruned.as_ref()).is_some_and(|rows| rows.iter().any(|row| row.pinned)) {
                let message = session.locale.map_or("Unpin placements on removed sheets before reducing the stock quantity. / Lösen Sie die Fixierung der Platzierungen auf den entfernten Materialbögen, bevor Sie die Materialanzahl verringern.", |locale|
                    semio_plugin::surface_name(locale, "Unpin placements on removed sheets before reducing the stock quantity.", "Lösen Sie die Fixierung der Platzierungen auf den entfernten Materialbögen, bevor Sie die Materialanzahl verringern."));
                return Err(refusal("nest2d.stock.pinned", message));
            }
            Outcome::document(edit.map(Nest2dMutation::SetStockQuantity).into_iter().collect())
        }
        C::ChangeStock { id, field, value, expected_value } => {
            use panels::inspection::OutlinePointCommand;
            if let Some(command) = OutlinePointCommand::parse(document, id, field, value) {
                return command.map(|command| match command {
                    OutlinePointCommand::Select(id) => Outcome::effect(select_effect(&[id], "replace")),
                    OutlinePointCommand::Move(edit) => Outcome::document(edit.into_iter().collect()),
                });
            }
            let id = stock_id(document, id, selection)?;
            let Some(before) = document.stock.iter().find(|stock| stock.id == id) else { return Ok(Outcome::default()) };
            if let (Some(expected), Nest2dStockOutline::Rectangle(size)) = (expected_value.as_deref(), &before.outline) {
                match field.as_str() {
                    "width" => guard_input_baseline(Some(size.width), Some(expected), session.locale)?,
                    "height" => guard_input_baseline(Some(size.height), Some(expected), session.locale)?,
                    _ => {}
                }
            }
            let stock = changed_stock(before.clone(), field, value)?;
            let mutations = if stock == *before {
                Vec::new()
            } else if matches!(field.as_str(), "width" | "height") {
                let (Nest2dStockOutline::Rectangle(expected), Nest2dStockOutline::Rectangle(rectangle)) = (&before.outline, &stock.outline) else { unreachable!() };
                vec![Nest2dMutation::ResizeStock(crate::schema::mutations::resize_stock::ResizeStock { id, expected: *expected, rectangle: *rectangle })]
            } else {
                ChangeStock::between(before, &stock, field).into_iter().map(Nest2dMutation::ChangeStock).collect()
            };
            Outcome::document(mutations)
        }
        C::ChangeRules { field, value, expected_value } => {
            guard_solver_rule_draft(&document.rules, field, expected_value.as_deref(), session.locale)?;
            if field == "linearNewGroup" {
                let requested = value.trim();
                let id = if requested.is_empty() {
                    fresh_id("", "linear", document.rules.linear.iter().flat_map(|plan| plan.elements.iter().map(|row| row.part_id.as_str())))?
                } else { requested.to_owned() };
                let target = scene::interaction::linear_id(&id, 0);
                let edit = crate::schema::mutations::set_linear_group_quantity::SetLinearGroupQuantity::new_group(document, id).map_err(refused)?;
                let mut outcome = Outcome::document(vec![Nest2dMutation::SetLinearGroupQuantity(edit)]);
                outcome.emit.effects.push(select_effect(&[target], "replace"));
                outcome
            } else if let Some(id) = field.strip_prefix("linearGroupQuantity:") {
                let plan = document.rules.linear.as_ref().ok_or_else(|| refusal("nest2d.value.invalid", "linear mode is disabled"))?;
                if let Some(expected) = expected_value.as_deref() {
                    let count = plan.elements.iter().filter(|row| row.part_id == id).count();
                    guard_input_baseline(Some(count), Some(expected), session.locale)?;
                }
                let edit = crate::schema::mutations::set_linear_group_quantity::SetLinearGroupQuantity::from_snapshot(document, id.into(), number(value)?).map_err(refused)?;
                Outcome::document(edit.map(Nest2dMutation::SetLinearGroupQuantity).into_iter().collect())
            } else if let Some((axis, id)) = field.strip_prefix("linearGroup").and_then(|field| field.split_once(':')) {
                use crate::schema::mutations::change_linear::{LinearGroupAxis, SetLinearGroupGeometry};
                let axis = LinearGroupAxis::from_token(axis).ok_or_else(|| refusal("nest2d.value.invalid", "unknown linear group field"))?;
                let plan = document.rules.linear.as_ref().ok_or_else(|| refusal("nest2d.value.invalid", "linear mode is disabled"))?;
                if let Some(expected) = expected_value.as_deref() {
                    let (copy, shown) = expected.split_once(':').ok_or_else(|| draft_conflict(session.locale))?;
                    let (copy, shown) = (number::<u32>(copy)?, finite(shown)?);
                    if !plan.elements.iter().any(|row| row.part_id == id && row.copy == copy && axis.get(row) == shown) { return Err(draft_conflict(session.locale)); }
                }
                let edit = SetLinearGroupGeometry::from_snapshot(document, id.into(), axis, finite(value)?).map_err(refused)?;
                if let Some(edit) = edit { edit.successor::<Nest2dMutation>(document).map_err(refused)?; Outcome::document(vec![Nest2dMutation::SetLinearGroupGeometry(edit)]) } else { Outcome::default() }
            } else if field == "linearCurve" || field == "linearVertex" {
                use crate::schema::mutations::change_linear::{LinearCurveEdit, SetLinearCurve};
                let plan = document.rules.linear.as_ref().ok_or_else(|| refusal("nest2d.value.invalid", "linear mode is disabled"))?;
                let expected_curve = crate::schema::snapshot::linear_curve_identity(&plan.curve);
                let (edit, unchanged) = if field == "linearVertex" {
                    if expected_value.as_deref().is_some_and(|expected| expected != expected_curve) { return Err(draft_conflict(session.locale)); }
                    let (index, replacement) = linear_vertex_edit(value)?;
                    let current = plan.curve.get(index as usize).ok_or_else(|| refusal("nest2d.value.invalid", "unknown linear vertex"))?;
                    (LinearCurveEdit::Vertex { index, replacement }, *current == replacement)
                } else {
                    if expected_value.as_deref().is_some_and(|expected| operations::linear::curve_points_text(&plan.curve) != expected) { return Err(draft_conflict(session.locale)); }
                    let points = changed_rules(document.rules.clone(), field, value)?.linear.unwrap().curve;
                    let unchanged = points == plan.curve;
                    (LinearCurveEdit::Replace { points }, unchanged)
                };
                if unchanged { Outcome::default() } else {
                    let edit = SetLinearCurve { expected_curve, edit };
                    edit.successor::<Nest2dMutation>(document).map_err(refused)?;
                    Outcome::document(vec![Nest2dMutation::SetLinearCurve(edit)])
                }
            } else if field == "linearGap" || field == "linearPriority" {
                use crate::schema::mutations::change_linear::{LinearSettingEdit, SetLinearSettings};
                let plan = document.rules.linear.as_ref().ok_or_else(|| refusal("nest2d.value.invalid", "linear mode is disabled"))?;
                let (edit, unchanged) = if field == "linearGap" {
                    guard_input_baseline(Some(plan.gap), expected_value.as_deref(), session.locale)?;
                    let replacement = finite(value)?;
                    (LinearSettingEdit::Gap { expected: plan.gap, replacement }, replacement == plan.gap)
                } else {
                    if expected_value.as_deref().is_some_and(|expected| expected != plan.priority.as_str()) { return Err(draft_conflict(session.locale)); }
                    let replacement = Nest2dLinearPriority::from_token(value).ok_or_else(|| refusal("nest2d.value.invalid", "unknown Curve processing order / Unbekannte Sortierreihenfolge für die Kurve"))?;
                    let unchanged = replacement == plan.priority;
                    (LinearSettingEdit::Priority { expected: plan.priority.clone(), replacement }, unchanged)
                };
                if unchanged { Outcome::default() } else {
                    let edit = SetLinearSettings { edit };
                    edit.successor::<Nest2dMutation>(document).map_err(refused)?;
                    Outcome::document(vec![Nest2dMutation::SetLinearSettings(edit)])
                }
            } else if let Some(id) = field.strip_prefix("linearDistance:") {
                use crate::schema::mutations::change_linear::{LinearPinChange, SetLinearPins};
                let (part, copy) = scene::interaction::parse_linear(id).ok_or_else(|| refusal("nest2d.value.invalid", "invalid linear copy"))?;
                let plan = document.rules.linear.as_ref().ok_or_else(|| refusal("nest2d.value.invalid", "linear mode is disabled"))?;
                let row = plan.elements.iter().find(|row| row.part_id == part && row.copy == copy).ok_or_else(|| refusal("nest2d.value.invalid", "no such linear copy"))?;
                guard_input_baseline(row.pinned_distance, expected_value.as_deref(), session.locale)?;
                let replacement = Some(finite(value)?);
                if row.pinned_distance == replacement { Outcome::default() } else {
                    let edit = SetLinearPins { expected_curve: Some(crate::schema::snapshot::linear_curve_identity(&plan.curve)), changes: vec![LinearPinChange { expected: row.clone(), replacement }] };
                    edit.successor::<Nest2dMutation>(document).map_err(refused)?;
                    Outcome::document(vec![Nest2dMutation::SetLinearPins(edit)])
                }
            } else {
                let rules = changed_rules(document.rules.clone(), field, value)?;
                Outcome::document(if field != "linearEnabled" && field.starts_with("linear") { operations::change_linear(document, rules.linear) } else { operations::change_rules(document, rules, field) })
            }
        },
        C::PlacePart { id, stock, sheet, copy, x, y } => {
            if document.rules.linear.is_some() {
                let message = session.locale.map_or(
                    "Sheet placement requires sheet nesting mode. / Die Platzierung auf Platten erfordert den Flächenmodus.",
                    |locale| semio_plugin::surface_name(locale, "Sheet placement requires sheet nesting mode.", "Die Platzierung auf Platten erfordert den Flächenmodus."),
                );
                return Err(refusal("nest2d.stock.curve", message));
            }
            let id = part_id(document, id, selection)?;
            let stock = stock_id(document, stock, selection)?;
            if crate::schema::snapshot::part(document, &id).is_some_and(|part| !part.allows_stock(&stock)) {
                return Err(refusal("nest2d.stock.restricted", "this part requires a different stock target"));
            }
            let sheet_number = if sheet.trim().is_empty() { 1 } else { number::<u32>(sheet)? };
            let (index, stock) = document.stock.iter().enumerate().find(|(_, row)| row.id == stock && (1..=row.quantity).contains(&sheet_number))
                .ok_or_else(|| refusal("nest2d.stock.unknown", "no such sheet"))?;
            let local = scene::bounds(&scene::stock_ring(stock));
            let sheet = scene::Sheet { stock: index, copy: sheet_number - 1, offset: [0.0, 0.0], local };
            let at = match (x, y) {
                (Some(x), Some(y)) => [finite(x)?, finite(y)?],
                (None, None) => [(local[0] + local[2]) / 2.0, (local[1] + local[3]) / 2.0],
                _ => return Err(refusal("nest2d.value.invalid", "provide both coordinates in millimetres")),
            };
            let displayed = session.displayed_document();
            let placement = match copy {
                Some(copy) => {
                    let copy = number::<u32>(copy)?.checked_sub(1).ok_or_else(|| refusal("nest2d.value.invalid", "copy numbers start at one"))?;
                    let key = Nest2dInstanceKey { part_id: id, copy };
                    operations::place_copy_on_sheet(&displayed, &sheet, &key, at, config.pin_on_drop, config.snapping)
                }
                None => operations::place_part_on_sheet(&displayed, &sheet, &id, at, config.pin_on_drop, config.snapping),
            }.ok_or_else(|| refusal("nest2d.part.unknown", "the requested copy is not available"))?;
            let keys = vec![operations::instance_target(&placement.key())];
            let mut outcome = Outcome::document(operations::guarded_moves(document, vec![placement]));
            outcome.emit.effects.push(select_effect(&keys, "replace"));
            outcome.presence.push(Nest2dPresenceMutation::SetSelection { keys });
            outcome
        }
        C::MovePlacements { keys, dx, dy } => Outcome::document(if document.rules.linear.is_some() { move_linear(session, &named(keys, selection), [*dx, *dy]) } else { guard_transform(document, operations::shift(&session.displayed_document(), &named(keys, selection), *dx, *dy)) }),
        C::Nudge { direction, far } => {
            let step = operations::NUDGE_MM[usize::from(*far)];
            let (dx, dy) = match direction.as_str() {
                "left" => (-step, 0.0),
                "right" => (step, 0.0),
                "up" => (0.0, step),
                "down" => (0.0, -step),
                _ => return Err(refusal("nest2d.value.invalid", "unknown direction")),
            };
            Outcome::document(if document.rules.linear.is_some() { move_linear(session, selection, [dx, dy]) } else { guard_transform(document, operations::shift(&session.displayed_document(), selection, dx, dy)) })
        }
        C::RotatePlacements { keys, degrees } => Outcome::document(guard_transform(document, operations::rotate(&session.displayed_document(), &named(keys, selection), *degrees))),
        C::RotateQuarter { clockwise } => Outcome::document(guard_transform(document, operations::rotate(&session.displayed_document(), selection, if *clockwise { -90.0 } else { 90.0 }))),
        C::Mirror { keys } => Outcome::document(guard_transform(document, operations::mirror(&session.displayed_document(), &named(keys, selection)))),
        C::Align { edge } => {
            let found = operations::Edge::ALL.into_iter().find(|candidate| candidate.action().strip_prefix("align-") == Some(edge.as_str())).ok_or_else(|| refusal("nest2d.value.invalid", "unknown edge"))?;
            Outcome::document(guard_transform(document, operations::align(&session.displayed_document(), selection, found)))
        }
        C::Distribute { horizontal } => Outcome::document(guard_transform(document, operations::distribute(&session.displayed_document(), selection, *horizontal))),
        C::Compact { keys } => Outcome::document(guard_transform(document, operations::compact(&session.displayed_document(), &named(keys, selection)))),
        C::FillRemaining => fill_remaining(session)?,
        C::Duplicate { keys } => {
            let ids = named(keys, selection);
            if let Some(plan) = &document.rules.linear {
                Outcome::document(duplicate_linear(document, plan, &ids)?)
            } else {
                Outcome::document(operations::duplicate(&session.displayed_document(), &ids))
            }
        },
        C::Unplace { keys } => {
            let keys = named(keys, selection);
            let visible = session.displayed_document();
            let authored: BTreeSet<_> = document.placements.iter().map(Nest2dPlacement::key).collect();
            if operations::targets(&visible, &keys).iter().any(|row| !authored.contains(&row.key())) {
                return Err(refusal("nest2d.unplace.preview", "A solver-only copy can be unplaced after it is committed. / Ein nur vom Solver platziertes Stück kann nach dem Übernehmen entfernt werden."));
            }
            Outcome::document(operations::guarded_unplace(document, &keys))
        },
        C::Pin { keys } => Outcome::document(if document.rules.linear.is_some() { linear_pin(session, &named(keys, selection), true)? } else { session.set_pinned(&named(keys, selection), true) }),
        C::Unpin { keys } => Outcome::document(if document.rules.linear.is_some() { linear_pin(session, &named(keys, selection), false)? } else { session.set_pinned(&named(keys, selection), false) }),
        C::PinAll => Outcome::document(if let Some(plan) = &document.rules.linear { linear_pin(session, &plan.elements.iter().map(|e| scene::interaction::linear_id(&e.part_id, e.copy)).collect::<Vec<_>>(), true)? } else { session.set_all_pinned(true) }),
        C::UnpinAll => Outcome::document(if let Some(plan) = &document.rules.linear { linear_pin(session, &plan.elements.iter().map(|e| scene::interaction::linear_id(&e.part_id, e.copy)).collect::<Vec<_>>(), false)? } else { session.set_all_pinned(false) }),
        C::ClearUnpinned => Outcome::document(operations::clear_unpinned(document)),
        C::SelectStep { forward } => {
            let Some(next) = selection_step(document, selection, *forward) else { return Ok(Outcome::default()) };
            Outcome { presence: vec![Nest2dPresenceMutation::SetSelection { keys: vec![next.clone()] }], ..Outcome::effect(select_effect(std::slice::from_ref(&next), "replace")) }
        }
        C::ToggleSetting { setting } => match setting.as_str() {
            "pin-on-drop" => settings(!config.pin_on_drop, config.snapping, config.show_labels, config.active_tool.clone()),
            "snapping" => settings(config.pin_on_drop, !config.snapping, config.show_labels, config.active_tool.clone()),
            "labels" => settings(config.pin_on_drop, config.snapping, !config.show_labels, config.active_tool.clone()),
            _ => return Err(refusal("nest2d.value.invalid", "unknown setting")),
        },
        C::SetTool { tool } => {
            let mut outcome = Outcome {
                transient: gesture(resting()),
                presence: vec![Nest2dPresenceMutation::SetHeld { keys: Vec::new() }],
                ..settings(config.pin_on_drop, config.snapping, config.show_labels, tool.clone())
            };
            outcome.emit.effects.push(semio_framework::kernel::Effect::SetActiveTool { tool_id: tool.clone() });
            outcome
        }
        C::Measure { ax, ay, bx, by } => Outcome { transient: gesture(SetGesture { measure: vec![*ax, *ay, *bx, *by], ..resting() }), ..Outcome::default() },
        C::CancelGesture => Outcome { transient: gesture(resting()), presence: vec![Nest2dPresenceMutation::SetHeld { keys: Vec::new() }], ..Outcome::default() },
        C::CanvasPointerDown { x, y, shift, command } => {
            let projection = session.projection();
            let mut outcome = pressed(session, &projection, [*x, *y], *shift, *command);
            session.hold_projection(&mut outcome, &projection);
            outcome
        }
        C::CanvasPointerMove { x, y } => moved(session, [*x, *y]),
        C::CanvasPointerLeave => Outcome { emit: Emit::effect(hover_effect("")), presence: vec![Nest2dPresenceMutation::SetPointer { hovered: String::new(), cursor: Vec::new() }], ..Outcome::default() },
        C::CanvasPointerUp { x, y, cancelled } => released(session, [*x, *y], *cancelled)?,
        C::CanvasDragOver { x, y, width, height } => {
            let projection = session.projection();
            let at = dropped_at(config, projection.fit, [*x, *y], [*width, *height]);
            let drop = scene::sheet_hit(document, &projection.sheets, at).map_or_else(Vec::new, |_| at.to_vec());
            let mut outcome = Outcome { transient: gesture(SetGesture { drop, ..resting() }), ..Outcome::default() };
            session.hold_projection(&mut outcome, &projection);
            outcome
        }
        C::CanvasDragLeave => Outcome { transient: gesture(resting()), ..Outcome::default() },
        C::CanvasDrop { x, y, width, height, data } => {
            let drag: PartDrag = semio_framework_pack_json::from_json_str(data, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|_| refusal("nest2d.value.invalid", "only a part can be dropped on the layout"))?;
            let id = part_id(document, &drag.part_id, selection)?;
            if document.stock.is_empty() {
                return Err(refusal("nest2d.stock.unknown", "there is no stock to drop on"));
            }
            let projection = session.projection();
            let at = dropped_at(config, projection.fit, [*x, *y], [*width, *height]);
            let displayed = session.displayed_document();
            let placement = match scene::sheet_hit(document, &projection.sheets, at) {
                Some(sheet) => {
                    let local = [at[0] - sheet.offset[0], at[1] - sheet.offset[1]];
                    match drag.copy {
                        Some(copy) => {
                            let copy = number::<u32>(&copy)?.checked_sub(1).ok_or_else(|| refusal("nest2d.value.invalid", "copy numbers start at one"))?;
                            let key = Nest2dInstanceKey { part_id: id, copy };
                            Some(operations::place_copy_on_sheet(&displayed, sheet, &key, local, config.pin_on_drop, config.snapping)
                                .ok_or_else(|| refusal("nest2d.part.unknown", "the requested copy is not available"))?)
                        }
                        None => operations::place_part_on_sheet(&displayed, sheet, &id, local, config.pin_on_drop, config.snapping),
                    }
                }
                None => None,
            };
            let keys: Vec<_> = placement.iter().map(|row| operations::instance_target(&row.key())).collect();
            let mutations = operations::guarded_moves(document, placement.into_iter().collect());
            let mut outcome = Outcome { transient: gesture(resting()), ..Outcome::document(mutations) };
            if !keys.is_empty() {
                outcome.emit.effects.push(select_effect(&keys, "replace"));
                outcome.presence.push(Nest2dPresenceMutation::SetSelection { keys });
            }
            outcome
        }
        C::RequestImport { format } => Outcome::effect(exchange::picker(format)?),
        C::ChangeCamera { x, y, zoom } => Outcome { emit: Emit::config(vec![Nest2dConfigMutation::ChangeCamera(ChangeCamera { camera_x: *x, camera_y: *y, camera_zoom: *zoom })]), ..Outcome::default() },
        C::ImportDocument { format, content } => Outcome::document(exchange::import(document, format, content, session.locale)?),
        C::ExportDocument { format } => {
            let (filename, mime, data) = exchange::export_document(document, format)?;
            download(&filename, mime, data)
        }
        C::ExportReport { format, language } => {
            if session.linear_provisional { return Err(refusal("nest2d.export.refused", "finish the current linear edit before exporting its report")); }
            let (filename, mime, data) = exchange::export_report(document, format, language, session.locale, session.linear)?;
            download(&filename, mime, data)
        }
        C::SetActiveExample { example_id } => {
            let next = if example_id == crate::examples::cabinet_panels::ID {
                crate::examples::cabinet_panels::document()
            } else if example_id == crate::examples::sweatshirt_marker::ID {
                crate::examples::sweatshirt_marker::document()
            } else if example_id == crate::examples::leather_hide::ID {
                crate::examples::leather_hide::document()
            } else if example_id == crate::examples::curved_rails::ID {
                crate::examples::curved_rails::document()
            } else {
                return Err(refusal("nest2d.example.unknown", "no such example"));
            };
            Outcome::document(exchange::replace(document, next))
        }
        C::NestStart => start_nest(session)?,
    };
    if !session.transient.projection_fit.is_empty() && matches!(command, C::CanvasPointerUp { .. } | C::CanvasDragLeave | C::CanvasDrop { .. } | C::CancelGesture | C::Measure { .. } | C::SetTool { .. }) {
        outcome.transient.push(Nest2dTransientMutation::SetProjection(SetProjection { projection_stock: Vec::new(), projection_copy: Vec::new(), projection_fit: Vec::new(), projection_offsets: Vec::new() }));
    }
    Ok(outcome)
}

#[cfg(test)]
#[path = "../🧪️tests/🔬️dispatch/🦀️.rs"]
mod linear_tests;
