//! ⌨️ Command arguments and dispatch of the norm app surface: the argument readers and the dispatch helpers. See [`super`].

use super::*;

//#region 🔖️Commands
/// 📤️ Commits a bundle of targeted semantic mutations as one edit: a value-tree edit resolves to its one kind via [`NormEditRules::resolve`], bundled here
/// into a single undo entry whose history row is labelled by its leaves' `SemanticMutation::label` (design §20.4, §20.6).
pub fn commit_snapshot_fields<M>(mutations: Vec<M>) -> Result<Emit<M, NoConfigMutation>, Fault> {
    Ok(Emit::mutations(mutations))
}

/// 🔢️ A whole non-negative number whichever way the sender wrote it (`4`, `4.0`, `4e0`): shells and controls differ in the integer or float width they emit.
fn whole_arg(value: &semio_framework_value::DslValue) -> Option<u64> {
    value.as_u64().or_else(|| value.as_f64().filter(|float| float.is_finite() && float.fract() == 0.0 && (0.0..=u32::MAX as f64).contains(float)).map(|float| float as u64))
}

/// 📍️ The optional row position of a `pasteEntities` (`at`) or `moveEntity` (`to`) payload: absent, or a whole number within `u32`.
pub fn position_arg(args: Option<&semio_framework_value::DslValue>, key: &str) -> Result<Option<u32>, String> {
    args.and_then(|value| value.get(key)).map(|at| whole_arg(at).and_then(|at| u32::try_from(at).ok()).ok_or_else(|| format!("'{key}' must be a whole non-negative number"))).transpose()
}

/// 🎯️ Builds the args-side of an app's `command_from_action` bridge for `selected-check` — the shells
/// still speak `{action,args}` for chrome actions.
pub fn selected_check_id_arg(args: Option<&semio_framework_value::DslValue>) -> Option<String> {
    args.and_then(|value| value.get("id")).and_then(semio_framework_value::DslValue::as_str).map(str::to_owned)
}

/// 🎯️ Path argument used by `setField` / `insertItem` / `removeItem`.
pub fn path_arg(args: Option<&semio_framework_value::DslValue>) -> String {
    args.and_then(|value| value.get("path"))
        .and_then(|value| if let semio_framework_value::DslValue::String(raw) = value { Some(raw.clone()) } else { Some(semio_framework_pack_json::to_json_string(value)) })
        .unwrap_or_default()
}

/// 🎯️ The index of an `insertItem`, `removeItem`, `applyRemedy` or `previewRemedy` payload under its camel or snake case key: `0` when absent, refused unless it is a whole number within `u32`.
pub fn index_arg(args: Option<&semio_framework_value::DslValue>, key: &str) -> Result<u32, String> {
    let snake: String = key.chars().flat_map(|c| if c.is_ascii_uppercase() { vec!['_', c.to_ascii_lowercase()] } else { vec![c] }).collect();
    let present = if args.is_some_and(|value| value.get(key).is_some()) { key } else { &snake };
    position_arg(args, present).map(Option::unwrap_or_default)
}

/// 🎯️ Optional value argument — host control merges under `value`; the typed command's own projection carries the JSON text as `valueJson` (or `value_json`); absent ⇒ JSON null.
pub fn value_arg_json(args: Option<&semio_framework_value::DslValue>) -> String {
    let text = |key: &str| args.and_then(|value| value.get(key)).and_then(semio_framework_value::DslValue::as_str).map(str::to_owned);
    match args.and_then(|value| value.get("value")) {
        Some(value) => semio_framework_pack_json::to_json_string(value),
        None => match args.and_then(|value| value.get("valueJsonChunks")) {
            Some(semio_framework_value::DslValue::Array(chunks)) => chunks.iter().map(|chunk| chunk.as_str()).collect::<Option<Vec<_>>>().map(|chunks| chunks.concat()).unwrap_or_default(),
            Some(_) => String::new(),
            None => text("valueJson").or_else(|| text("value_json")).unwrap_or_else(|| "null".into()),
        },
    }
}

/// 🎯️ `applyRemedy.checkId` (also accepts `check_id`).
pub fn check_id_arg(args: Option<&semio_framework_value::DslValue>) -> String {
    args.and_then(|value| value.get("checkId").or_else(|| value.get("check_id")))
        .and_then(|value| if let semio_framework_value::DslValue::String(raw) = value { Some(raw.clone()) } else { Some(semio_framework_pack_json::to_json_string(value)) })
        .unwrap_or_default()
}

fn dsl_value_from_json(json: &str) -> Result<semio_framework_value::DslValue, String> {
    semio_framework_pack_json::from_json_str::<semio_framework_value::DslValue>(json, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| error.to_string())
}

/// 0️⃣ The reason a draft writes at the stated-zero field of an entry: JSON text or null as such, any other text as it stands.
fn stated_reason(path: &str, value_json: &str) -> Option<semio_framework_value::DslValue> {
    use semio_framework_value::DslValue;
    path.ends_with(semio_s_plugin_norm_compliance::STATED_ZERO_FIELD)
        .then(|| dsl_value_from_json(value_json).ok().filter(|value| matches!(value, DslValue::String(_) | DslValue::Null)).unwrap_or_else(|| DslValue::String(value_json.to_owned())))
}

/// ✏️ Shared `setField` handler body used by every family's command leaf.
pub fn dispatch_set_field<D, M, F>(document: &D, path: &str, value_json: &str, resolve: F) -> Result<Emit<M, NoConfigMutation>, Fault>
where
    D: semio_framework_value::ToValue,
    F: FnOnce(&D, &NormEdit) -> Result<Vec<M>, String>,
{
    let value = stated_reason(path, value_json).map_or_else(|| dsl_value_from_json(value_json), Ok).map_err(|error| Fault::new(FaultOrigin::App, FaultCode::new("norm.editor.set-field-value"), error))?;
    handle_set_field(document, path, value, resolve)
}

/// ➕ Shared `insertItem` handler body.
pub fn dispatch_insert_item<D, M, F>(document: &D, path: &str, index: usize, value_json: Option<&str>, resolve: F) -> Result<Emit<M, NoConfigMutation>, Fault>
where
    F: FnOnce(&D, &NormEdit) -> Result<Vec<M>, String>,
{
    let value = match value_json {
        Some(json) if json != "null" => Some(dsl_value_from_json(json).map_err(|error| Fault::new(FaultOrigin::App, FaultCode::new("norm.editor.insert-item-value"), error))?),
        _ => None,
    };
    handle_insert_item(document, path, index, value, resolve)
}

/// ➖ Shared `removeItem` handler body.
pub fn dispatch_remove_item<D, M, F>(document: &D, path: &str, index: usize, resolve: F) -> Result<Emit<M, NoConfigMutation>, Fault>
where
    F: FnOnce(&D, &NormEdit) -> Result<Vec<M>, String>,
{
    handle_remove_item(document, path, index, resolve)
}

/// 🩹 Shared `applyRemedy` handler body.
pub fn dispatch_apply_remedy<Fam, Map>(document: &Fam::Document, check_id: &str, remedy_index: usize, resolve: Map) -> Result<Emit<Fam::Mutation, NoConfigMutation>, Fault>
where
    Fam: NormFamily,
    Fam::Document: Clone + semio_framework_value::ToValue,
    Fam::Mutation: protocol::Mutation<Fam::Document> + protocol::ColdMutation<Fam::Document> + semio_framework_value::retirement::RetireOwned,
    Map: FnMut(&Fam::Document, &NormEdit) -> Result<Vec<Fam::Mutation>, String>,
{
    handle_apply_remedy::<Fam, Map>(document, check_id, remedy_index, resolve)
}
//#endregion 🔖️Commands

//#region 🫧️LiveCommands
/// 🧾️ The live-editing tool ids, appended to an app's `app_commands!` rows after [`NORM_RETAINED_TOOL_IDS`] (append only, no reordering).
pub const NORM_LIVE_TOOL_IDS: &[&str] = &["setFields", "previewRemedy", "clearPreview", "cancelEvaluation", "evaluateUnits", "viewportAct", "copyEntities", "duplicateEntities", "pasteEntities", "moveEntity", "deleteEntities"];


/// 🧭️ Why an evaluation was requested; drives scheduling priority only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EvalReason {
    Edit,
    Commit,
    Remedy,
    Manual,
}

/// 🫧️ One parsed live-editing command: `setFields` is the only one that touches the document, all others stay in the ephemeral lanes.
#[derive(Clone, Debug, PartialEq)]
pub enum LiveCommand {
    SetFields { writes: Vec<FieldWrite> },
    PreviewRemedy { check_id: String, index: usize, option: usize },
    PreviewInsert { spec: Option<String>, at: Option<[f64; 3]>, free: bool },
    ClearPreview,
    CancelEvaluation,
    EvaluateUnits { units: Option<Vec<String>>, reason: EvalReason },
    CopyEntities { collection: String, ids: Vec<String> },
    DuplicateEntities { collection: String, ids: Vec<String> },
    PasteEntities { clip_json: String, at: Option<usize> },
    MoveEntity { path: String, id: String, target: MoveTarget },
    DeleteEntities { collection: String, ids: Vec<String> },
}

/// ↕️ Where a reordered row goes: to a position, onto the row it was dropped on, or one step up or down (the keyboard, touch and screen-reader alternative to the drag).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MoveTarget {
    To(usize),
    Over(String),
    Step(isize),
}

impl EvalReason {
    /// 🏷️ Returns the canonical evaluation reason token.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Edit => "edit",
            Self::Commit => "commit",
            Self::Remedy => "remedy",
            Self::Manual => "manual",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "edit" => Some(Self::Edit),
            "commit" => Some(Self::Commit),
            "remedy" => Some(Self::Remedy),
            "manual" => Some(Self::Manual),
            _ => None,
        }
    }
}

/// 🗃️ The writes of a bulk edit: `args.collection`, `args.ids` (one row id per line), `args.field` and the new `args.value` become one `{path, value}` per row (`beams[id=b1].xM`); `None` unless all four are there and at least one id is.
pub fn bulk_writes_arg(args: Option<&semio_framework_value::DslValue>) -> Option<semio_framework_value::DslValue> {
    let args = args?;
    let (collection, field, ids, value) = (args.get("collection")?.as_str()?, args.get("field")?.as_str()?, args.get("ids")?.as_str()?, args.get("value")?);
    let writes: Vec<semio_framework_value::DslValue> = ids
        .lines()
        .filter(|id| !id.is_empty())
        .map(|id| semio_framework_value::DslValue::object(vec![("path".to_string(), semio_framework_value::DslValue::String(format!("{collection}[id={id}].{field}"))), ("value".to_string(), value.clone())]))
        .collect();
    (!writes.is_empty()).then(|| semio_framework_value::DslValue::Array(writes))
}

/// ✍️ Reads `args.writes: [{path, value}]` (or the bulk form, see [`bulk_writes_arg`]); every entry needs a non-empty string path and a value.
pub fn writes_arg(args: Option<&semio_framework_value::DslValue>) -> Result<Vec<FieldWrite>, String> {
    let bulk = bulk_writes_arg(args);
    let items = args.and_then(|value| value.get("writes")).or(bulk.as_ref()).and_then(semio_framework_value::DslValue::as_array).ok_or("setFields needs a 'writes' array")?;
    items
        .iter()
        .map(|item| {
            let path = item.get("path").and_then(semio_framework_value::DslValue::as_str).filter(|path| !path.is_empty()).ok_or("every write needs a non-empty 'path'")?;
            let value = item.get("value").cloned().ok_or_else(|| format!("write '{path}' needs a 'value'"))?;
            Ok(FieldWrite { path: path.to_string(), value })
        })
        .collect()
}

/// 🏷️ Reads `args.collection` and the non-empty `args.ids` string array of an entity command.
pub fn entities_arg(args: Option<&semio_framework_value::DslValue>) -> Result<(String, Vec<String>), String> {
    let collection = args.and_then(|value| value.get("collection")).and_then(semio_framework_value::DslValue::as_str).filter(|collection| !collection.is_empty()).ok_or("an entity command needs a 'collection'")?.to_string();
    let ids: Vec<String> = args
        .and_then(|value| value.get("ids"))
        .and_then(semio_framework_value::DslValue::as_array)
        .ok_or("an entity command needs an 'ids' array")?
        .iter()
        .map(|id| id.as_str().map(str::to_string).ok_or_else(|| "every entity id must be a string".to_string()))
        .collect::<Result<_, _>>()?;
    if ids.is_empty() {
        return Err("an entity command needs at least one id".into());
    }
    Ok((collection, ids))
}

/// ↕️ Reads `args.path`, `args.id` and exactly one of `args.to` (a position), `args.over` (the id of the row dropped on) or `args.step` (`-1` up, `1` down).
pub fn move_arg(args: Option<&semio_framework_value::DslValue>) -> Result<LiveCommand, String> {
    let text = |key: &str| args.and_then(|value| value.get(key)).and_then(semio_framework_value::DslValue::as_str).filter(|text| !text.is_empty()).map(str::to_string);
    let number = |key: &str| args.and_then(|value| value.get(key)).and_then(semio_framework_value::DslValue::as_f64);
    let path = text("path").ok_or("moveEntity needs a 'path'")?;
    let id = text("id").ok_or("moveEntity needs an 'id'")?;
    let target = move_target(position_arg(args, "to")?, text("over").as_deref(), number("step"))?;
    Ok(LiveCommand::MoveEntity { path, id, target })
}

/// 🎯️ Decodes the original evaluation selection and validates its scheduling reason.
pub fn evaluation_args(args: Option<&semio_framework_value::DslValue>) -> Result<(Option<Vec<String>>, EvalReason), String> {
    if args.is_some_and(|value| !value.is_null() && !matches!(value, semio_framework_value::DslValue::Object(_))) { return Err("evaluation arguments must be an object".into()); }
    let reason = match args.and_then(|value| value.get("reason")) {
        None => EvalReason::Manual,
        Some(value) if value.is_null() => EvalReason::Manual,
        Some(value) => EvalReason::parse(value.as_str().ok_or("evaluation reason must be a string")?).ok_or("unknown evaluation reason")?,
    };
    Ok((units_arg(args)?, reason))
}

/// 🧩️ Reads the optional `args.units: [UnitId]`; absent means the whole plan.
pub fn units_arg(args: Option<&semio_framework_value::DslValue>) -> Result<Option<Vec<String>>, String> {
    args.and_then(|value| value.get("units"))
        .filter(|units| !units.is_null())
        .map(|units| units.as_array().ok_or("'units' must be an array")?.iter().map(|unit| unit.as_str().map(str::to_string).ok_or_else(|| "every unit id must be a string".to_string())).collect())
        .transpose()
}

/// 🕹️ The gesture JSON of a `setFields` call: the `gesture` object, else the arguments themselves when a pointer phase or a key came with a handle (what the surface bindings and the host merge).
pub fn gesture_json_arg(args: Option<&semio_framework_value::DslValue>) -> Option<String> {
    let args = args?;
    args.get("gesture").map(semio_framework_pack_json::to_json_string).or_else(|| (args.get("handle").is_some() && (args.get("phase").is_some() || args.get("key").is_some())).then(|| semio_framework_pack_json::to_json_string(&typed_entry(args))))
}

/// ⌨️ A text `value` that a bound input committed with an Enter gesture becomes the typed `entry` of that gesture, so an inline cell and the dimension-line entry of a drag are one input path; any other arguments stay as they are.
fn typed_entry(args: &semio_framework_value::DslValue) -> semio_framework_value::DslValue {
    let enter = args.get("key").and_then(semio_framework_value::DslValue::as_str) == Some("Enter");
    match (enter, args.get("entry"), args.get("value").and_then(semio_framework_value::DslValue::as_str), args) {
        (true, None, Some(text), semio_framework_value::DslValue::Object(fields)) => semio_framework_value::DslValue::object(fields.iter().cloned().chain(std::iter::once(("entry".to_string(), semio_framework_value::DslValue::String(text.to_string())))).collect::<Vec<_>>()),
        _ => args.clone(),
    }
}

/// ➕ The insert JSON of a call: the `insert` object, else the tool named by `spec_key` (`insertSpec` for the ghost, `placeSpec` for the placement) with the merged cursor `at` and the freed snapping (`free` or Ctrl).
pub fn insert_json_arg(args: Option<&semio_framework_value::DslValue>, spec_key: &str) -> Option<String> {
    let args = args?;
    if let Some(insert) = args.get("insert") {
        return Some(semio_framework_pack_json::to_json_string(insert));
    }
    let spec = args.get(spec_key)?.clone();
    let mut members = vec![("spec".to_string(), spec)];
    if let Some(at) = args.get("at") {
        members.push(("at".to_string(), at.clone()));
    }
    let free = args.get("free").or_else(|| args.get("modifiers").and_then(|modifiers| modifiers.get("ctrl"))).and_then(semio_framework_value::DslValue::as_bool).unwrap_or(false);
    members.push(("free".to_string(), semio_framework_value::DslValue::Bool(free)));
    Some(semio_framework_pack_json::to_json_string(&semio_framework_value::DslValue::object(members)))
}

/// 👻️ Reads `args.insert: {spec?, at?: [x, y, z], free?}`, the insert-tool cursor ghost; a missing `spec` keeps the armed tool, a missing `at` arms it at the origin, `free` (Ctrl) frees the snapping.
pub fn insert_arg(args: Option<&semio_framework_value::DslValue>) -> Result<(Option<String>, Option<[f64; 3]>, bool), String> {
    let insert = args.and_then(|value| value.get("insert")).ok_or("previewInsert needs an 'insert' object")?;
    let spec = insert.get("spec").and_then(semio_framework_value::DslValue::as_str).map(str::to_string);
    let at = insert
        .get("at")
        .map(|at| {
            let at = at.as_array().filter(|at| at.len() == 3).ok_or("the insert position must be [x, y, z]")?;
            let coordinate = |i: usize| at[i].as_f64().ok_or_else(|| "the insert position must be numbers".to_string());
            Ok::<_, String>([coordinate(0)?, coordinate(1)?, coordinate(2)?])
        })
        .transpose()?;
    let free = insert.get("free").and_then(semio_framework_value::DslValue::as_bool).unwrap_or(false);
    Ok((spec, at, free))
}

/// ↕️ The move target of a `moveEntity` payload (`to`, `over` and `step` as the command row carries them): exactly one of them.
pub fn move_target(to: Option<u32>, over: Option<&str>, step: Option<f64>) -> Result<MoveTarget, String> {
    match (to, over, step) {
        (Some(to), None, None) => Ok(MoveTarget::To(to as usize)),
        (None, Some(over), None) => Ok(MoveTarget::Over(over.to_owned())),
        (None, None, Some(step)) if step == 1.0 || step == -1.0 => Ok(MoveTarget::Step(step as isize)),
        (_, _, _) => Err("moveEntity needs exactly one of 'to', 'over' or 'step' (-1 or 1)".into()),
    }
}

impl LiveCommand {
    /// 🔡️ Parses a live tool id and its args; the failure names the offending argument.
    pub fn parse(id: &str, args: Option<&semio_framework_value::DslValue>) -> Result<Self, String> {
        match id {
            "setFields" => writes_arg(args).map(|writes| Self::SetFields { writes }),
            "previewRemedy" if args.and_then(|value| value.get("insert")).is_some() => insert_arg(args).map(|(spec, at, free)| Self::PreviewInsert { spec, at, free }),
            "previewRemedy" => Ok(Self::PreviewRemedy { check_id: check_id_arg(args), index: index_arg(args, "remedyIndex")? as usize, option: index_arg(args, "optionIndex")? as usize }),
            "clearPreview" => Ok(Self::ClearPreview),
            "cancelEvaluation" => Ok(Self::CancelEvaluation),
            "evaluateUnits" => {
                let (units, reason) = evaluation_args(args)?;
                Ok(Self::EvaluateUnits { units, reason })
            }
            "copyEntities" => entities_arg(args).map(|(collection, ids)| Self::CopyEntities { collection, ids }),
            "duplicateEntities" => entities_arg(args).map(|(collection, ids)| Self::DuplicateEntities { collection, ids }),
            "pasteEntities" => {
                let clip_json = args.and_then(|value| value.get("clip")).map(semio_framework_pack_json::to_json_string).ok_or("pasteEntities needs a 'clip'")?;
                Ok(Self::PasteEntities { clip_json, at: position_arg(args, "at")?.map(|at| at as usize) })
            }
            "moveEntity" => move_arg(args),
            "deleteEntities" => entities_arg(args).map(|(collection, ids)| Self::DeleteEntities { collection, ids }),
            other => Err(format!("'{other}' is not a live command")),
        }
    }

    pub fn id(&self) -> &'static str {
        match self {
            Self::SetFields { .. } => NORM_LIVE_TOOL_IDS[0],
            Self::PreviewRemedy { .. } | Self::PreviewInsert { .. } => NORM_LIVE_TOOL_IDS[1],
            Self::ClearPreview => NORM_LIVE_TOOL_IDS[2],
            Self::CancelEvaluation => NORM_LIVE_TOOL_IDS[3],
            Self::EvaluateUnits { .. } => NORM_LIVE_TOOL_IDS[4],
            Self::CopyEntities { .. } => NORM_LIVE_TOOL_IDS[6],
            Self::DuplicateEntities { .. } => NORM_LIVE_TOOL_IDS[7],
            Self::PasteEntities { .. } => NORM_LIVE_TOOL_IDS[8],
            Self::MoveEntity { .. } => NORM_LIVE_TOOL_IDS[9],
            Self::DeleteEntities { .. } => NORM_LIVE_TOOL_IDS[10],
        }
    }
}

/// 📤️ Result of one live command: store mutations for `setFields`, ephemeral lane events for the rest.
pub enum LiveOutcome<M> {
    Mutations(Emit<M, NoConfigMutation>),
    Lanes(Vec<LaneEvent>),
}

/// 🫧️ Shared live-command dispatch. `resolve` is the family's `NormEditRules::resolve`; `setFields` resolves every write against the same
/// document and emits all mutations as ONE batched edit, so a drag release is one undo step. Placement leaves go through the shared placement commit: an entity without a row is ONE insert of its `standing` pose with the written leaves.
pub fn dispatch_live_command<Fam, Map>(document: &Fam::Document, command: &LiveCommand, standing: &dyn Fn(&str) -> Option<semio_s_plugin_norm_structural_scene::projection_kit::Placement>, resolve: Map) -> Result<LiveOutcome<Fam::Mutation>, Fault>
where
    Fam: NormFamily,
    Fam::Document: Clone + semio_framework_value::ToValue,
    Fam::Mutation: protocol::Mutation<Fam::Document> + protocol::ColdMutation<Fam::Document> + semio_framework_value::retirement::RetireOwned,
    Map: FnMut(&Fam::Document, &NormEdit) -> Result<Vec<Fam::Mutation>, String>,
{
    match command {
        LiveCommand::SetFields { writes } => crate::direct_manipulation::handle_placed_fields(document, writes, standing, resolve).map(LiveOutcome::Mutations),
        LiveCommand::PreviewRemedy { check_id, index, option } => {
            let report = Fam::live_report(document, &semio_s_plugin_norm_compliance::LiveRequest::instance(semio_s_plugin_norm_compliance::incremental_evaluation::CancelToken::never()));
            let mut ghost = preview_remedy(&report, &semio_framework_value::ToValue::to_value(document), check_id, *index, *option)?;
            let numeric = report.checks.iter().find(|check| check.id == check_id.as_str())
                .and_then(|check| check.remedies.get(*index))
                .is_some_and(|remedy| matches!(remedy.bound, semio_s_plugin_norm_compliance::RemedyBound::AtLeast | semio_s_plugin_norm_compliance::RemedyBound::AtMost | semio_s_plugin_norm_compliance::RemedyBound::Exactly));
            if numeric {
                for write in &mut ghost.writes {
                    if let Some(value) = write.value.as_f64() {
                        let native = Fam::remedy_snapshot_value(&write.path, value);
                        if native.to_bits() != value.to_bits() {
                            write.value = semio_framework_value::DslValue::float(native);
                        }
                    }
                }
            }
            Ok(LiveOutcome::Lanes(vec![LaneEvent::GhostPreviewed(ghost)]))
        }
        LiveCommand::PreviewInsert { .. } => Ok(LiveOutcome::Lanes(Vec::new())),
        LiveCommand::ClearPreview => Ok(LiveOutcome::Lanes(vec![LaneEvent::DragCleared, LaneEvent::GhostCleared])),
        LiveCommand::CancelEvaluation => Ok(LiveOutcome::Lanes(vec![LaneEvent::EvalCancelled])),
        LiveCommand::CopyEntities { .. } | LiveCommand::DuplicateEntities { .. } | LiveCommand::PasteEntities { .. } | LiveCommand::MoveEntity { .. } | LiveCommand::DeleteEntities { .. } => Ok(LiveOutcome::Lanes(Vec::new())),
        LiveCommand::EvaluateUnits { units, .. } => Ok(LiveOutcome::Lanes(vec![LaneEvent::EvalStarted { units: units.clone().unwrap_or_default() }])),
    }
}
//#endregion 🫧️LiveCommands

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod live_command_tests;

/// 🧾️ Every tool id of a live Eurocode editor: the five retained tools, six live tools and five entity tools, in `app_commands!` row order.
pub const NORM_EDITOR_TOOL_IDS: &[&str] = &["setSelectedCheckId", "setField", "insertItem", "removeItem", "applyRemedy", "setFields", "previewRemedy", "clearPreview", "cancelEvaluation", "evaluateUnits", "viewportAct", "copyEntities", "duplicateEntities", "pasteEntities", "moveEntity", "deleteEntities", "exportInputs", "exportReport", "requestImport", "importFile"];

/// 🪟️ The editor tool ids every norm app declares as window ACTIONS: each one reads a window (its Results config, the pointer gesture and handles, the viewport view lane or the ghost preview).
pub const NORM_EDITOR_ACTION_IDS: &[&str] = &["setSelectedCheckId", "setFields", "previewRemedy", "clearPreview", "viewportAct", "copyEntities"];

/// 🎛️ The editor tool ids every norm app declares as whole-artifact COMMANDS (category `document`): they need nothing from one window.
pub const NORM_EDITOR_COMMAND_IDS: &[&str] = &["setField", "insertItem", "removeItem", "applyRemedy", "cancelEvaluation", "evaluateUnits", "duplicateEntities", "pasteEntities", "moveEntity", "deleteEntities", "exportInputs", "exportReport", "requestImport", "importFile"];

/// ↕️ The `MoveItem` edit of a move target against the document tree.
pub fn move_edit(tree: &semio_framework_value::DslValue, path: &str, id: &str, target: &crate::MoveTarget) -> Result<NormEdit, String> {
    match target {
        crate::MoveTarget::To(to) => crate::move_item_edit(tree, path, id, *to),
        crate::MoveTarget::Over(over) => crate::move_item_over_edit(tree, path, id, over),
        crate::MoveTarget::Step(delta) => crate::move_item_step_edit(tree, path, id, *delta),
    }
}

