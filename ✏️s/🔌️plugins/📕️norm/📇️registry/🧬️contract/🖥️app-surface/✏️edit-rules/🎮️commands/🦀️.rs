//! 🎮️ Norm edit commands, remedies and atomic typed mutation staging.

use super::*;

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
pub(crate) mod tests;

//#region 🔖️Commands
pub(crate) fn unresolved(error: String) -> Fault {
    let code = if error.contains(WHOLE_NUMBERS) { "norm.editor.whole-number" } else { "norm.editor.edit-unresolved" };
    Fault::new(FaultOrigin::App, FaultCode::new(code), error)
}

const WHOLE_NUMBERS: &str = "takes whole numbers only";

/// 📏️ The largest number every whole value up to which a typed number still states exactly.
const EXACT_WHOLE_LIMIT: f64 = 9_007_199_254_740_991.0;

/// 🔢️ The sentence, in English and German, for a whole number outside what the field `path` can hold.
fn outside_range(path: &str, entered: f64, from: i64, to: u64) -> String {
    let german = semio_s_plugin_norm_compliance::german_number(entered);
    format!("“{path}” {WHOLE_NUMBERS} from {from} to {to}; {entered} was entered. / „{path}“ nimmt nur ganze Zahlen von {from} bis {to} an; eingegeben wurde {german}.")
}

/// 🚧️ Names the field and its range when the family refuses a whole number as too large or too small for the field's type.
fn name_the_range(path: &str, value: &semio_framework_value::DslValue, error: String) -> String {
    let semio_framework_value::DslValue::Number(number) = value else { return error };
    let range = [("u8", 0, u64::from(u8::MAX)), ("u16", 0, u64::from(u16::MAX)), ("u32", 0, u64::from(u32::MAX)), ("i8", i64::from(i8::MIN), i8::MAX as u64), ("i16", i64::from(i16::MIN), i16::MAX as u64), ("i32", i64::from(i32::MIN), i32::MAX as u64)]
        .into_iter()
        .find(|(kind, ..)| error.contains(&format!("expected an exact {kind} integer")));
    match range {
        Some((_, from, to)) => outside_range(path, number.as_f64(), from, to),
        None => error,
    }
}

/// ✏️ Generic `setField` — `{path, value}` over the document value tree, resolved by the family to concrete kinds.
///
/// 📐️ **SI convention:** snapshot scalar quantity fields MUST store SI (m, N, Pa, …). `applyRemedy` writes
/// `Remedy.required.value` (already SI) straight into `remedy.target.path`. Family agents must not store mm/kN/MPa
/// in snapshot fields — display units are UI-only via [`format_quantity`] / [`FieldSpec::unit`].
pub fn handle_set_field<D, M, F>(document: &D, path: &str, value: semio_framework_value::DslValue, resolve: F) -> Result<Emit<M, NoConfigMutation>, Fault>
where
    D: semio_framework_value::ToValue,
    F: FnOnce(&D, &NormEdit) -> Result<Vec<M>, String>,
{
    let value = match get_value_at_path(&semio_framework_value::ToValue::to_value(document), path) {
        Ok(stored) => coerce_like(path, stored, &value).map_err(unresolved)?,
        Err(_) => value,
    };
    let resolved = resolve(document, &NormEdit::SetField { path: path.to_string(), value: value.clone() });
    commit_snapshot_fields(resolved.map_err(|error| unresolved(name_the_range(path, &value, error)))?)
}

/// ➕ Generic `insertItem` — `{path, index, value?}`.
pub fn handle_insert_item<D, M, F>(document: &D, path: &str, index: usize, value: Option<semio_framework_value::DslValue>, resolve: F) -> Result<Emit<M, NoConfigMutation>, Fault>
where
    F: FnOnce(&D, &NormEdit) -> Result<Vec<M>, String>,
{
    commit_snapshot_fields(resolve(document, &NormEdit::InsertItem { path: path.to_string(), index, value }).map_err(unresolved)?)
}

/// ➖ Generic `removeItem` — `{path, index}`.
pub fn handle_remove_item<D, M, F>(document: &D, path: &str, index: usize, resolve: F) -> Result<Emit<M, NoConfigMutation>, Fault>
where
    F: FnOnce(&D, &NormEdit) -> Result<Vec<M>, String>,
{
    commit_snapshot_fields(resolve(document, &NormEdit::RemoveItem { path: path.to_string(), index }).map_err(unresolved)?)
}

/// 🩹 What a remedy does to the document: write a value at a leaf path, remove the row its target path selects, or insert a typed row at the end of the list its target path names.
#[derive(Clone, Debug, PartialEq)]
pub enum RemedyEdit {
    Set { path: String, value: semio_framework_value::DslValue },
    Remove { path: String },
    Insert { path: String, index: usize, value: semio_framework_value::DslValue },
}

/// 🩹 Resolves a remedy on `report` into the path it writes and the value it writes there (numeric SI or OneOf option string), reading
/// the current leaf type from `tree` without touching it; a row-removing remedy is no value write and fails here (see [`remedy_resolution`]).
pub fn remedy_edit(report: &CheckReport, check_id: &str, remedy_index: usize, option_index: usize, tree: &semio_framework_value::DslValue) -> Result<(String, semio_framework_value::DslValue), Fault> {
    match remedy_resolution(report, check_id, remedy_index, option_index, tree)? {
        RemedyEdit::Set { path, value } => Ok((path, value)),
        RemedyEdit::Remove { path } => Err(Fault::new(FaultOrigin::App, FaultCode::new("norm.editor.remedy-removes-row"), format!("remedy {remedy_index} on '{check_id}' removes the row '{path}' and writes no value"))),
        RemedyEdit::Insert { path, .. } => Err(Fault::new(FaultOrigin::App, FaultCode::new("norm.editor.remedy-inserts-row"), format!("remedy {remedy_index} on '{check_id}' inserts a row into '{path}' and writes no value"))),
    }
}

/// ➕ The typed row of an [`RemedyBound::Insert`] remedy: its first option parsed as a JSON object, every string value `"$required"` replaced by the remedy's computed `required` value, the row id checked against the list so a second application never duplicates it.
fn remedy_row(remedy: &Remedy, rows: &[semio_framework_value::DslValue]) -> Result<semio_framework_value::DslValue, String> {
    fn fill(value: &mut semio_framework_value::DslValue, required: f64) {
        match value {
            semio_framework_value::DslValue::String(text) if text == "$required" => *value = semio_framework_value::DslValue::float(required),
            semio_framework_value::DslValue::Array(items) => items.iter_mut().for_each(|item| fill(item, required)),
            semio_framework_value::DslValue::Object(entries) => entries.iter_mut().for_each(|(_, item)| fill(item, required)),
            _ => {}
        }
    }
    let json = remedy.options.first().ok_or("an insert remedy carries its row as the first option")?;
    let mut row = semio_framework_pack_json::from_json_str::<semio_framework_value::DslValue>(json, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| error.to_string())?;
    if !matches!(row, semio_framework_value::DslValue::Object(_)) {
        return Err("an insert remedy's row must be a JSON object".into());
    }
    fill(&mut row, remedy.required.value);
    match object_id_field(&row) {
        Some(id) if rows.iter().any(|existing| object_id_field(existing) == Some(id)) => Err(format!("a row '{id}' already exists")),
        _ => Ok(row),
    }
}

/// 🩹 Resolves a remedy into its [`RemedyEdit`]: [`RemedyBound::Remove`] selects the row of the target path (it must exist), [`RemedyBound::Insert`] appends its typed row to the list of the target path, every other bound writes a value like [`remedy_edit`].
pub fn remedy_resolution(report: &CheckReport, check_id: &str, remedy_index: usize, option_index: usize, tree: &semio_framework_value::DslValue) -> Result<RemedyEdit, Fault> {
    let check = report.checks.iter().find(|check| check.id == check_id).ok_or_else(|| Fault::new(FaultOrigin::App, FaultCode::new("norm.editor.apply-remedy-missing-check"), format!("check '{check_id}' not in report")))?;
    let remedy = check.remedies.get(remedy_index).ok_or_else(|| Fault::new(FaultOrigin::App, FaultCode::new("norm.editor.apply-remedy-missing-remedy"), format!("remedy {remedy_index} missing on '{check_id}'")))?;
    if !remedy.applicable {
        return Err(Fault::new(FaultOrigin::App, FaultCode::new("norm.editor.apply-remedy-not-applicable"), format!("remedy {remedy_index} on '{check_id}' is not applicable")));
    }
    let path = remedy.target.path.clone();
    if path.is_empty() {
        return Err(Fault::new(FaultOrigin::App, FaultCode::new("norm.editor.apply-remedy-empty-path"), format!("remedy {remedy_index} on '{check_id}' has empty target path")));
    }
    let current = get_value_at_path(tree, &path).map_err(|error| Fault::new(FaultOrigin::App, FaultCode::new("norm.editor.value-path"), error))?;
    let value = match remedy.bound {
        RemedyBound::Remove => {
            if !matches!(parse_path(&path).map_err(|error| Fault::new(FaultOrigin::App, FaultCode::new("norm.editor.value-path"), error))?.last(), Some(PathSegment::Index(_) | PathSegment::Id(_))) {
                return Err(Fault::new(FaultOrigin::App, FaultCode::new("norm.editor.apply-remedy-remove-path"), format!("remove remedy {remedy_index} on '{check_id}' must target a list row, not '{path}'")));
            }
            return Ok(RemedyEdit::Remove { path });
        }
        RemedyBound::Insert => {
            let rows = current.as_array().ok_or_else(|| Fault::new(FaultOrigin::App, FaultCode::new("norm.editor.apply-remedy-insert-path"), format!("insert remedy {remedy_index} on '{check_id}' must target a list, not '{path}'")))?;
            let value = remedy_row(remedy, rows).map_err(|error| Fault::new(FaultOrigin::App, FaultCode::new("norm.editor.apply-remedy-insert-row"), format!("insert remedy {remedy_index} on '{check_id}': {error}")))?;
            return Ok(RemedyEdit::Insert { path, index: rows.len(), value });
        }
        RemedyBound::OneOf => {
            let option = remedy
                .options
                .get(option_index)
                .ok_or_else(|| Fault::new(FaultOrigin::App, FaultCode::new("norm.editor.apply-remedy-missing-option"), format!("option {option_index} missing on OneOf remedy {remedy_index} for '{check_id}'")))?;
            match current {
                semio_framework_value::DslValue::Bool(_) => semio_framework_value::DslValue::Bool(option.eq_ignore_ascii_case("true") || option == "1"),
                semio_framework_value::DslValue::Number(semio_framework_value::Number::UInt(_)) => {
                    let parsed = option.parse::<u64>().map_err(|_| Fault::new(FaultOrigin::App, FaultCode::new("norm.editor.apply-remedy-option-type"), format!("OneOf option '{option}' is not a u64 for '{path}'")))?;
                    semio_framework_value::DslValue::uint(parsed)
                }
                semio_framework_value::DslValue::Number(semio_framework_value::Number::Int(_)) => {
                    let parsed = option.parse::<i64>().map_err(|_| Fault::new(FaultOrigin::App, FaultCode::new("norm.editor.apply-remedy-option-type"), format!("OneOf option '{option}' is not an i64 for '{path}'")))?;
                    semio_framework_value::DslValue::int(parsed)
                }
                semio_framework_value::DslValue::Number(semio_framework_value::Number::Float(_)) => {
                    let parsed = option.parse::<f64>().map_err(|_| Fault::new(FaultOrigin::App, FaultCode::new("norm.editor.apply-remedy-option-type"), format!("OneOf option '{option}' is not a float for '{path}'")))?;
                    semio_framework_value::DslValue::float(parsed)
                }
                _ => semio_framework_value::DslValue::String(option.clone()),
            }
        }
        RemedyBound::AtLeast | RemedyBound::AtMost | RemedyBound::Exactly => {
            let required = remedy.field_number(match current { semio_framework_value::DslValue::Number(number) => Some(number.as_f64()), _ => None });
            match current {
            semio_framework_value::DslValue::Bool(_) => semio_framework_value::DslValue::Bool(required >= 0.5),
            semio_framework_value::DslValue::Number(semio_framework_value::Number::UInt(_)) => {
                let count = whole_limit(&remedy.bound, required).filter(|count| *count >= 0.0);
                let Some(count) = count else {
                    return Err(Fault::new(FaultOrigin::App, FaultCode::new("norm.editor.apply-remedy-uint"), format!("required {} is not a u64 for '{path}'", required)));
                };
                semio_framework_value::DslValue::uint(count as u64)
            }
            semio_framework_value::DslValue::Number(semio_framework_value::Number::Int(_)) => {
                let Some(count) = whole_limit(&remedy.bound, required) else {
                    return Err(Fault::new(FaultOrigin::App, FaultCode::new("norm.editor.apply-remedy-int"), format!("required {} is not an i64 for '{path}'", required)));
                };
                semio_framework_value::DslValue::int(count as i64)
            }
            semio_framework_value::DslValue::String(_) => semio_framework_value::DslValue::String(format!("{}", required)),
            _ => semio_framework_value::DslValue::float(required),
        }
        }
    };
    Ok(RemedyEdit::Set { path, value })
}

/// 🧩 Numeric remedies may name a joint plan in `options`: each path must have exactly one applicable numeric peer carrying the same ordered plan.
pub fn remedy_resolutions(report: &CheckReport, check_id: &str, remedy_index: usize, option_index: usize, tree: &semio_framework_value::DslValue) -> Result<Vec<RemedyEdit>, Fault> {
    let first = remedy_resolution(report, check_id, remedy_index, option_index, tree)?;
    let check = report.checks.iter().find(|check| check.id == check_id).expect("resolved check");
    let remedy = &check.remedies[remedy_index];
    if !matches!(remedy.bound, RemedyBound::AtLeast | RemedyBound::AtMost | RemedyBound::Exactly) || remedy.options.is_empty() {
        return Ok(vec![first]);
    }
    let invalid = || Fault::new(FaultOrigin::App, FaultCode::new("norm.editor.apply-remedy-invalid-bundle"), format!("invalid joint remedy {remedy_index} on {check_id}"));
    if remedy.options.len() > semio_s_plugin_norm_compliance::MAX_REMEDY_WRITES || !remedy.options.contains(&remedy.target.path) {
        return Err(invalid());
    }
    let mut edits = Vec::with_capacity(remedy.options.len());
    for (position, path) in remedy.options.iter().enumerate() {
        if path.is_empty() || remedy.options[..position].contains(path) { return Err(invalid()); }
        let mut peers = check.remedies.iter().enumerate().filter(|(_, peer)| peer.target.path == *path && peer.options == remedy.options && peer.applicable && matches!(peer.bound, RemedyBound::AtLeast | RemedyBound::AtMost | RemedyBound::Exactly));
        let (index, peer) = peers.next().ok_or_else(&invalid)?;
        if !peer.required.value.is_finite() || peers.next().is_some() { return Err(invalid()); }
        edits.push(remedy_resolution(report, check_id, index, 0, tree)?);
    }
    Ok(edits)
}

/// 🩹 Writes a resolved remedy into a value tree — the remedy laws' perturbation helper; the mutation path resolves the same edit
/// to a concrete kind instead.
pub fn apply_remedy_edit(report: &CheckReport, check_id: &str, remedy_index: usize, option_index: usize, tree: &mut semio_framework_value::DslValue) -> Result<(), Fault> {
    let edits = remedy_resolutions(report, check_id, remedy_index, option_index, tree)?;
    let mut changed = tree.clone();
    for edit in edits {
        match edit {
            RemedyEdit::Set { path, value } => set_value_at_path(&mut changed, &path, value),
            RemedyEdit::Remove { path } => remove_value_at_path(&mut changed, &path, 0),
            RemedyEdit::Insert { path, index, value } => insert_value_at_path(&mut changed, &path, index, Some(value)),
        }.map_err(|error| Fault::new(FaultOrigin::App, FaultCode::new("norm.editor.value-path"), error))?;
    }
    *tree = changed;
    Ok(())
}

/// 🩹 Generic `applyRemedy` — re-evaluates, finds `checkId`, writes SI `required` (or OneOf option) into `remedy.target.path`.
pub fn handle_apply_remedy<F, Map>(document: &F::Document, check_id: &str, remedy_index: usize, resolve: Map) -> Result<Emit<F::Mutation, NoConfigMutation>, Fault>
where
    F: NormFamily,
    F::Document: Clone + semio_framework_value::ToValue,
    F::Mutation: protocol::Mutation<F::Document> + protocol::ColdMutation<F::Document> + semio_framework_value::retirement::RetireOwned,
    Map: FnMut(&F::Document, &NormEdit) -> Result<Vec<F::Mutation>, String>,
{
    handle_apply_remedy_with_option::<F, Map>(document, check_id, remedy_index, 0, resolve)
}

/// 🩹 `applyRemedy` with an explicit OneOf `option_index` (ignored for numeric bounds).
pub fn handle_apply_remedy_with_option<F, Map>(document: &F::Document, check_id: &str, remedy_index: usize, option_index: usize, resolve: Map) -> Result<Emit<F::Mutation, NoConfigMutation>, Fault>
where
    F: NormFamily,
    F::Document: Clone + semio_framework_value::ToValue,
    F::Mutation: protocol::Mutation<F::Document> + protocol::ColdMutation<F::Document> + semio_framework_value::retirement::RetireOwned,
    Map: FnMut(&F::Document, &NormEdit) -> Result<Vec<F::Mutation>, String>,
{
    let report = F::live_report(document, &semio_s_plugin_norm_compliance::LiveRequest::instance(semio_s_plugin_norm_compliance::incremental_evaluation::CancelToken::never()));
    let tree = semio_framework_value::ToValue::to_value(document);
    let edits: Vec<_> = remedy_resolutions(&report, check_id, remedy_index, option_index, &tree)?.into_iter().map(|edit| match edit {
        RemedyEdit::Set { path, value } => NormEdit::SetField { path, value },
        RemedyEdit::Remove { path } => NormEdit::RemoveItem { path, index: 0 },
        RemedyEdit::Insert { path, index, value } => NormEdit::InsertItem { path, index, value: Some(value) },
    }).collect();
    commit_snapshot_fields(resolve_norm_edits(document, &edits, resolve).map_err(unresolved)?)
}
//#endregion 🔖️Commands

//#region 🔢️WholeNumberLaw
/// 🔢️ The law every norm's set-field command keeps: at each whole-number leaf of `document`, typed as a number field sends it
/// (`6.0`), `set` never refuses the value for its number kind. Returns the refused paths with their reason.
pub fn whole_number_refusals<D: semio_framework_value::ToValue>(document: &D, set: impl Fn(&D, String, String) -> Result<(), String>) -> Vec<String> {
    use semio_framework_value::{DslValue, Number};
    fn leaves(value: &DslValue, path: String, found: &mut Vec<(String, i64)>) {
        match value {
            DslValue::Number(Number::UInt(number)) => found.push((path, *number as i64)),
            DslValue::Number(Number::Int(number)) => found.push((path, *number)),
            DslValue::Object(entries) => entries.iter().for_each(|(key, item)| leaves(item, if path.is_empty() { key.clone() } else { format!("{path}.{key}") }, found)),
            DslValue::Array(items) => {
                if let Some(first) = items.first() {
                    let row = match first.get("id") {
                        Some(DslValue::String(id)) => format!("{path}[id={id}]"),
                        _ => format!("{path}[0]"),
                    };
                    leaves(first, row, found);
                }
            }
            _ => {}
        }
    }
    let mut found = Vec::new();
    leaves(&semio_framework_value::ToValue::to_value(document), String::new(), &mut found);
    found
        .into_iter()
        .filter_map(|(path, number)| set(document, path.clone(), format!("{number}.0")).err().map(|reason| (path, reason)))
        .filter(|(_, reason)| ["expected an exact", "expected exact", "expected a number", WHOLE_NUMBERS].iter().any(|kind| reason.contains(kind)))
        .map(|(path, reason)| format!("{path}: {reason}"))
        .collect()
}
//#endregion 🔢️WholeNumberLaw

//#region 🫧️LiveEdits
/// 🧱️ Validates a write bundle: non-empty, within [`semio_s_plugin_norm_compliance::MAX_REMEDY_WRITES`], no path twice, every number finite.
pub fn validate_writes(writes: &[FieldWrite]) -> Result<(), String> {
    if writes.is_empty() {
        return Err("setFields needs at least one write".into());
    }
    if writes.len() > semio_s_plugin_norm_compliance::MAX_REMEDY_WRITES {
        return Err(format!("setFields carries {} writes, at most {} are allowed", writes.len(), semio_s_plugin_norm_compliance::MAX_REMEDY_WRITES));
    }
    for (at, write) in writes.iter().enumerate() {
        if writes[..at].iter().any(|earlier| earlier.path == write.path) {
            return Err(format!("path '{}' is written twice", write.path));
        }
        if matches!(&write.value, semio_framework_value::DslValue::Number(number) if !number.as_f64().is_finite()) {
            return Err(format!("write '{}' is not finite", write.path));
        }
    }
    Ok(())
}

/// 🔢️ Carries a numeric write over to the leaf's own number kind, and `true`, `false`, `1` or `0` over to a flag leaf; a count takes exact whole numbers only, also as typed text such as `3,0`, and refuses a fraction, a sign or a size it cannot hold with its field; a whole number for an unstated leaf is written as a whole number, which a fractional field reads too; other kinds pass through. Nothing is ever rounded.
pub fn coerce_like(path: &str, current: &semio_framework_value::DslValue, value: &semio_framework_value::DslValue) -> Result<semio_framework_value::DslValue, String> {
    use semio_framework_value::{DslValue, Number};
    let count = matches!(current, DslValue::Number(Number::UInt(_) | Number::Int(_)));
    let number = match value {
        DslValue::Number(number) => Some(number.as_f64()),
        DslValue::String(token) if count => token.trim().replace(',', ".").parse::<f64>().ok(),
        _ => None,
    };
    Ok(match (current, number, value) {
        (_, Some(number), _) if count && number.fract() != 0.0 => {
            let german = semio_s_plugin_norm_compliance::german_number(number);
            return Err(format!("“{path}” {WHOLE_NUMBERS}, in steps of 1; {number} was entered. / „{path}“ nimmt nur ganze Zahlen in Schritten von 1 an; eingegeben wurde {german}."));
        }
        (_, Some(number), _) if count && number.abs() > EXACT_WHOLE_LIMIT => return Err(outside_range(path, number, -(EXACT_WHOLE_LIMIT as i64), EXACT_WHOLE_LIMIT as u64)),
        (DslValue::Number(Number::UInt(_)), Some(number), _) if number < 0.0 => return Err(outside_range(path, number, 0, EXACT_WHOLE_LIMIT as u64)),
        (DslValue::Number(Number::UInt(_)), Some(number), _) => DslValue::uint(number as u64),
        (DslValue::Null, Some(number), DslValue::Number(_)) if number.fract() == 0.0 && number.abs() <= EXACT_WHOLE_LIMIT => {
            if number < 0.0 { DslValue::int(number as i64) } else { DslValue::uint(number as u64) }
        }
        (DslValue::Bool(_), Some(number), DslValue::Number(_)) if number == 0.0 || number == 1.0 => DslValue::Bool(number == 1.0),
        (DslValue::Number(Number::Int(_)), Some(number), _) => DslValue::int(number as i64),
        (DslValue::Number(Number::Float(_)), Some(number), _) => DslValue::float(number),
        (DslValue::Bool(_), _, DslValue::String(token)) if token == "true" || token == "false" => DslValue::Bool(token == "true"),
        _ => value.clone(),
    })
}

/// 🧮️ The count a numeric remedy asks for: a lower limit rounds up, an upper limit down, an exact value must be whole.
pub fn whole_limit(bound: &RemedyBound, value: f64) -> Option<f64> {
    let nearest = value.round();
    let whole = match bound {
        _ if (value - nearest).abs() <= 1e-9 * nearest.abs().max(1.0) => nearest,
        RemedyBound::AtLeast => value.ceil(),
        RemedyBound::AtMost => value.floor(),
        _ => return None,
    };
    whole.is_finite().then_some(whole)
}

/// 🧪️ Resolves ordered intents against one privately owned typed projection, admitting every operation before exposing the bundle.
pub fn resolve_norm_edits<D, M, F>(document: &D, edits: &[NormEdit], mut resolve: F) -> Result<Vec<M>, String>
where
    D: Clone + semio_framework_value::ToValue,
    M: protocol::Mutation<D> + protocol::ColdMutation<D> + semio_framework_value::retirement::RetireOwned,
    F: FnMut(&D, &NormEdit) -> Result<Vec<M>, String>,
{
    if edits.len() > semio_s_plugin_norm_compliance::MAX_REMEDY_WRITES { return Err(format!("The edit plan exceeds {} intents", semio_s_plugin_norm_compliance::MAX_REMEDY_WRITES)) }
    if edits.is_empty() { return Ok(Vec::new()) }
    let mut scratch = store::os_store::ledger::ColdReplayProjection::<D, M>::new(document.clone());
    let mut mutations: Vec<M> = Vec::new();
    let result = (|| {
        for edit in edits {
            let first = mutations.len();
            mutations.extend(resolve(&*scratch, edit)?);
            for index in first..mutations.len() {
                let operation_index = u32::try_from(index).map_err(|_| "The field bundle has too many mutations".to_owned())?;
                let (admitted, messages) = store::os_store::replay::fold_operation_into(scratch.projection_mut(), &mutations[index], operation_index);
                let refusal = (!admitted).then(|| messages.iter().map(|message| format!("{}: {}", message.code.0, message.message)).collect::<Vec<_>>().join("; "));
                drop(messages);
                if let Some(refusal) = refusal { return Err(format!("operation {operation_index} refused: {refusal}")) }
            }
        }
        Ok(())
    })();
    if let Err(error) = result {
        for mutation in mutations { protocol::Mutation::<D>::retire_cold(mutation); }
        return Err(error);
    }
    Ok(mutations)
}

/// 🎚️ Adapts numeric UI writes to each current typed leaf before exact ordered admission.
pub(crate) fn resolve_field_edits<D, M, F>(document: &D, edits: &[NormEdit], mut resolve: F) -> Result<Vec<M>, String>
where
    D: Clone + semio_framework_value::ToValue,
    M: protocol::Mutation<D> + protocol::ColdMutation<D> + semio_framework_value::retirement::RetireOwned,
    F: FnMut(&D, &NormEdit) -> Result<Vec<M>, String>,
{
    resolve_norm_edits(document, edits, |current, edit| match edit {
        NormEdit::SetField { path, value } => {
            let tree = semio_framework_value::ToValue::to_value(current);
            let value = match get_value_at_path(&tree, path) {
                Ok(stored) => coerce_like(path, stored, value)?,
                Err(_) => value.clone(),
            };
            resolve(current, &NormEdit::SetField { path: path.clone(), value: value.clone() }).map_err(|error| name_the_range(path, &value, error))
        }
        _ => resolve(current, edit),
    })
}

/// 📦️ Resolves a validated write bundle in authored order; every later typed parent includes earlier admitted child writes.
pub fn resolve_set_fields<D, M, F>(document: &D, writes: &[FieldWrite], resolve: F) -> Result<Vec<M>, String>
where
    D: Clone + semio_framework_value::ToValue,
    M: protocol::Mutation<D> + protocol::ColdMutation<D> + semio_framework_value::retirement::RetireOwned,
    F: FnMut(&D, &NormEdit) -> Result<Vec<M>, String>,
{
    validate_writes(writes)?;
    let edits: Vec<_> = writes.iter().filter(|write| !is_view_write(write)).map(|write| NormEdit::SetField { path: write.path.clone(), value: write.value.clone() }).collect();
    resolve_field_edits(document, &edits, resolve)
}

/// 📦️ Generic `setFields` — `{writes: [{path, value}]}` becomes ONE emit of all leaf mutations, i.e. one undo step for a drag release.
pub fn handle_set_fields<D, M, F>(document: &D, writes: &[FieldWrite], resolve: F) -> Result<Emit<M, NoConfigMutation>, Fault>
where
    D: Clone + semio_framework_value::ToValue,
    M: protocol::Mutation<D> + protocol::ColdMutation<D> + semio_framework_value::retirement::RetireOwned,
    F: FnMut(&D, &NormEdit) -> Result<Vec<M>, String>,
{
    commit_snapshot_fields(resolve_set_fields(document, writes, resolve).map_err(unresolved)?)
}

/// 👻️ `previewRemedy` — the ghost a remedy would write, resolved exactly like `applyRemedy` but kept in the transient lane.
pub fn preview_remedy(report: &CheckReport, tree: &semio_framework_value::DslValue, check_id: &str, remedy_index: usize, option_index: usize) -> Result<GhostPreview, Fault> {
    let writes = remedy_resolutions(report, check_id, remedy_index, option_index, tree)?.into_iter().map(|edit| match edit {
        RemedyEdit::Set { path, value } => Ok(FieldWrite { path, value }),
        _ => Err(Fault::new(FaultOrigin::App, FaultCode::new("norm.editor.remedy-preview-structural"), "structural remedies cannot be previewed".to_string())),
    }).collect::<Result<Vec<_>, _>>()?;
    Ok(GhostPreview { writes, source: GhostSource::Remedy { check_id: check_id.to_string(), index: remedy_index as u32 } })
}
//#endregion 🫧️LiveEdits

//#region 🔖️RemedyLaw
fn remedy_severity(status: &CheckStatus) -> u8 {
    match status {
        CheckStatus::Fail => 2,
        CheckStatus::Warning => 1,
        _ => 0,
    }
}

/// 🧾️ Whether applying `remedy` settled an evidence row that stays open because its registry value is unverified: such a row has no utilisation and keeps its status, so the only visible improvement is that it no longer asks for a change of the same field.
fn settles_open_evidence(check: &CheckResult, remedy: &Remedy, updated: &CheckResult) -> bool {
    let open = |row: &CheckResult| row.evidence_only && row.status == CheckStatus::UnverifiedBasis;
    open(check) && open(updated) && updated.remedies.iter().all(|left| left.target.path != remedy.target.path)
}

/// ⚖️ The remedy law over one document: every remedy of every check of its report must (1) carry EN and DE text, (2) be an advisory (`applicable: false`, no options) or name an existing field, numeric for `AtLeast` / `AtMost` / `Exactly` and with at least one option for `OneOf`, (3) apply without a fault and yield a document that decodes (so an enum token, a count and a text field stay valid), (4) write a finite value inside the field's hard range (`limits(path)`, the field meta range; the schema types are enforced by the decode) and (5) lower the check's utilisation or its severity when the report is evaluated again, or settle an evidence row that stays open on an unverified basis ([`settles_open_evidence`]) (a `Remove` and the fix of an invalid-input check, id with `.input.`, may drop the check). Returns one finding per violation, empty when the law holds.
pub fn remedy_law_findings<S>(label: &str, document: &S, evaluate: impl Fn(&S) -> CheckReport, limits: impl Fn(&str) -> Option<(f64, f64)>) -> Vec<String>
where
    S: semio_framework_value::ToValue + semio_framework_value::FromValue,
{
    remedy_law_findings_completing(label, document, evaluate, limits, |_| {})
}

/// ⚖️ [`remedy_law_findings`] for artifacts whose editor completes a written option (a catalogue section id the document lacks gets its row), applied to the changed document before it is evaluated.
pub fn remedy_law_findings_completing<S>(label: &str, document: &S, evaluate: impl Fn(&S) -> CheckReport, limits: impl Fn(&str) -> Option<(f64, f64)>, complete: impl Fn(&mut S)) -> Vec<String>
where
    S: semio_framework_value::ToValue + semio_framework_value::FromValue,
{
    let mut findings = Vec::new();
    let report = evaluate(document);
    let tree = semio_framework_value::ToValue::to_value(document);
    for check in &report.checks {
        for (index, remedy) in check.remedies.iter().enumerate() {
            let at = format!("{label}: {} remedy {index} on '{}'", check.id, remedy.target.path);
            if remedy.action.en.trim().is_empty() || remedy.action.de.trim().is_empty() {
                findings.push(format!("{at}: the action text lacks EN or DE"));
            }
            let advisory = remedy.bound == RemedyBound::OneOf && remedy.options.is_empty();
            if !remedy.applicable {
                if !advisory {
                    findings.push(format!("{at}: a remedy that is not applicable must be an advisory (OneOf without options)"));
                }
                continue;
            }
            if advisory {
                findings.push(format!("{at}: an applicable OneOf remedy has no options (apply fails with 'option 0 missing')"));
                continue;
            }
            match get_value_at_path(&tree, &remedy.target.path) {
                Err(error) => {
                    findings.push(format!("{at}: the target does not exist: {error}"));
                    continue;
                }
                Ok(current) => {
                    let numeric = matches!(current, semio_framework_value::DslValue::Number(_) | semio_framework_value::DslValue::Bool(_));
                    if matches!(remedy.bound, RemedyBound::AtLeast | RemedyBound::AtMost | RemedyBound::Exactly) && !(numeric && remedy.required.value.is_finite()) {
                        findings.push(format!("{at}: a numeric remedy ({}) targets a non-numeric field or carries a non-finite value", remedy.required.value));
                        continue;
                    }
                }
            }
            let options = if remedy.bound == RemedyBound::OneOf { remedy.options.len() } else { 1 };
            for option in 0..options {
                let mut changed = tree.clone();
                if let Err(fault) = apply_remedy_edit(&report, &check.id, index, option, &mut changed) {
                    findings.push(format!("{at}: applying option {option} fails: {fault:?}"));
                    continue;
                }
                if let (Some((min, max)), Ok(semio_framework_value::DslValue::Number(written))) = (limits(&remedy.target.path), get_value_at_path(&changed, &remedy.target.path)) {
                    let value = written.as_f64();
                    if !(value >= min && value <= max) {
                        findings.push(format!("{at}: the written value {value} lies outside the field range {min} to {max}"));
                    }
                }
                let fixed = match <S as semio_framework_value::FromValue>::from_value(changed) {
                    Ok(mut fixed) => {
                        complete(&mut fixed);
                        fixed
                    }
                    Err(error) => {
                        findings.push(format!("{at}: the document is invalid after applying option {option}: {error:?}"));
                        continue;
                    }
                };
                match evaluate(&fixed).checks.iter().find(|updated| updated.id == check.id) {
                    None if remedy.bound == RemedyBound::Remove || check.id.contains(".input.") || check.id.contains(".integrity.") => {}
                    None => findings.push(format!("{at}: the check vanished after applying option {option}")),
                    Some(updated) => {
                        let lowered = remedy_severity(&updated.status) < remedy_severity(&check.status) || updated.utilization < check.utilization;
                        if !lowered && !settles_open_evidence(check, remedy, updated) {
                            findings.push(format!("{at}: option {option} does not help: {:?} u {:.4} -> {:?} u {:.4}", check.status, check.utilization, updated.status, updated.utilization));
                        }
                    }
                }
            }
        }
    }
    findings
}
//#endregion 🔖️RemedyLaw
