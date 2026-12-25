//! 🧭️ The pure command reducer: one command over the document, the pane settings, the held copies and the selection.

use super::*;
use crate::schema::mutations::change_rules::ChangeRules;

/// 🧾️ What a command reads besides itself.
#[derive(Clone, Copy)]
pub struct Session<'a> {
    pub document: &'a Nest3dSnapshot,
    pub config: &'a Nest3dConfig,
    pub transient: &'a Nest3dTransient,
    pub selection: &'a [String],
    pub window_id: Option<&'a str>,
    pub locale: Option<Locale>,
}

/// 📬️ What a command publishes: one history entry and the client's ephemeral changes.
#[derive(Default)]
pub struct Outcome {
    pub emit: Emit<Nest3dMutation, Nest3dConfigMutation>,
    pub transient: Vec<Nest3dTransientMutation>,
    pub presence: Vec<Nest3dPresenceMutation>,
}

impl Outcome {
    fn document(mutations: Vec<Nest3dMutation>) -> Self {
        Self { emit: if mutations.is_empty() { Emit::default() } else { Emit::mutations(mutations) }, ..Self::default() }
    }

    fn effect(effect: semio_plugin::Effect) -> Self {
        Self { emit: Emit::effect(effect), ..Self::default() }
    }

    fn config(mutation: Nest3dConfigMutation) -> Self {
        Self { emit: Emit::config(vec![mutation]), ..Self::default() }
    }
}

/// ⚠️ A user-reachable refusal under its notice code.
pub fn refusal(code: &'static str, message: impl Into<String>) -> Fault {
    Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(code), message.into())
}

fn invalid(message: impl Into<String>) -> Fault {
    refusal("nest3d.value.invalid", message)
}

fn named(keys: &[String], selection: &[String]) -> Vec<String> {
    if keys.is_empty() { selection.to_vec() } else { keys.to_vec() }
}

fn chosen(id: &str, selection: &[String], prefix: &str) -> Option<String> {
    if id.is_empty() { selection.iter().find_map(|id| id.strip_prefix(prefix)).map(str::to_string) } else { Some(id.to_string()) }
}

fn part_id(document: &Nest3dSnapshot, id: &str, selection: &[String]) -> Result<String, Fault> {
    chosen(id, selection, "part:").filter(|id| document.part(id).is_some()).ok_or_else(|| refusal("nest3d.part.unknown", "no such part"))
}

fn container_id(document: &Nest3dSnapshot, id: &str, selection: &[String]) -> Result<String, Fault> {
    chosen(id, selection, "container:").filter(|id| document.container(id).is_some()).ok_or_else(|| refusal("nest3d.container.unknown", "no such container"))
}

fn fresh_id(requested: &str, prefix: &str, taken: impl Fn(&str) -> bool) -> Result<String, Fault> {
    if requested.is_empty() {
        return (1..=u32::MAX).map(|n| format!("{prefix}-{n}")).find(|id| !taken(id)).ok_or_else(|| refusal("nest3d.id.taken", "no free id"));
    }
    if taken(requested) {
        return Err(refusal("nest3d.id.taken", "the id is already in use"));
    }
    Ok(requested.to_string())
}

fn number<T: std::str::FromStr>(value: &str) -> Result<T, Fault> {
    value.trim().parse().map_err(|_| invalid(format!("'{value}' is not a valid value")))
}

fn finite(value: &str) -> Result<f64, Fault> {
    number::<f64>(value).and_then(|value| if value.is_finite() { Ok(value) } else { Err(invalid("the number is not finite")) })
}

fn optional<T>(value: &str, parse: impl Fn(&str) -> Result<T, Fault>) -> Result<Option<T>, Fault> {
    if value.trim().is_empty() { Ok(None) } else { parse(value).map(Some) }
}

fn optional_text(value: &str) -> Option<String> {
    Some(value.to_string()).filter(|value| !value.is_empty())
}

fn count(value: u64) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

fn changed_part(mut part: Part3d, field: &str, value: &str) -> Result<Part3d, Fault> {
    match field {
        "label" => part.label = optional_text(value),
        "quantity" => part.quantity = number(value)?,
        "priority" => part.priority = number(value)?,
        "value" => part.value = finite(value)?,
        "mass" => part.mass = finite(value)?,
        "orientation" => {
            part.orientation = match value.trim() {
                "fixed" => Orientation3d::Fixed,
                "upright" => Orientation3d::Upright,
                "quarter" => Orientation3d::Quarter,
                "free" => Orientation3d::Free,
                _ => return Err(invalid("the orientation is fixed, upright, quarter or free")),
            }
        }
        "stackable" => part.stackable = number(value)?,
        "fragile" => part.fragile = number(value)?,
        "maxLoad" => part.max_load = optional(value, finite)?,
        "group" => part.group = optional_text(value),
        "unloadOrder" => part.unload_order = optional(value, number)?,
        "clearance" => part.clearance = optional(value, finite)?,
        "material" => part.material = optional_text(value),
        "allowedContainers" => part.allowed_container_ids = value.split(',').map(str::trim).filter(|id| !id.is_empty()).map(str::to_string).collect(),
        "width" | "depth" | "height" => {
            let size = finite(value)?;
            let Shape3d::Box { width, depth, height } = &mut part.shape else { return Err(invalid("only a box has a size")) };
            *match field {
                "width" => width,
                "depth" => depth,
                _ => height,
            } = size;
        }
        _ => return Err(invalid(format!("a part has no field '{field}'"))),
    }
    part.validate().map_err(|message| refusal("nest3d.document.invalid", message))?;
    Ok(part)
}

fn changed_container(mut container: Container3d, field: &str, value: &str) -> Result<Container3d, Fault> {
    match field {
        "label" => container.label = optional_text(value),
        "quantity" => container.quantity = number(value)?,
        "cost" => container.cost = finite(value)?,
        "maxMass" => container.max_mass = optional(value, finite)?,
        "wallClearance" => container.wall_clearance = finite(value)?,
        "material" => container.material = optional_text(value),
        "loadingSide" => {
            container.loading_side = match value.trim() {
                "Top" => LoadingSide::Top,
                "PlusX" => LoadingSide::PlusX,
                "MinusX" => LoadingSide::MinusX,
                "PlusY" => LoadingSide::PlusY,
                "MinusY" => LoadingSide::MinusY,
                _ => return Err(invalid("the loading side is Top, PlusX, MinusX, PlusY or MinusY")),
            }
        }
        "width" | "depth" | "height" | "radius" => {
            let size = finite(value)?;
            match (&mut container.shape, field) {
                (ContainerShape3d::Box { width, .. }, "width") => *width = size,
                (ContainerShape3d::Box { depth, .. }, "depth") => *depth = size,
                (ContainerShape3d::Box { height, .. } | ContainerShape3d::Cylinder { height, .. }, "height") => *height = size,
                (ContainerShape3d::Cylinder { radius, .. }, "radius") => *radius = size,
                _ => return Err(invalid(format!("this container has no {field}"))),
            }
        }
        _ => return Err(invalid(format!("a container has no field '{field}'"))),
    }
    container.validate().map_err(|message| refusal("nest3d.document.invalid", message))?;
    Ok(container)
}

fn changed_rules(mut rules: Rules3d, field: &str, value: &str) -> Result<Rules3d, Fault> {
    match field {
        "clearance" => rules.clearance = finite(value)?,
        "objective" => {
            rules.objective = [Objective3d::MinimiseExtent, Objective3d::MinimiseCount, Objective3d::MinimiseCost, Objective3d::MaximiseValue].into_iter().find(|objective| crate::scene::words::objective_token(*objective) == value.trim()).ok_or_else(|| invalid("unknown objective"))?;
        }
        "minSupportRatio" => rules.min_support_ratio = finite(value)?,
        "gravity" => rules.gravity = number(value)?,
        "balanceX" | "balanceY" => {
            rules.balance = match optional(value, finite)? {
                None => None,
                Some(offset) => {
                    let mut balance = rules.balance.unwrap_or(Balance { max_offset_x: offset, max_offset_y: offset });
                    *if field == "balanceX" { &mut balance.max_offset_x } else { &mut balance.max_offset_y } = offset;
                    Some(balance)
                }
            }
        }
        "lifoUnload" => rules.lifo_unload = number(value)?,
        "noInterlocking" => rules.no_interlocking = number(value)?,
        "cavityNesting" => rules.cavity_nesting = number(value)?,
        "workLimit" => rules.work_limit = optional(value, number)?,
        "seed" => rules.seed = number(value)?,
        _ => return Err(invalid(format!("there is no rule '{field}'"))),
    }
    rules.validate().map_err(|message| refusal("nest3d.document.invalid", message))?;
    Ok(rules)
}

/// 🕹️ Writes `ids` into the one selection through the framework's interaction verb.
pub fn select_effect(ids: &[String], merge: &str) -> semio_plugin::Effect {
    let text = |value: &str| semio_framework_pack_json::Value::String(value.into());
    let targets: Vec<semio_framework_pack_json::Value> = ids.iter().map(|id| semio_framework_pack_json::object([("granularity".into(), text(panels::artifact::granularity(id))), ("id".into(), text(id))])).collect();
    let args = semio_framework_pack_json::object([("domainId".into(), text(DOMAIN)), ("targets".into(), text(&semio_framework_pack_json::to_string(&semio_framework_pack_json::array(targets)))), ("merge".into(), text(merge)), ("method".into(), text("pick"))]);
    semio_plugin::Effect::DispatchAction { req: semio_plugin::RequestId(0), action: semio_plugin::INTERACTION_SELECT_ACTION_ID.into(), args: Some(semio_framework_pack_json::to_dsl_value(&args)), delay_ms: 0 }
}

fn held(keys: Vec<String>, transient: &Nest3dTransient) -> (Vec<Nest3dTransientMutation>, Vec<Nest3dPresenceMutation>) {
    (vec![Nest3dTransientMutation::SetGesture(SetGesture { held: keys.clone(), measure: transient.measure.clone() })], vec![Nest3dPresenceMutation::SetHeld { keys }])
}

fn measured(measure: Vec<f64>, transient: &Nest3dTransient) -> Vec<Nest3dTransientMutation> {
    vec![Nest3dTransientMutation::SetGesture(SetGesture { held: transient.held.clone(), measure })]
}

/// 🖱️ A finished gizmo gesture releases what the keyboard held.
fn released(mutations: Vec<Nest3dMutation>, transient: &Nest3dTransient) -> Outcome {
    let (next, presence) = held(Vec::new(), transient);
    Outcome { transient: next, presence, ..Outcome::document(mutations) }
}

fn axis_of(axis: &str) -> Result<usize, Fault> {
    ["x", "y", "z"].iter().position(|name| *name == axis).ok_or_else(|| invalid("the axis is x, y or z"))
}

fn settings(config: &Nest3dConfig, edit: impl FnOnce(&mut ChangeSettings)) -> Nest3dConfigMutation {
    let mut next = ChangeSettings { pin_on_drop: config.pin_on_drop, snapping: config.snapping, show_labels: config.show_labels, active_tool: config.active_tool.clone() };
    edit(&mut next);
    Nest3dConfigMutation::ChangeSettings(next)
}

/// 🎥️ The pose of the pane's camera, framed from the document while none is set.
pub fn orbit_of(document: &Nest3dSnapshot, config: &Nest3dConfig) -> Orbit {
    if config.orbit_distance > 0.0 {
        return Orbit { target: [config.orbit_target_x, config.orbit_target_y, config.orbit_target_z], yaw: config.orbit_yaw, pitch: config.orbit_pitch, distance: config.orbit_distance };
    }
    let (min, max) = crate::scene::paint::extent(document);
    let span = (0..3).map(|i| max[i] - min[i]).fold(1000.0, f64::max);
    Orbit { target: [0, 1, 2].map(|i| (min[i] + max[i]) / 2.0), yaw: 0.6, pitch: 0.6, distance: span * 2.2 }
}

fn camera(orbit: Orbit) -> Outcome {
    Outcome::config(Nest3dConfigMutation::ChangeCamera(ChangeCamera { orbit_target_x: orbit.target[0], orbit_target_y: orbit.target[1], orbit_target_z: orbit.target[2], orbit_yaw: orbit.yaw, orbit_pitch: orbit.pitch, orbit_distance: orbit.distance }))
}

fn view(config: &Nest3dConfig, edit: impl FnOnce(&mut ChangeView)) -> Outcome {
    let mut next = ChangeView { section_axis: config.section_axis.clone(), section_fraction: config.section_fraction, load_step: config.load_step };
    edit(&mut next);
    Outcome::config(Nest3dConfigMutation::ChangeView(next))
}

/// 🛠️ The settings under the tool the shell has armed: the tool bar is view state of the host, so it outranks the stored tool; a tool without a canvas gesture of its own keeps moving and rotating.
pub fn armed(config: &Nest3dConfig, tool: Option<&str>) -> Nest3dConfig {
    let active_tool = match tool {
        Some("measure") => tools::measure::TOOL_ID,
        Some(_) => tools::transform::TOOL_ID,
        None => return config.clone(),
    };
    Nest3dConfig { active_tool: active_tool.into(), ..config.clone() }
}

/// ✏️ Runs one command.
pub fn dispatch(command: &Nest3dEditorCommand, session: &Session<'_>) -> Result<Outcome, Fault> {
    use Nest3dEditorCommand as C;
    let document = session.document;
    let selection = session.selection;
    let config = session.config;
    let transient = session.transient;
    Ok(match command {
        C::AddPart { id, label, width, depth, height, quantity, mass } => {
            let id = fresh_id(id, "part", |candidate| document.part(candidate).is_some())?;
            let part = Part3d { id, label: label.clone().filter(|label| !label.is_empty()), shape: Shape3d::Box { width: *width, depth: *depth, height: *height }, quantity: count(*quantity), mass: *mass, stackable: true, ..Part3d::default() };
            part.validate().map_err(|message| refusal("nest3d.document.invalid", message))?;
            Outcome::document(vec![Nest3dMutation::CreatePart(CreatePart { part })])
        }
        C::DeletePart { id } => Outcome::document(vec![Nest3dMutation::DeletePart(DeletePart { id: part_id(document, id, selection)? })]),
        C::ChangePart { id, field, value } => {
            let id = part_id(document, id, selection)?;
            let Some(before) = document.part(&id) else { return Ok(Outcome::default()) };
            let part = changed_part(before.clone(), field, value)?;
            Outcome::document(if part == *before { Vec::new() } else { vec![Nest3dMutation::ChangePart(ChangePart { part })] })
        }
        C::AddContainer { id, label, width, depth, height, quantity, cost } => {
            let id = fresh_id(id, "container", |candidate| document.container(candidate).is_some())?;
            let container = Container3d { id, label: label.clone().filter(|label| !label.is_empty()), shape: ContainerShape3d::Box { width: *width, depth: *depth, height: *height }, quantity: count(*quantity), cost: *cost, ..Container3d::default() };
            container.validate().map_err(|message| refusal("nest3d.document.invalid", message))?;
            Outcome::document(vec![Nest3dMutation::CreateContainer(CreateContainer { container })])
        }
        C::DeleteContainer { id } => Outcome::document(vec![Nest3dMutation::DeleteContainer(DeleteContainer { id: container_id(document, id, selection)? })]),
        C::ChangeContainer { id, field, value } => {
            let id = container_id(document, id, selection)?;
            let Some(before) = document.container(&id) else { return Ok(Outcome::default()) };
            let container = changed_container(before.clone(), field, value)?;
            Outcome::document(if container == *before { Vec::new() } else { vec![Nest3dMutation::ChangeContainer(ChangeContainer { container })] })
        }
        C::ChangeRules { field, value } => {
            let rules = changed_rules(document.rules.clone(), field, value)?;
            Outcome::document(if rules == document.rules { Vec::new() } else { vec![Nest3dMutation::ChangeRules(ChangeRules { rules })] })
        }
        C::MovePlacements { keys, dx, dy, dz } => Outcome::document(operations::shift(document, &named(keys, selection), [*dx, *dy, *dz])),
        C::TranslateSelection { ids, dx, dy, dz } => released(operations::drop_by(document, &named(ids, selection), [*dx, *dy, *dz].map(|d| d / UNIT), config.pin_on_drop, config.snapping), transient),
        C::RotateSelection { ids, ax, ay, az, angle } => {
            let by = axis_angle([*ax, *ay, *az], *angle).ok_or_else(|| invalid("the rotation has no axis"))?;
            released(operations::turn(document, &named(ids, selection), by, true), transient)
        }
        C::Nudge { direction, far } => {
            let step = operations::NUDGE_MM[usize::from(*far)];
            let delta = match direction.as_str() {
                "left" => [-step, 0.0, 0.0],
                "right" => [step, 0.0, 0.0],
                "front" => [0.0, -step, 0.0],
                "back" => [0.0, step, 0.0],
                "up" => [0.0, 0.0, step],
                "down" => [0.0, 0.0, -step],
                _ => return Err(invalid("unknown direction")),
            };
            Outcome::document(operations::shift(document, selection, delta))
        }
        C::RotatePlacements { keys, degrees, axis } => {
            let mut about = [0.0; 3];
            about[axis_of(axis)?] = 1.0;
            let by = axis_angle(about, degrees.to_radians()).ok_or_else(|| invalid("the angle is not finite"))?;
            Outcome::document(if degrees.rem_euclid(360.0) == 0.0 { Vec::new() } else { operations::turn(document, &named(keys, selection), by, false) })
        }
        C::RotateQuarter { turn } => {
            let (axis, degrees) = match turn.as_str() {
                "left" => ([0.0, 0.0, 1.0], 90.0_f64),
                "right" => ([0.0, 0.0, 1.0], -90.0),
                "tip" => ([1.0, 0.0, 0.0], 90.0),
                _ => return Err(invalid("unknown turn")),
            };
            let by = axis_angle(axis, degrees.to_radians()).ok_or_else(|| invalid("unknown turn"))?;
            Outcome::document(operations::turn(document, selection, by, false))
        }
        C::Mirror { keys, axis } => Outcome::document(operations::mirror(document, &named(keys, selection), axis_of(axis)?)),
        C::Align { edge } => {
            let (axis, side) = match edge.as_str() {
                "left" => (0, -1),
                "right" => (0, 1),
                "front" => (1, -1),
                "back" => (1, 1),
                "bottom" => (2, -1),
                "top" => (2, 1),
                "centre-x" => (0, 0),
                "centre-y" => (1, 0),
                _ => return Err(invalid("unknown edge")),
            };
            Outcome::document(operations::align(document, selection, axis, side))
        }
        C::Distribute { axis } => Outcome::document(operations::distribute(document, selection, axis_of(axis)?)),
        C::Compact { keys } => Outcome::document(operations::compact(document, &named(keys, selection)).map_err(|error| refusal("nest3d.fill.refused", error.id()))?),
        C::FillRemaining => Outcome::document(operations::fill_remaining(document).map_err(|message| refusal("nest3d.fill.refused", message))?),
        C::Duplicate { keys } => Outcome::document(operations::duplicate(document, &named(keys, selection))),
        C::Unplace { keys } => Outcome::document(operations::unplace(document, &named(keys, selection))),
        C::Pin { keys } => Outcome::document(operations::set_pinned(document, &named(keys, selection), true)),
        C::Unpin { keys } => Outcome::document(operations::set_pinned(document, &named(keys, selection), false)),
        C::PinAll => Outcome::document(operations::set_all_pinned(document, true)),
        C::UnpinAll => Outcome::document(operations::set_all_pinned(document, false)),
        C::ClearUnpinned => Outcome::document(operations::clear_unpinned(document)),
        C::SelectStep { forward } => {
            let ids: Vec<String> = bodies(document, &document.placements).into_iter().map(|body| body.id).collect();
            if ids.is_empty() {
                return Ok(Outcome::default());
            }
            let next = match ids.iter().position(|id| selection.contains(id)) {
                Some(index) => (index + if *forward { 1 } else { ids.len() - 1 }) % ids.len(),
                None => if *forward { 0 } else { ids.len() - 1 },
            };
            Outcome { presence: vec![Nest3dPresenceMutation::SetSelection { keys: vec![ids[next].clone()] }], ..Outcome::effect(select_effect(std::slice::from_ref(&ids[next]), "replace")) }
        }
        C::ToggleSetting { setting } => match setting.as_str() {
            "pin-on-drop" => Outcome::config(settings(config, |next| next.pin_on_drop = !next.pin_on_drop)),
            "snapping" => Outcome::config(settings(config, |next| next.snapping = !next.snapping)),
            "labels" => Outcome::config(settings(config, |next| next.show_labels = !next.show_labels)),
            _ => return Err(invalid("unknown setting")),
        },
        C::SetTool { tool } => {
            let mut outcome = Outcome { transient: measured(Vec::new(), transient), ..Outcome::config(settings(config, |next| next.active_tool = tool.clone())) };
            outcome.emit.effects.push(semio_plugin::Effect::SetActiveTool { tool_id: tool.clone() });
            outcome
        }
        C::ToggleHold => {
            let keys = if transient.held.is_empty() { selection.to_vec() } else { Vec::new() };
            let (next, presence) = held(keys, transient);
            Outcome { transient: next, presence, ..Outcome::default() }
        }
        C::Measure { ax, ay, az, bx, by, bz } => Outcome { transient: measured(vec![*ax, *ay, *az, *bx, *by, *bz], transient), ..Outcome::default() },
        C::MeasureSelection => {
            let centres: Vec<[f64; 3]> = bodies(document, &document.placements).into_iter().filter(|body| selection.contains(&body.id)).map(|body| body.centre()).take(2).collect();
            let [from, to] = centres.as_slice() else { return Err(invalid("select two copies to measure between")) };
            Outcome { transient: measured(from.iter().chain(to).copied().collect(), transient), ..Outcome::default() }
        }
        C::CancelGesture => {
            let (_, presence) = held(Vec::new(), transient);
            Outcome { transient: vec![Nest3dTransientMutation::SetGesture(SetGesture { held: Vec::new(), measure: Vec::new() })], presence, ..Outcome::default() }
        }
        C::SetCamera { position, target } => {
            let ([px, py, pz], [tx, ty, tz]) = (position.as_slice(), target.as_slice()) else { return Err(invalid("a camera has a position and a target")) };
            let arm = [px - tx, py - ty, pz - tz];
            let distance = arm.iter().map(|c| c * c).sum::<f64>().sqrt();
            if !(distance.is_finite() && distance > 0.0) {
                return Ok(Outcome::default());
            }
            camera(Orbit { target: [*tx, *ty, *tz].map(|c| c / UNIT), yaw: arm[0].atan2(-arm[1]), pitch: (arm[2] / distance).clamp(-1.0, 1.0).asin(), distance: distance / UNIT })
        }
        C::Orbit { step } => {
            let mut orbit = orbit_of(document, config);
            match step.as_str() {
                "left" => orbit.yaw -= 0.2,
                "right" => orbit.yaw += 0.2,
                "up" => orbit.pitch = (orbit.pitch + 0.2).min(1.5),
                "down" => orbit.pitch = (orbit.pitch - 0.2).max(-1.5),
                "in" => orbit.distance /= 1.25,
                "out" => orbit.distance *= 1.25,
                "frame" => orbit = Orbit::default(),
                _ => return Err(invalid("unknown camera step")),
            }
            camera(orbit)
        }
        C::Section { step } => view(config, |next| match step.as_str() {
            "forward" => next.section_fraction = (next.section_fraction + 0.05).min(1.0),
            "back" => next.section_fraction = (next.section_fraction - 0.05).max(0.0),
            "off" => next.section_axis = "none".into(),
            axis => next.section_axis = if next.section_axis == axis { "none".into() } else { axis.into() },
        }),
        C::LoadStep { step, value } => {
            let total = document.placements.len() as u64;
            let current = if config.load_step == 0 { total } else { config.load_step.min(total) };
            view(config, |next| {
                next.load_step = match step.as_str() {
                    "next" => (current + 1).min(total),
                    "previous" => current.saturating_sub(1).max(1),
                    "set" => (*value).min(total),
                    _ => 0,
                }
            })
        }
        C::ImportDocument { format, content, id, quantity, scale } => Outcome::document(exchange::import(document, format, content, id, *quantity, *scale, session.locale)?),
        C::ExportDocument { format, language } => {
            let (filename, mime, data, encoding) = exchange::export_document(document, format, language, session.locale)?;
            Outcome::effect(semio_plugin::Effect::DownloadMediaExport { filename, mime_type: mime.into(), data, encoding })
        }
        C::SetActiveExample { example_id } => {
            use crate::examples::{additive_build_volume, loaded_container, mixed_carton_pallet};
            let next = match example_id.as_str() {
                mixed_carton_pallet::ID => mixed_carton_pallet::snapshot(),
                loaded_container::ID => loaded_container::snapshot(),
                additive_build_volume::ID => additive_build_volume::snapshot(),
                _ => return Err(refusal("nest3d.example.unknown", "no such example")),
            };
            Outcome::document(exchange::replace(document, next))
        }
        C::NestStart => match session.window_id {
            Some(window) => Outcome::effect(tools::nest::start_effect(window)),
            None => return Err(refusal("nest3d.window.missing", "a run starts from a window")),
        },
    })
}
