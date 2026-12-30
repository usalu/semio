//! ❓️ Shared question construction for form authoring commands.

pub use semio_s_artifact_forms_forms_diff::editor::forms::questions::visibility;
pub use semio_s_artifact_forms_forms_tests_3::editor::forms::questions::placement;

use crate::{FormQuestion, FormVectorField};
use crate::playbook::PlaybookBlockRules;
use crate::editor::forms::support::appearances;
use crate::standards::v1::subsets::any::io::text::snapshot::value_to_dsl;
use semio_framework_pack_json::Value;

/// ✏️ Validates one field edit before the command emits a document event.
pub fn patch_question(question: &FormQuestion, field: &str, value: &Value) -> Result<FormQuestion, String> {
    let mut next = question.clone();
    let text = || value.as_str().map(str::to_owned).ok_or_else(|| "invalid-value".to_string());
    let optional_text = || if value.is_null() { Ok(None) } else { text().map(Some) };
    let number = || if value.is_null() || value.as_str() == Some("") { Ok(None) } else { value.as_f64().filter(|number| number.is_finite()).map(Some).ok_or_else(|| "invalid-value".to_string()) };
    match field {
        "label" => next.label = text()?,
        "kind" => {
            let kind = text()?;
            if kind.trim().is_empty() { return Err("invalid-value".into()); }
            if kind != question.kind {
                next = default_question_for_kind(&kind, question.id.clone());
                next.label = question.label.clone();
                next.description = question.description.clone();
                next.required = question.required;
                next.condition = question.condition.clone();
            }
        }
        "description" => next.description = optional_text()?,
        "placeholder" => next.placeholder = optional_text()?,
        "text" => next.text = optional_text()?,
        "unit" => next.unit = optional_text()?,
        "schema" => next.schema = optional_text()?,
        "src" => next.src = optional_text()?,
        "accept" => next.accept = optional_text()?,
        "exampleId" => next.example_id = optional_text()?,
        "required" => {
            next.required = Some(value.as_bool().ok_or("invalid-value")?);
            if next.required == Some(true) { reconcile_matrix_correct(&mut next); }
        }
        "allowOther" => {
            if !matches!(next.kind.as_str(), "single" | "multi") { return Err("invalid-value".into()); }
            next.allow_other = value.as_bool().ok_or("invalid-value")?.then_some(true);
        }
        "appearance" => {
            let appearance = optional_text()?.filter(|appearance| !appearance.is_empty());
            if appearance.as_deref().is_some_and(|appearance| !appearances(&next.kind).contains(&appearance)) { return Err("invalid-value".into()); }
            next.appearance = appearance;
        }
        "alt" => next.alt = optional_text()?.filter(|alt| !alt.is_empty()),
        "expression" => {
            if next.kind != "calculated" { return Err("invalid-value".into()); }
            let formula = optional_text()?.unwrap_or_default();
            next.expression = if formula.trim().is_empty() { None } else { Some(crate::schema::definition::formula::parse(&formula).ok_or("invalid-value")?) };
        }
        "score.points" => {
            if !crate::schema::definition::is_scorable(&next.kind) { return Err("invalid-value".into()); }
            let points = match value.as_str().map(str::trim) {
                Some("") => 0.0,
                Some(text) => text.parse::<f64>().map_err(|_| "invalid-value")?,
                None if value.is_null() => 0.0,
                None => value.as_f64().ok_or("invalid-value")?,
            };
            if points.fract() != 0.0 || !(0.0..=f64::from(crate::schema::definition::FORMS_MAX_POINTS)).contains(&points) { return Err("invalid-value".into()); }
            let correct = next.score.take().map_or(semio_framework_value::DslValue::Null, |score| score.correct);
            next.score = (points > 0.0).then(|| crate::playbook::PlaybookBlockScore { points: points as u32, correct });
        }
        "score.correct" => {
            if !crate::schema::definition::is_scorable(&next.kind) { return Err("invalid-value".into()); }
            let correct = crate::schema::definition::parse_correct(&next, value.as_str().ok_or("invalid-value")?).ok_or("invalid-value")?;
            let points = next.score.take().map_or(1, |score| score.points);
            next.score = Some(crate::playbook::PlaybookBlockScore { points, correct });
        }
        "optionLines" => {
            if !matches!(next.kind.as_str(), "single" | "multi" | "ranking" | "matrix" | "scale") { return Err("invalid-value".into()); }
            let options = placement::edits::bulk_options(next.options.as_deref().unwrap_or_default(), value.as_str().ok_or("invalid-value")?).map_err(option_line_error)?;
            retain_default(&mut next, &options);
            for option in question.options.iter().flatten() {
                if !options.iter().any(|kept| kept.value == option.value) { rename_correct(&mut next, &option.value, None); }
            }
            next.options = Some(options);
            reconcile_matrix_correct(&mut next);
        }
        "rowLines" => {
            if next.kind != "matrix" { return Err("invalid-value".into()); }
            next.rows = Some(placement::edits::bulk_options(next.rows.as_deref().unwrap_or_default(), value.as_str().ok_or("invalid-value")?).map_err(option_line_error)?);
            reconcile_matrix_correct(&mut next);
        }
        rule if rule.starts_with("rules.") => next.rules = patch_rules(next.rules.take(), &rule["rules.".len()..], value)?,
        "min" => next.min = number()?,
        "max" => next.max = number()?,
        "step" => next.step = number()?,
        "default" => {
            let value = if matches!(next.kind.as_str(), "number" | "slider" | "rating" | "scale") && value.as_str().is_some() {
                let change = semio_s_artifact_forms_forms_diff::answering::Change { value: Some(value.clone()), ..Default::default() };
                match semio_s_artifact_forms_forms_diff::answering::apply_answer(&next, Value::Null, change) {
                    semio_s_artifact_forms_forms_diff::answering::Edit::Value(value) => value,
                    semio_s_artifact_forms_forms_diff::answering::Edit::Bound { .. } => return Err("invalid-value".into()),
                }
            } else { value.clone() };
            if !value.is_null() {
                let valid = match next.kind.as_str() {
                    "number" | "slider" | "rating" | "scale" => value.as_f64().is_some_and(f64::is_finite),
                    "boolean" => value.as_bool().is_some(),
                    "text" | "longText" | "email" | "url" | "phone" | "date" | "time" | "dateTime" | "color" | "single" => value.as_str().is_some(),
                    "multi" => value.as_array().is_some_and(|items| items.iter().all(|item| item.as_str().is_some())),
                    _ => true,
                };
                if !valid { return Err("invalid-value".into()); }
            }
            next.default = (!value.is_null()).then(|| value_to_dsl(&value));
        }
        "condition" => next.condition = if value.is_null() { None } else { Some(semio_framework_value::FromValue::from_value(value_to_dsl(value)).map_err(|_| "invalid-condition")?) },
        "params" => {
            if !value.is_null() && value.as_object().is_none() { return Err("invalid-value".into()); }
            next.params = (!value.is_null()).then(|| value_to_dsl(value));
        }
        _ => return Err("unknown-field".into()),
    }
    if next.min.zip(next.max).is_some_and(|(min, max)| min > max) || next.step.is_some_and(|step| step <= 0.0) { return Err("invalid-range".into()); }
    Ok(next)
}



fn option_line_error(code: String) -> String { code.rsplit('.').next().unwrap_or("invalid-value").to_owned() }

/// 💯️ Keeps the correct answer of a scored question on a renamed choice; a removed choice is no longer correct.
fn rename_correct(question: &mut FormQuestion, old: &str, new: Option<&str>) {
    use semio_framework_value::DslValue;
    let Some(score) = &mut question.score else { return };
    match &mut score.correct {
        DslValue::String(value) if value == old => score.correct = new.map_or(DslValue::Null, |new| DslValue::String(new.into())),
        DslValue::Array(items) => {
            let retained: Vec<_> = items.iter().filter_map(|item| match item { DslValue::String(value) if value == old => new.map(|new| DslValue::String(new.into())), item => Some(item.clone()) }).collect();
            if !items.is_empty() && retained.is_empty() { score.correct = DslValue::Null; } else { *items = retained; }
        },
        DslValue::Object(members) if question.kind == "matrix" => {
            let retained: Vec<_> = members.iter().filter_map(|(row, value)| match value {
                DslValue::String(value) if value == old => new.map(|new| (row.clone(), DslValue::String(new.into()))),
                _ => Some((row.clone(), value.clone())),
            }).collect();
            if !members.is_empty() && retained.is_empty() { score.correct = DslValue::Null; } else { *members = retained; }
        }
        _ => {}
    }
}

/// 🧮️ Keeps matrix keys valid after changes to their rows.
fn reconcile_matrix_correct(question: &mut FormQuestion) {
    use semio_framework_value::DslValue;
    if question.kind != "matrix" { return; }
    let Some(score) = &mut question.score else { return };
    let DslValue::Object(members) = &mut score.correct else { return };
    let rows = question.rows.as_deref().unwrap_or_default();
    let was_nonempty = !members.is_empty();
    members.retain(|(row, _)| rows.iter().any(|known| known.value == *row));
    if was_nonempty && (members.is_empty() || (question.required.unwrap_or(false) && members.len() < rows.len())) { score.correct = DslValue::Null; }
}

/// 🧹️ Drops selected defaults that no longer name a choice.
fn retain_default(question: &mut FormQuestion, options: &[crate::FormQuestionOption]) {
    let known = |value: &semio_framework_value::DslValue| matches!(value, semio_framework_value::DslValue::String(value) if options.iter().any(|option| option.value == *value));
    match &mut question.default {
        Some(semio_framework_value::DslValue::Array(items)) => items.retain(&known),
        Some(value) if !known(value) => question.default = None,
        _ => {}
    }
}

/// 📏️ Changes one validation rule; a record without any rule is absent.
fn patch_rules(rules: Option<PlaybookBlockRules>, field: &str, value: &Value) -> Result<Option<PlaybookBlockRules>, String> {
    let mut rules = rules.unwrap_or(PlaybookBlockRules { min_length: None, max_length: None, pattern: None, min_selected: None, max_selected: None, earliest: None, latest: None, message: None });
    let empty = value.is_null() || value.as_str() == Some("");
    let count = || -> Result<Option<u32>, String> {
        if empty { return Ok(None); }
        let number = value.as_f64().or_else(|| value.as_str().and_then(|text| text.trim().parse().ok())).ok_or("invalid-value")?;
        if number.fract() != 0.0 || !(0.0..=f64::from(u32::MAX)).contains(&number) { return Err("invalid-value".into()); }
        Ok(Some(number as u32))
    };
    let text = || -> Result<Option<String>, String> {
        if empty { return Ok(None); }
        value.as_str().map(|text| Some(text.to_owned())).ok_or_else(|| "invalid-value".to_string())
    };
    match field {
        "minLength" => rules.min_length = count()?,
        "maxLength" => rules.max_length = count()?,
        "minSelected" => rules.min_selected = count()?,
        "maxSelected" => rules.max_selected = count()?,
        "pattern" => rules.pattern = text()?,
        "earliest" => rules.earliest = text()?,
        "latest" => rules.latest = text()?,
        "message" => rules.message = text()?,
        _ => return Err("unknown-field".into()),
    }
    if rules.min_length.zip(rules.max_length).is_some_and(|(min, max)| min > max) || rules.min_selected.zip(rules.max_selected).is_some_and(|(min, max)| min > max) { return Err("invalid-range".into()); }
    let blank = rules.min_length.is_none() && rules.max_length.is_none() && rules.pattern.is_none() && rules.min_selected.is_none() && rules.max_selected.is_none() && rules.earliest.is_none() && rules.latest.is_none() && rules.message.is_none();
    Ok((!blank).then_some(rules))
}

/// 🌱️ A blank question of the given `kind`/`id` — every field defaulted to `None`.
pub fn question_shell(id: String, label: String, kind: String) -> FormQuestion {
    FormQuestion {
        id,
        label,
        kind,
        description: None,
        required: None,
        placeholder: None,
        default: None,
        min: None,
        max: None,
        step: None,
        unit: None,
        text: None,
        options: None,
        fields: None,
        schema: None,
        src: None,
        accept: None,
        example_id: None,
        params: None,
        condition: None,
        rules: None,
        appearance: None,
        allow_other: None,
        rows: None,
        alt: None,
        expression: None,
        score: None,
    }
}

const GERMAN_SEEDS: &[(&str, &str)] = &[("Enter text", "Text eingeben"), ("Long Text", "Langtext"), ("Enter long text", "Längeren Text eingeben"), ("Email", "E-Mail"), ("Web Address", "Webadresse"), ("Phone", "Telefon"), ("Number", "Zahl"), ("Slider", "Schieberegler"), ("Yes or No", "Ja oder Nein"), ("Single Select", "Einzelauswahl"), ("Multi Select", "Mehrfachauswahl"), ("Ranking", "Rangfolge"), ("Rating", "Bewertung"), ("Scale", "Skala"), ("Calculated", "Berechnet"), ("Note", "Notiz"), ("Informational note", "Hinweistext"), ("Date", "Datum"), ("Time", "Uhrzeit"), ("Date and Time", "Datum und Uhrzeit"), ("Signature", "Unterschrift"), ("Color", "Farbe"), ("Image", "Bild"), ("File", "Datei"), ("Vector", "Vektor"), ("Low", "Niedrig"), ("High", "Hoch"), ("Row A", "Zeile A"), ("Row B", "Zeile B"), ("Inputs", "Angaben")];

/// 🗣️ A seeded text in German; anything the seeds do not contain stays as it is.
pub fn localized_seed(text: &str, german: bool) -> String {
    GERMAN_SEEDS.iter().find(|(english, _)| german && *english == text).map_or(text, |(_, localized)| localized).to_owned()
}

/// 🌍️ Puts the label, placeholder, note text, choices and rows of a freshly seeded question into the author's language.
pub fn localize_seed_question(question: &mut FormQuestion, german: bool) {
    question.label = localized_seed(&question.label, german);
    for text in [&mut question.placeholder, &mut question.text] {
        if let Some(text) = text { *text = localized_seed(text, german); }
    }
    for option in question.options.iter_mut().flatten().chain(question.rows.iter_mut().flatten()) {
        option.label = localized_seed(&option.label, german);
    }
}

/// 🌱️ A freshly created question, seeded with sensible per-kind defaults — shared by `addQuestion` and
/// `dropQuestionKind`.
pub fn default_question_for_kind(kind: &str, id: String) -> FormQuestion {
    let shell = |label: &str| question_shell(id.clone(), label.into(), kind.into());
    let choices = |labels: &[&str]| Some(labels.iter().zip(["a", "b", "c"]).map(|(label, value)| crate::FormQuestionOption { value: value.into(), label: (*label).into(), src: None }).collect::<Vec<_>>());
    let placeholder = |label: &str, text: &str| { let mut question = shell(label); question.placeholder = Some(text.into()); question };
    match kind {
        "text" => placeholder("Text", "Enter text"),
        "longText" => placeholder("Long Text", "Enter long text"),
        "email" => placeholder("Email", "name@example.com"),
        "url" => placeholder("Web Address", "https://example.com"),
        "phone" => placeholder("Phone", "+41 00 000 00 00"),
        "number" | "slider" => {
            let mut question = shell(if kind == "number" { "Number" } else { "Slider" });
            question.min = Some(0.0);
            question.max = Some(100.0);
            question.step = Some(1.0);
            question
        }
        "boolean" => shell("Yes or No"),
        "single" | "multi" => {
            let mut question = shell(if kind == "single" { "Single Select" } else { "Multi Select" });
            question.options = choices(&["Option A", "Option B"]);
            question
        }
        "ranking" => {
            let mut question = shell("Ranking");
            question.options = choices(&["Option A", "Option B", "Option C"]);
            question
        }
        "matrix" => {
            let mut question = shell("Matrix");
            question.options = choices(&["Option A", "Option B", "Option C"]);
            question.rows = choices(&["Row A", "Row B"]);
            question
        }
        "rating" => {
            let mut question = shell("Rating");
            question.max = Some(5.0);
            question
        }
        "scale" => {
            let mut question = shell("Scale");
            question.min = Some(0.0);
            question.max = Some(10.0);
            question.options = choices(&["Low", "High"]);
            question
        }
        "calculated" => shell("Calculated"),
        "note" => {
            let mut question = shell("Note");
            question.text = Some("Informational note".into());
            question
        }
        "date" => shell("Date"),
        "time" => shell("Time"),
        "dateTime" => shell("Date and Time"),
        "signature" => shell("Signature"),
        "color" => shell("Color"),
        "image" => shell("Image"),
        "file" => shell("File"),
        "vector" => {
            let mut question = shell("Vector");
            question.schema = Some("vec3".into());
            question.step = Some(0.1);
            question.fields = Some(vec![
                FormVectorField { key: "x".into(), label: Some("X".into()), value: Some(0.0) },
                FormVectorField { key: "y".into(), label: Some("Y".into()), value: Some(0.0) },
                FormVectorField { key: "z".into(), label: Some("Z".into()), value: Some(0.0) },
            ]);
            question
        }
        _ => shell(kind),
    }
}

/// ↕️ Swaps the choice holding a value with its neighbour; the ends stay put.
fn shift_choice(choices: &mut [crate::FormQuestionOption], value: &str, up: bool) {
    let Some(index) = choices.iter().position(|choice| choice.value == value) else { return };
    let to = if up { index.checked_sub(1) } else { Some(index + 1).filter(|to| *to < choices.len()) };
    if let Some(to) = to { choices.swap(index, to); }
}

/// 🔘️ Edits a choice and its selected defaults as one atomic document change.
pub fn patch_choice(question: &FormQuestion, option_value: &str, field: &str, value: &Value) -> Result<FormQuestion, String> {
    let mut next = question.clone();
    if matches!(field, "rowUp" | "rowDown") {
        if let Some(rows) = next.rows.as_mut() { shift_choice(rows, option_value, field == "rowUp"); }
        return Ok(next);
    }
    let Some(options) = next.options.as_mut() else { return Ok(next); };
    let Some(index) = options.iter().position(|option| option.value == option_value) else { return Ok(next); };
    let replacement = match field {
        "label" => { options[index].label = value.as_str().ok_or("invalid-value")?.to_owned(); return Ok(next); }
        "value" => {
            let name = value.as_str().filter(|name| !name.trim().is_empty()).ok_or("invalid-value")?;
            if options.iter().enumerate().any(|(other, option)| other != index && option.value == name) { return Err("duplicate-option".into()); }
            options[index].value = name.to_owned();
            Some(name)
        }
        "remove" => { options.remove(index); None }
        "src" => {
            let src = if value.is_null() { "" } else { value.as_str().ok_or("invalid-value")? };
            options[index].src = (!src.is_empty()).then(|| src.to_owned());
            return Ok(next);
        }
        "up" | "down" => {
            shift_choice(options, option_value, field == "up");
            return Ok(next);
        }
        "default" => {
            if next.kind != "multi" { return Err("invalid-value".into()); }
            let enabled = value.as_bool().ok_or("invalid-value")?;
            let mut selected: std::collections::HashSet<String> = match &next.default {
                Some(semio_framework_value::DslValue::Array(items)) => items.iter().filter_map(|item| match item { semio_framework_value::DslValue::String(value) => Some(value.clone()), _ => None }).collect(),
                _ => Default::default(),
            };
            if enabled { selected.insert(option_value.to_owned()); } else { selected.remove(option_value); }
            next.default = Some(semio_framework_value::DslValue::Array(options.iter().filter(|option| selected.contains(&option.value)).map(|option| semio_framework_value::DslValue::String(option.value.clone())).collect()));
            return Ok(next);
        }
        _ => return Err("unknown-field".into()),
    };
    rename_correct(&mut next, option_value, replacement);
    reconcile_matrix_correct(&mut next);
    match (&next.kind[..], &mut next.default) {
        ("single", Some(semio_framework_value::DslValue::String(selected))) if selected == option_value => next.default = replacement.map(|value| semio_framework_value::DslValue::String(value.into())),
        ("multi", Some(semio_framework_value::DslValue::Array(selected))) => {
            *selected = selected.iter().filter_map(|item| match item {
                semio_framework_value::DslValue::String(value) if value == option_value => replacement.map(|value| semio_framework_value::DslValue::String(value.into())),
                _ => Some(item.clone()),
            }).collect();
        }
        _ => {}
    }
    Ok(next)
}
