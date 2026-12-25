//! 🧭️ The pure command reducer: one command over the document, the pane settings, the gesture and the selection.

use super::*;

/// 🧾️ What a command reads besides itself.
#[derive(Clone, Copy)]
pub struct Session<'a> {
    pub document: &'a Nest2dSnapshot,
    pub config: &'a Nest2dConfig,
    pub transient: &'a Nest2dTransient,
    pub selection: &'a [String],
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

/// ⚠️ A user-reachable refusal under its notice code.
pub fn refusal(code: &'static str, message: impl Into<String>) -> Fault {
    Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(code), message.into())
}

fn refused(refusal_of: Nest2dRefusal) -> Fault {
    refusal("nest2d.document.invalid", refusal_of.message)
}

fn named(keys: &[String], selection: &[String]) -> Vec<String> {
    if keys.is_empty() { selection.to_vec() } else { keys.to_vec() }
}

fn chosen(id: &str, selection: &[String], prefix: &str) -> Option<String> {
    if id.is_empty() { selection.iter().find_map(|id| id.strip_prefix(prefix)).map(str::to_string) } else { Some(id.to_string()) }
}

fn part_id(document: &Nest2dSnapshot, id: &str, selection: &[String]) -> Result<String, Fault> {
    chosen(id, selection, "part:").filter(|id| document.parts.iter().any(|part| part.id == *id)).ok_or_else(|| refusal("nest2d.part.unknown", "no such part"))
}

fn stock_id(document: &Nest2dSnapshot, id: &str, selection: &[String]) -> Result<String, Fault> {
    chosen(id, selection, "stock:").filter(|id| document.stock.iter().any(|stock| stock.id == *id)).ok_or_else(|| refusal("nest2d.stock.unknown", "no such stock"))
}

fn fresh_id(requested: &str, prefix: &str, taken: impl Fn(&str) -> bool) -> Result<String, Fault> {
    if requested.is_empty() {
        return (1..=u32::MAX).map(|n| format!("{prefix}-{n}")).find(|id| !taken(id)).ok_or_else(|| refusal("nest2d.id.taken", "no free id"));
    }
    if taken(requested) {
        return Err(refusal("nest2d.id.taken", "the id is already in use"));
    }
    Ok(requested.to_string())
}

fn number<T: std::str::FromStr>(value: &str) -> Result<T, Fault> {
    value.trim().parse().map_err(|_| refusal("nest2d.value.invalid", format!("'{value}' is not a valid number")))
}

fn finite(value: &str) -> Result<f64, Fault> {
    number::<f64>(value).and_then(|value| if value.is_finite() { Ok(value) } else { Err(refusal("nest2d.value.invalid", "the number is not finite")) })
}

fn flag(value: &str) -> Result<bool, Fault> {
    number::<bool>(value)
}

/// 🔤️ Parses `fixed`, `free`, `step:90` or `list:0,180`.
pub fn parse_orientation(value: &str) -> Result<Nest2dOrientation, Fault> {
    let value = value.trim();
    match value.split_once(':') {
        None if value == "fixed" => Ok(Nest2dOrientation::Fixed),
        None if value == "free" => Ok(Nest2dOrientation::Free),
        Some(("step", degrees)) => Ok(Nest2dOrientation::Step(Nest2dStepOrientation { degrees: finite(degrees)? })),
        Some(("list", degrees)) => Ok(Nest2dOrientation::List(Nest2dListOrientation { degrees: degrees.split(',').map(finite).collect::<Result<_, _>>()? })),
        _ => Err(refusal("nest2d.value.invalid", format!("'{value}' is not an orientation"))),
    }
}

fn rectangle(width: f64, height: f64) -> Nest2dContour {
    Nest2dContour { start: [0.0, 0.0], segments: [[width, 0.0], [width, height], [0.0, height]].into_iter().map(|to| Nest2dSegment::Line(Nest2dLineSegment { to })).collect() }
}

fn new_part(id: String, label: Option<String>, width: f64, height: f64, quantity: u64) -> Result<Nest2dMutation, Fault> {
    let part = Nest2dPart { id, label: label.filter(|label| !label.is_empty()), outline: rectangle(width, height), holes: Vec::new(), quantity: u32::try_from(quantity).unwrap_or(u32::MAX), priority: 0, value: 0.0, orientation: Nest2dOrientation::Step(Nest2dStepOrientation { degrees: 90.0 }), mirrorable: false, grain_degrees: None, material: None, thickness: None, spacing: None, allowed_stock_ids: Vec::new(), group: None, minimum_grade: None };
    validate_part(&part).map_err(refused)?;
    Ok(Nest2dMutation::CreatePart(CreatePart { part }))
}

fn new_stock(id: String, label: Option<String>, width: f64, height: f64, quantity: u64, cost: f64) -> Result<Nest2dMutation, Fault> {
    let stock = Nest2dStock { label: label.filter(|label| !label.is_empty()), id, outline: Nest2dStockOutline::Rectangle(Nest2dRectangle { width, height }), holes: Vec::new(), zones: Vec::new(), quantity: u32::try_from(quantity).unwrap_or(u32::MAX), cost, material: None, thickness: None, grain_degrees: None, remnant: false, margin: Nest2dMargin { left: 0.0, right: 0.0, top: 0.0, bottom: 0.0 } };
    validate_stock(&stock).map_err(refused)?;
    Ok(Nest2dMutation::CreateStock(CreateStock { stock }))
}

fn optional_text(value: &str) -> Option<String> {
    Some(value.to_string()).filter(|value| !value.is_empty())
}

fn optional_number(value: &str) -> Result<Option<f64>, Fault> {
    if value.trim().is_empty() { Ok(None) } else { finite(value).map(Some) }
}

fn changed_part(mut part: Nest2dPart, field: &str, value: &str) -> Result<Nest2dPart, Fault> {
    match field {
        "label" => part.label = optional_text(value),
        "quantity" => part.quantity = number(value)?,
        "priority" => part.priority = number(value)?,
        "value" => part.value = finite(value)?,
        "material" => part.material = optional_text(value),
        "thickness" => part.thickness = optional_number(value)?,
        "spacing" => part.spacing = optional_number(value)?,
        "mirrorable" => part.mirrorable = flag(value)?,
        "orientation" => part.orientation = parse_orientation(value)?,
        _ => return Err(refusal("nest2d.value.invalid", format!("a part has no field '{field}'"))),
    }
    validate_part(&part).map_err(refused)?;
    Ok(part)
}

fn changed_stock(mut stock: Nest2dStock, field: &str, value: &str) -> Result<Nest2dStock, Fault> {
    match field {
        "label" => stock.label = optional_text(value),
        "quantity" => stock.quantity = number(value)?,
        "cost" => stock.cost = finite(value)?,
        "material" => stock.material = optional_text(value),
        "thickness" => stock.thickness = optional_number(value)?,
        "margin" => {
            let margin = finite(value)?;
            stock.margin = Nest2dMargin { left: margin, right: margin, top: margin, bottom: margin };
        }
        _ => return Err(refusal("nest2d.value.invalid", format!("stock has no field '{field}'"))),
    }
    validate_stock(&stock).map_err(refused)?;
    Ok(stock)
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

fn download(filename: &str, mime: &str, data: String) -> Outcome {
    Outcome::effect(semio_framework::kernel::Effect::DownloadMediaExport { filename: filename.into(), mime_type: mime.into(), data, encoding: None })
}

fn gesture(next: SetGesture) -> Vec<Nest2dTransientMutation> {
    vec![Nest2dTransientMutation::SetGesture(next)]
}

fn resting() -> SetGesture {
    SetGesture { drag_keys: Vec::new(), drag_from: Vec::new(), drag_to: Vec::new(), measure: Vec::new(), turn: Vec::new(), drop: Vec::new() }
}

/// 🫳️ The part a drag out of the parts window carries.
#[derive(semio_framework_value_derive::FromValue)]
#[value(rename_all = "camelCase")]
struct PartDrag {
    part_id: String,
}

fn dropped_at(config: &Nest2dConfig, document: &Nest2dSnapshot, screen: [f64; 2], size: [f64; 2]) -> [f64; 2] {
    let zoom = if config.camera_zoom > 0.0 { config.camera_zoom } else { 1.0 };
    scene::fit(document).layout([(screen[0] - size[0] / 2.0) / zoom + config.camera_x, (screen[1] - size[1] / 2.0) / zoom + config.camera_y])
}

fn turn_pressed(session: &Session<'_>, point: [f64; 2]) -> Option<Outcome> {
    let fit = scene::fit(session.document);
    let shapes = scene::shapes(session.document);
    let selected = session.selection.iter().filter_map(|id| operations::parse_instance(id)).collect();
    let handle = scene::rotate_handle(&shapes, &selected, fit.scale)?;
    if (point[0] - handle.knob[0]).hypot(point[1] - handle.knob[1]) * fit.scale > scene::HANDLE_REACH {
        return None;
    }
    let keys: Vec<String> = operations::targets(session.document, session.selection).iter().map(|placement| placement.key().to_string()).collect();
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
fn created(session: &Session<'_>, from: [f64; 2], to: [f64; 2]) -> Result<Vec<Nest2dMutation>, Fault> {
    let document = session.document;
    let drawn = [(to[0] - from[0]).abs().round(), (to[1] - from[1]).abs().round()];
    let size = |fallback: [f64; 2]| if drawn[0] >= 1.0 && drawn[1] >= 1.0 { drawn } else { fallback };
    if session.config.active_tool == tools::add_stock::TOOL_ID {
        let id = fresh_id("", "stock", |candidate| document.stock.iter().any(|stock| stock.id == candidate))?;
        let [width, height] = size([1000.0, 500.0]);
        return Ok(vec![new_stock(id, None, width, height, 1, 0.0)?]);
    }
    let id = fresh_id("", "part", |candidate| document.parts.iter().any(|part| part.id == candidate))?;
    let [width, height] = size([100.0, 100.0]);
    let create = new_part(id.clone(), None, width, height, 1)?;
    let mut next = document.clone();
    if let Nest2dMutation::CreatePart(CreatePart { part }) = &create {
        next.parts.push(part.clone());
    }
    let at = if drawn[0] >= 1.0 && drawn[1] >= 1.0 { [from[0].min(to[0]) + width / 2.0, from[1].min(to[1]) + height / 2.0] } else { from };
    let mut mutations = vec![create];
    mutations.extend(operations::place_part(&next, &id, at, session.config.pin_on_drop, session.config.snapping));
    Ok(mutations)
}

fn pressed(session: &Session<'_>, at: [f64; 2], shift: bool, command: bool) -> Outcome {
    let point = scene::fit(session.document).layout(at);
    if stretches(&session.config.active_tool) {
        return Outcome { transient: gesture(SetGesture { measure: vec![point[0], point[1]], ..resting() }), ..Outcome::default() };
    }
    let pinning = session.config.active_tool == tools::pin::TOOL_ID;
    if !shift && !command && !pinning {
        if let Some(outcome) = turn_pressed(session, point) {
            return outcome;
        }
    }
    let Some(key) = scene::hit(&scene::shapes(session.document), point) else {
        let cleared = if shift || command || session.selection.is_empty() { Outcome::default() } else { Outcome::effect(select_effect(&[], "replace")) };
        return Outcome { transient: gesture(resting()), ..cleared };
    };
    let id = key.to_string();
    if pinning {
        return Outcome { emit: Emit::effect(select_effect(std::slice::from_ref(&id), "replace")), transient: gesture(resting()), ..Outcome::default() };
    }
    let held = session.selection.contains(&id);
    let merge = match (shift, command) {
        (true, true) => "invertive",
        (true, false) => "additive",
        (false, true) => "subtractive",
        (false, false) => "replace",
    };
    let keys = if held && !command { operations::targets(session.document, session.selection).iter().map(|placement| placement.key().to_string()).collect() } else { vec![id.clone()] };
    let emit = if held && !shift && !command { Emit::default() } else { Emit::effect(select_effect(std::slice::from_ref(&id), merge)) };
    Outcome {
        emit,
        presence: if command { Vec::new() } else { vec![Nest2dPresenceMutation::SetHeld { keys: keys.clone() }] },
        transient: gesture(if command { resting() } else { SetGesture { drag_keys: keys, drag_from: vec![point[0], point[1]], drag_to: vec![point[0], point[1]], ..resting() } }),
    }
}

fn moved(session: &Session<'_>, at: [f64; 2]) -> Outcome {
    let point = scene::fit(session.document).layout(at);
    let transient = session.transient;
    let current = SetGesture { drag_keys: transient.drag_keys.clone(), drag_from: transient.drag_from.clone(), drag_to: transient.drag_to.clone(), measure: transient.measure.clone(), turn: transient.turn.clone(), drop: transient.drop.clone() };
    let next = if !current.drag_keys.is_empty() {
        SetGesture { drag_to: vec![point[0], point[1]], ..current }
    } else if stretches(&session.config.active_tool) && current.measure.len() >= 2 {
        SetGesture { measure: vec![current.measure[0], current.measure[1], point[0], point[1]], ..current }
    } else {
        return Outcome::default();
    };
    Outcome { transient: gesture(next), presence: vec![Nest2dPresenceMutation::SetPointer { hovered: String::new(), cursor: vec![point[0], point[1]] }], ..Outcome::default() }
}

fn released(session: &Session<'_>, at: [f64; 2], cancelled: bool) -> Result<Outcome, Fault> {
    let point = scene::fit(session.document).layout(at);
    let transient = session.transient;
    let release = vec![Nest2dPresenceMutation::SetHeld { keys: Vec::new() }];
    if [tools::add_part::TOOL_ID, tools::add_stock::TOOL_ID].contains(&session.config.active_tool.as_str()) {
        let mutations = match transient.measure.as_slice() {
            [ax, ay, ..] if !cancelled => created(session, [*ax, *ay], point)?,
            _ => Vec::new(),
        };
        return Ok(Outcome { transient: gesture(resting()), presence: release, ..Outcome::document(mutations) });
    }
    if session.config.active_tool == tools::pin::TOOL_ID {
        let shapes = scene::shapes(session.document);
        let toggled = scene::hit(&shapes, point).filter(|_| !cancelled).and_then(|key| shapes.iter().find(|shape| shape.key == key));
        let mutations = toggled.map_or_else(Vec::new, |shape| operations::set_pinned(session.document, &[shape.key.to_string()], !shape.pinned));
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
        let degrees = operations::turn_angle(session.document, &transient.drag_keys, scene::turn_degrees(pivot, from, point), session.config.snapping);
        let mutations = if cancelled { Vec::new() } else { operations::turn(session.document, &transient.drag_keys, degrees, session.config.pin_on_drop) };
        return Ok(Outcome { transient: gesture(resting()), presence: release, ..Outcome::document(mutations) });
    }
    let from = match transient.drag_from.as_slice() {
        [x, y] => [*x, *y],
        _ => point,
    };
    let still = (point[0] - from[0]).hypot(point[1] - from[1]) * scene::fit(session.document).scale < 2.0;
    let mutations = if cancelled || still { Vec::new() } else { operations::drop_at(session.document, &transient.drag_keys, from, point, session.config.pin_on_drop, session.config.snapping) };
    Ok(Outcome { transient: gesture(resting()), presence: release, ..Outcome::document(mutations) })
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

/// ✏️ Runs one command.
pub fn dispatch(command: &Nest2dEditorCommand, session: &Session<'_>) -> Result<Outcome, Fault> {
    use Nest2dEditorCommand as C;
    let document = session.document;
    let selection = session.selection;
    let config = session.config;
    let settings = |pin_on_drop: bool, snapping: bool, show_labels: bool, active_tool: String| Outcome { emit: Emit::config(vec![Nest2dConfigMutation::ChangeSettings(ChangeSettings { pin_on_drop, snapping, show_labels, active_tool })]), ..Outcome::default() };
    Ok(match command {
        C::AddPart { id, label, width, height, quantity } => {
            let id = fresh_id(id, "part", |candidate| document.parts.iter().any(|part| part.id == candidate))?;
            Outcome::document(vec![new_part(id, label.clone(), *width, *height, *quantity)?])
        }
        C::DeletePart { id } => Outcome::document(vec![Nest2dMutation::DeletePart(DeletePart { id: part_id(document, id, selection)? })]),
        C::ChangePart { id, field, value } => {
            let id = part_id(document, id, selection)?;
            let Some(before) = document.parts.iter().find(|part| part.id == id) else { return Ok(Outcome::default()) };
            let part = changed_part(before.clone(), field, value)?;
            Outcome::document(if part == *before { Vec::new() } else { vec![Nest2dMutation::ChangePart(ChangePart { part })] })
        }
        C::AddStock { id, label, width, height, quantity, cost } => {
            let id = fresh_id(id, "stock", |candidate| document.stock.iter().any(|stock| stock.id == candidate))?;
            Outcome::document(vec![new_stock(id, label.clone(), *width, *height, *quantity, *cost)?])
        }
        C::DeleteStock { id } => Outcome::document(vec![Nest2dMutation::DeleteStock(DeleteStock { id: stock_id(document, id, selection)? })]),
        C::ChangeStock { id, field, value } => {
            let id = stock_id(document, id, selection)?;
            let Some(before) = document.stock.iter().find(|stock| stock.id == id) else { return Ok(Outcome::default()) };
            let stock = changed_stock(before.clone(), field, value)?;
            Outcome::document(if stock == *before { Vec::new() } else { vec![Nest2dMutation::ChangeStock(ChangeStock { stock })] })
        }
        C::ChangeRules { field, value } => Outcome::document(operations::change_rules(document, changed_rules(document.rules.clone(), field, value)?)),
        C::MovePlacements { keys, dx, dy } => Outcome::document(operations::shift(document, &named(keys, selection), *dx, *dy)),
        C::Nudge { direction, far } => {
            let step = operations::NUDGE_MM[usize::from(*far)];
            let (dx, dy) = match direction.as_str() {
                "left" => (-step, 0.0),
                "right" => (step, 0.0),
                "up" => (0.0, step),
                "down" => (0.0, -step),
                _ => return Err(refusal("nest2d.value.invalid", "unknown direction")),
            };
            Outcome::document(operations::shift(document, selection, dx, dy))
        }
        C::RotatePlacements { keys, degrees } => Outcome::document(operations::rotate(document, &named(keys, selection), *degrees)),
        C::RotateQuarter { clockwise } => Outcome::document(operations::rotate(document, selection, if *clockwise { -90.0 } else { 90.0 })),
        C::Mirror { keys } => Outcome::document(operations::mirror(document, &named(keys, selection))),
        C::Align { edge } => {
            let found = operations::Edge::ALL.into_iter().find(|candidate| candidate.action().strip_prefix("align-") == Some(edge.as_str())).ok_or_else(|| refusal("nest2d.value.invalid", "unknown edge"))?;
            Outcome::document(operations::align(document, selection, found))
        }
        C::Distribute { horizontal } => Outcome::document(operations::distribute(document, selection, *horizontal)),
        C::Compact { keys } => Outcome::document(operations::compact(document, &named(keys, selection))),
        C::FillRemaining => Outcome::document(operations::fill_remaining(document).map_err(|error| refusal("nest2d.fill.refused", error.to_string()))?),
        C::Duplicate { keys } => Outcome::document(operations::duplicate(document, &named(keys, selection))),
        C::Unplace { keys } => Outcome::document(operations::unplace(document, &named(keys, selection))),
        C::Pin { keys } => Outcome::document(operations::set_pinned(document, &named(keys, selection), true)),
        C::Unpin { keys } => Outcome::document(operations::set_pinned(document, &named(keys, selection), false)),
        C::PinAll => Outcome::document(operations::set_all_pinned(document, true)),
        C::UnpinAll => Outcome::document(operations::set_all_pinned(document, false)),
        C::ClearUnpinned => Outcome::document(operations::clear_unpinned(document)),
        C::SelectStep { forward } => {
            let ids: Vec<String> = document.placements.iter().map(|placement| placement.key().to_string()).collect();
            if ids.is_empty() {
                return Ok(Outcome::default());
            }
            let current = ids.iter().position(|id| selection.contains(id));
            let next = match current {
                Some(index) => (index + if *forward { 1 } else { ids.len() - 1 }) % ids.len(),
                None => if *forward { 0 } else { ids.len() - 1 },
            };
            Outcome { presence: vec![Nest2dPresenceMutation::SetSelection { keys: vec![ids[next].clone()] }], ..Outcome::effect(select_effect(std::slice::from_ref(&ids[next]), "replace")) }
        }
        C::ToggleSetting { setting } => match setting.as_str() {
            "pin-on-drop" => settings(!config.pin_on_drop, config.snapping, config.show_labels, config.active_tool.clone()),
            "snapping" => settings(config.pin_on_drop, !config.snapping, config.show_labels, config.active_tool.clone()),
            "labels" => settings(config.pin_on_drop, config.snapping, !config.show_labels, config.active_tool.clone()),
            _ => return Err(refusal("nest2d.value.invalid", "unknown setting")),
        },
        C::SetTool { tool } => {
            let mut outcome = Outcome { transient: gesture(resting()), ..settings(config.pin_on_drop, config.snapping, config.show_labels, tool.clone()) };
            outcome.emit.effects.push(semio_framework::kernel::Effect::SetActiveTool { tool_id: tool.clone() });
            outcome
        }
        C::Measure { ax, ay, bx, by } => Outcome { transient: gesture(SetGesture { measure: vec![*ax, *ay, *bx, *by], ..resting() }), ..Outcome::default() },
        C::CancelGesture => Outcome { transient: gesture(resting()), presence: vec![Nest2dPresenceMutation::SetHeld { keys: Vec::new() }], ..Outcome::default() },
        C::CanvasPointerDown { x, y, shift, command } => pressed(session, [*x, *y], *shift, *command),
        C::CanvasPointerMove { x, y } => moved(session, [*x, *y]),
        C::CanvasPointerUp { x, y, cancelled } => released(session, [*x, *y], *cancelled)?,
        C::CanvasDragOver { x, y, width, height } => {
            let at = dropped_at(config, document, [*x, *y], [*width, *height]);
            Outcome { transient: gesture(SetGesture { drop: at.to_vec(), ..resting() }), ..Outcome::default() }
        }
        C::CanvasDragLeave => Outcome { transient: gesture(resting()), ..Outcome::default() },
        C::CanvasDrop { x, y, width, height, data } => {
            let drag: PartDrag = semio_framework_pack_json::from_json_str(data, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|_| refusal("nest2d.value.invalid", "only a part can be dropped on the layout"))?;
            let id = part_id(document, &drag.part_id, selection)?;
            if document.stock.is_empty() {
                return Err(refusal("nest2d.stock.unknown", "there is no stock to drop on"));
            }
            let at = dropped_at(config, document, [*x, *y], [*width, *height]);
            Outcome { transient: gesture(resting()), ..Outcome::document(operations::place_part(document, &id, at, config.pin_on_drop, config.snapping)) }
        }
        C::RequestImport { format } => Outcome::effect(exchange::picker(format)?),
        C::ChangeCamera { x, y, zoom } => Outcome { emit: Emit::config(vec![Nest2dConfigMutation::ChangeCamera(ChangeCamera { camera_x: *x, camera_y: *y, camera_zoom: *zoom })]), ..Outcome::default() },
        C::ImportDocument { format, content } => Outcome::document(exchange::import(document, format, content, session.locale)?),
        C::ExportDocument { format } => {
            let (filename, mime, data) = exchange::export_document(document, format)?;
            download(&filename, mime, data)
        }
        C::ExportReport { format, language } => {
            let (filename, mime, data) = exchange::export_report(document, format, language, session.locale)?;
            download(&filename, mime, data)
        }
        C::SetActiveExample { example_id } => {
            let next = if example_id == crate::examples::cabinet_panels::ID {
                crate::examples::cabinet_panels::document()
            } else if example_id == crate::examples::sweatshirt_marker::ID {
                crate::examples::sweatshirt_marker::document()
            } else if example_id == crate::examples::leather_hide::ID {
                crate::examples::leather_hide::document()
            } else {
                return Err(refusal("nest2d.example.unknown", "no such example"));
            };
            Outcome::document(exchange::replace(document, next))
        }
        C::NestStart => match session.window_id {
            Some(window) => Outcome::effect(tools::nest::start_effect(window)),
            None => return Err(refusal("nest2d.window.missing", "a run starts from a window")),
        },
    })
}
