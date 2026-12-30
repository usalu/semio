//! 🎛️ Accessible semantic controls for editing Forms properties.
use crate::editor::forms::support::{forms_action, ui_admit, ui_label, ui_text_value, ui_value_list, ui_value_map, ui_value_text};
use crate::editor::forms::terminology::FormsLabels;
use crate::FormQuestion;
use semio_plugin::{tree_item_desc, tree_item_with_action, BuiltNode, UiAssemblyResult, UiValue};
use semio_ui_contract as ui;
use ui::{Buildable, HasBase, HasChildren};

pub fn arguments(mut entries: Vec<(&'static str, UiValue)>) -> UiAssemblyResult<UiValue> {
    entries.sort_by_key(|(key, _)| *key);
    ui_value_map(entries)
}

pub fn question_ids(ids: &[String]) -> UiAssemblyResult<UiValue> {
    ui_value_list(ids.iter().map(|id| ui_value_text(id)).collect::<UiAssemblyResult<Vec<_>>>()?)
}

pub fn row(id: &str, label: &str, control: impl Into<BuiltNode>, action: &str, args: UiValue) -> UiAssemblyResult<BuiltNode> {
    row_on(id, label, control, ui::Trigger::Change, action, args)
}

fn row_on(id: &str, label: &str, control: impl Into<BuiltNode>, trigger: ui::Trigger, action: &str, args: UiValue) -> UiAssemblyResult<BuiltNode> {
    let mut control = control.into();
    control.key = ui_text_value(format!("{id}.control"))?;
    control.accessibility.label = Some(ui_label(label)?);
    let (action, args) = forms_action(action, Some(args))?;
    ui_admit(control.bindings.try_push(ui::ActionBinding { trigger, action, args, capability: None }))?;
    ui_admit(ui_admit(ui_admit(ui::tree_item(ui_label(label)?).try_id(id))?.try_child(control))?.try_build())
}

/// ✍️ A typed field is one edit per committed value: a text-like field commits on blur or Enter (`Trigger::Commit`), a
/// number field is a continuous control whose press — the framework scrub — commits ONE transaction on release.
pub fn input_row(id: &str, label: &str, kind: ui::InputKind, value: impl AsRef<str>, action: &str, args: UiValue) -> UiAssemblyResult<BuiltNode> {
    let input = ui::input(kind).value(ui_text_value(value.as_ref())?);
    match kind {
        ui::InputKind::Number => row(id, label, input, action, args),
        _ => row_on(id, label, input.commit(ui_text_value("blur")?), ui::Trigger::Commit, action, args),
    }
}

pub fn text_row(id: &str, label: &str, value: &str, action: &str, args: UiValue) -> UiAssemblyResult<BuiltNode> {
    input_row(id, label, ui::InputKind::Text, value, action, args)
}

pub fn button(id: &str, label: &str, action: &str, args: UiValue) -> UiAssemblyResult<BuiltNode> {
    tree_item_with_action(id, ui_label(label)?, None, forms_action(action, Some(args))?)
}

/// ↕️ The two move buttons of one choice or matrix row, addressed by its value and disabled at the ends.
fn move_buttons(id: &str, question: &FormQuestion, entries: Option<&[crate::FormQuestionOption]>, value: &str, fields: [&str; 2], labels: &FormsLabels) -> UiAssemblyResult<Vec<BuiltNode>> {
    let entries = entries.unwrap_or_default();
    let at = entries.iter().position(|entry| entry.value == value);
    let ends = [at.is_none_or(|at| at == 0), at.is_none_or(|at| at + 1 >= entries.len())];
    [("up", labels.move_up.as_str()), ("down", labels.move_down.as_str())].into_iter().zip(fields).zip(ends).map(|(((key, label), field), end)| {
        let id = format!("{id}.{key}");
        if end {
            return ui_admit(ui_admit(ui::tree_item(ui_label(label)?).try_id(&id))?.disabled(true).try_build());
        }
        button(&id, label, "patchQuestionOptions", arguments(vec![("field", ui_value_text(field)?), ("optionValue", ui_value_text(value)?), ("questionIds", question_ids(&[question.id.clone()])?), ("value", ui_value_text("")?)])?)
    }).collect()
}

/// ↕️ One matrix row with its move buttons.
pub fn matrix_row(question: &FormQuestion, row: &crate::FormQuestionOption, labels: &FormsLabels) -> UiAssemblyResult<BuiltNode> {
    let original_id = format!("forms-play-inspector.row.{}", row.value);
    let id = if fits(&format!("{original_id}.down")) { original_id } else { format!("forms-play-inspector.oversized-row.{}", question.rows.iter().flatten().position(|candidate| candidate.value == row.value).unwrap_or(0)) };
    if !fits(&row.value) {
        return named_group(&id, Some(&row.label), &row.value, vec![tree_item_desc(format!("{id}.value"), labels.value.as_str(), Some(ui::UI_TEXT_CLIP_MARK.to_string()))?]);
    }
    named_group(&id, Some(&row.label), &row.value, move_buttons(&id, question, question.rows.as_deref(), &row.value, ["rowUp", "rowDown"], labels)?)
}

pub fn group(id: &str, label: &str, children: Vec<BuiltNode>) -> UiAssemblyResult<BuiltNode> {
    ui_admit(ui_admit(ui_admit(ui::tree_item(ui_label(label)?).try_id(id))?.try_children(children))?.try_build())
}

/// 🏷️ A list entry titled by what the respondent reads; the stored name follows as a hint when it differs.
fn named_group(id: &str, title: Option<&str>, name: &str, children: Vec<BuiltNode>) -> UiAssemblyResult<BuiltNode> {
    let shown = title.filter(|title| !title.trim().is_empty()).unwrap_or(name);
    let item = ui_admit(ui::tree_item(ui::Label(ui::UiText::clipped(shown))).try_id(id))?;
    let item = if shown == name { item } else { item.description(ui::UiText::clipped(name)) };
    ui_admit(ui_admit(item.try_children(children))?.try_build())
}

fn property_label<'a>(field: &str, labels: &'a FormsLabels) -> &'a str {
    match field {
        "kind" => labels.kind.as_str(), "label" => labels.label.as_str(), "description" => labels.description.as_str(),
        "required" => labels.required.as_str(), "placeholder" => labels.placeholder.as_str(),
        "default" => labels.default.as_str(), "min" => labels.min.as_str(), "max" => labels.max.as_str(),
        "step" => labels.step_field.as_str(), "unit" => labels.unit.as_str(), "schema" => labels.schema.as_str(),
        "text" => labels.text.as_str(), "src" => labels.src.as_str(), "accept" => labels.accept.as_str(),
        "exampleId" => labels.example_id.as_str(),
        "expression" => labels.formula.as_str(), "score.points" => labels.points.as_str(), "score.correct" => labels.correct_answer.as_str(),
        "appearance" => labels.appearance.as_str(), "allowOther" => labels.allow_other.as_str(),
        "optionLines" => labels.option_lines.as_str(), "rowLines" => labels.matrix_rows.as_str(), "alt" => labels.alt_text.as_str(),
        "rules.minLength" => labels.rule_min_length.as_str(), "rules.maxLength" => labels.rule_max_length.as_str(),
        "rules.pattern" => labels.rule_pattern.as_str(), "rules.minSelected" => labels.rule_min_selected.as_str(),
        "rules.maxSelected" => labels.rule_max_selected.as_str(), "rules.earliest" => labels.rule_earliest.as_str(),
        "rules.latest" => labels.rule_latest.as_str(), "rules.message" => labels.rule_message.as_str(),
        _ => labels.label.as_str(),
    }
}

fn property_value(question: &FormQuestion, field: &str) -> String {
    match field {
        "label" => question.label.clone(), "description" => question.description.clone().unwrap_or_default(),
        "placeholder" => question.placeholder.clone().unwrap_or_default(),
        "default" => question.default.as_ref().map(crate::standards::v1::subsets::any::io::text::snapshot::dsl_string_value).unwrap_or_default(),
        "min" => question.min.map(|v| v.to_string()).unwrap_or_default(),
        "max" => question.max.map(|v| v.to_string()).unwrap_or_default(),
        "step" => question.step.map(|v| v.to_string()).unwrap_or_default(),
        "unit" => question.unit.clone().unwrap_or_default(), "schema" => question.schema.clone().unwrap_or_default(),
        "text" => question.text.clone().unwrap_or_default(), "src" => question.src.clone().unwrap_or_default(),
        "accept" => question.accept.clone().unwrap_or_default(), "exampleId" => question.example_id.clone().unwrap_or_default(),
        "alt" => question.alt.clone().unwrap_or_default(),
        "expression" => question.expression.as_ref().and_then(crate::schema::definition::formula::format).unwrap_or_default(),
        "score.points" => question.score.as_ref().map(|score| score.points.to_string()).unwrap_or_default(),
        "score.correct" => question.score.as_ref().map(|score| crate::schema::definition::correct_text(question, &score.correct)).unwrap_or_default(),
        "optionLines" => lines(question.options.as_deref()), "rowLines" => lines(question.rows.as_deref()),
        rule if rule.starts_with("rules.") => rule_value(question, &rule["rules.".len()..]),
        _ => String::new(),
    }
}

fn lines(options: Option<&[crate::FormQuestionOption]>) -> String {
    options.unwrap_or_default().iter().map(|option| option.label.as_str()).collect::<Vec<_>>().join("\n")
}

fn rule_value(question: &FormQuestion, field: &str) -> String {
    let Some(rules) = question.rules.as_ref() else { return String::new(); };
    let count = |value: Option<u32>| value.map(|value| value.to_string()).unwrap_or_default();
    match field {
        "minLength" => count(rules.min_length), "maxLength" => count(rules.max_length),
        "minSelected" => count(rules.min_selected), "maxSelected" => count(rules.max_selected),
        "pattern" => rules.pattern.clone().unwrap_or_default(), "earliest" => rules.earliest.clone().unwrap_or_default(),
        "latest" => rules.latest.clone().unwrap_or_default(), "message" => rules.message.clone().unwrap_or_default(),
        _ => String::new(),
    }
}

/// 📏️ Whether one input can hold the whole value; a longer text is never offered clipped, so a commit cannot shorten it.
pub fn fits(value: &str) -> bool { value.len() <= ui::UI_TEXT_MAX_BYTES }

fn appearance_label<'a>(appearance: &str, labels: &'a FormsLabels) -> &'a str {
    match appearance {
        "menu" => labels.appearance_menu.as_str(), "list" => labels.appearance_list.as_str(), "buttons" => labels.appearance_buttons.as_str(),
        "images" => labels.appearance_images.as_str(), "star" => labels.appearance_star.as_str(), "heart" => labels.appearance_heart.as_str(),
        _ => labels.appearance_numbers.as_str(),
    }
}

pub fn scalar_row(question: &FormQuestion, ids: &[String], field: &str, view: &semio_plugin::ViewModel, config: &crate::forms_config::FormsConfig) -> UiAssemblyResult<BuiltNode> {
    let labels = crate::editor::forms::terminology::forms_play_labels(view);
    let id = format!("forms-play-inspector.question.{field}");
    let label = property_label(field, labels);
    let args = arguments(vec![("field", ui_value_text(field)?), ("questionIds", question_ids(ids)?)])?;
    if field == "kind" {
        let contributions = crate::editor::forms::contributions::parse_contributions(config);
        let kinds = crate::editor::forms::contributions::catalogue_kinds(&contributions, view);
        let mut select = ui::select(ui_text_value(&question.kind)?);
        if !kinds.iter().any(|(kind, _, _)| kind == &question.kind) {
            select = ui_admit(select.try_item(ui_text_value(&question.kind)?, ui_label(&question.kind)?))?;
        }
        for (kind, label, _) in kinds { select = ui_admit(select.try_item(ui_text_value(kind)?, ui_label(label)?))?; }
        return row(&id, label, select, "patchQuestions", args);
    }
    if field == "appearance" {
        let offered = crate::editor::forms::support::appearances(&question.kind);
        let mut select = ui::select(ui_text_value(question.appearance.as_deref().unwrap_or(offered.first().copied().unwrap_or_default()))?);
        for appearance in offered { select = ui_admit(select.try_item(ui_text_value(appearance)?, ui_label(appearance_label(appearance, labels))?))?; }
        return row(&id, label, select, "patchQuestions", args);
    }
    if field == "allowOther" {
        return row(&id, label, ui::toggle(question.allow_other == Some(true)).text(ui_label(label)?), "patchQuestions", args);
    }
    if field == "required" || field == "default" && question.kind == "boolean" {
        let on = if field == "required" { question.required.unwrap_or(false) } else { question.default.as_ref().is_some_and(|value| *value == semio_framework_value::DslValue::Bool(true)) };
        return row(&id, label, ui::toggle(on).text(ui_label(label)?), "patchQuestions", args);
    }
    if field == "default" && matches!(question.kind.as_str(), "single" | "multi") || field == "score.correct" && question.kind == "single" {
        let unaddressable = question.options.iter().flatten().any(|option| !fits(&option.value) || question.kind == "multi" && !fits(&format!("{id}.{}.control", option.value)));
        if unaddressable { return tree_item_desc(id, label, Some(ui::UI_TEXT_CLIP_MARK.to_string())); }
    }
    if field == "default" && question.kind == "multi" {
        let mut rows = Vec::new();
        for option in question.options.iter().flatten() {
            let selected = question.default.as_ref().is_some_and(|value| matches!(value, semio_framework_value::DslValue::Array(items) if items.contains(&semio_framework_value::DslValue::String(option.value.clone()))));
            let shown = ui::UiText::clipped(&option.label);
            rows.push(row(&format!("{id}.{}", option.value), shown.as_str(), ui::toggle(selected).text(ui::Label(shown.clone())), "patchQuestionOptions", arguments(vec![("field", ui_value_text("default")?), ("optionValue", ui_value_text(&option.value)?), ("questionIds", question_ids(ids)?)])?)?);
        }
        return group(&id, label, rows);
    }
    if field == "default" && question.kind == "single" {
        let mut select = ui_admit(ui::select(ui_text_value(property_value(question, field))?).try_item(ui_text_value("")?, ui_label(labels.unset.as_str())?))?;
        for option in question.options.iter().flatten() {
            select = ui_admit(select.try_item(ui_text_value(&option.value)?, ui::Label(ui::UiText::clipped(&option.label))))?;
        }
        return row(&id, label, select, "patchQuestions", args);
    }
    if field == "score.correct" && matches!(question.kind.as_str(), "single" | "boolean") {
        let choices: Vec<(&str, &str)> = if question.kind == "boolean" { vec![("true", labels.yes.as_str()), ("false", labels.no.as_str())] } else { question.options.iter().flatten().map(|option| (option.value.as_str(), option.label.as_str())).collect() };
        let current = match question.score.as_ref().map(|score| &score.correct) {
            Some(semio_framework_value::DslValue::Bool(flag)) => flag.to_string(),
            Some(semio_framework_value::DslValue::String(value)) => value.clone(),
            _ => String::new(),
        };
        let mut select = ui_admit(ui::select(ui_text_value(current)?).try_item(ui_text_value("")?, ui_label(labels.no_correct_answer.as_str())?))?;
        for (value, label) in choices { select = ui_admit(select.try_item(ui_text_value(value)?, ui::Label(ui::UiText::clipped(label))))?; }
        return row(&id, label, select, "patchQuestions", args);
    }
    let kind = match field {
        "score.points" => ui::InputKind::Number,
        "min" | "max" | "step" | "rules.minLength" | "rules.maxLength" | "rules.minSelected" | "rules.maxSelected" => ui::InputKind::Number,
        "rules.earliest" | "rules.latest" if question.kind == "date" => ui::InputKind::Date,
        "description" | "text" | "optionLines" | "rowLines" => ui::InputKind::LongText,
        "default" => match question.kind.as_str() {
            "number" | "slider" | "rating" | "scale" => ui::InputKind::Number, "date" => ui::InputKind::Date,
            "color" => ui::InputKind::Color, "longText" => ui::InputKind::LongText, _ => ui::InputKind::Text,
        },
        _ => ui::InputKind::Text,
    };
    let value = property_value(question, field);
    if !fits(&value) {
        if field == "src" {
            let clear = arguments(vec![("field", ui_value_text(field)?), ("questionIds", question_ids(ids)?), ("value", ui_value_text("")?)])?;
            return named_group(&id, Some(label), field, vec![
                tree_item_desc(format!("{id}.present"), label, Some(labels.image_source_set.as_str().to_string()))?,
                input_row(&format!("{id}.replace"), label, ui::InputKind::Text, String::new(), "patchQuestions", args)?,
                button(&format!("{id}.remove"), labels.remove_source.as_str(), "patchQuestions", clear)?,
            ]);
        }
        return tree_item_desc(id, label, Some(ui::UI_TEXT_CLIP_MARK.to_string()));
    }
    if field == "default" && kind == ui::InputKind::Number {
        return row(&id, label, ui::input(kind).value(ui_text_value(&value)?).commit(ui_text_value(ui::UI_NUMBER_TEXT_COMMIT)?), "patchQuestions", args);
    }
    input_row(&id, label, kind, value, "patchQuestions", args)
}

pub fn option_row(question: &FormQuestion, option: &crate::FormQuestionOption, labels: &FormsLabels) -> UiAssemblyResult<BuiltNode> {
    let original_id = format!("forms-play-inspector.option.{}", option.value);
    let id = if fits(&format!("{original_id}.label.control")) {
        original_id
    } else {
        let index = question.options.iter().flatten().position(|candidate| std::ptr::eq(candidate, option))
            .or_else(|| question.options.iter().flatten().position(|candidate| candidate.value == option.value))
            .unwrap_or(0);
        format!("forms-play-inspector.oversized-option.{index}")
    };
    if !fits(&option.value) {
        return named_group(&id, Some(&option.label), &option.value, vec![
            tree_item_desc(format!("{id}.value"), labels.value.as_str(), Some(ui::UI_TEXT_CLIP_MARK.to_string()))?,
            tree_item_desc(format!("{id}.label"), labels.label.as_str(), Some(ui::UI_TEXT_CLIP_MARK.to_string()))?,
        ]);
    }
    let ids = || question_ids(&[question.id.clone()]);
    let mut rows = vec![
        text_row(&format!("{id}.value"), labels.value.as_str(), &option.value, "patchQuestionOptions", arguments(vec![("field", ui_value_text("value")?), ("optionValue", ui_value_text(&option.value)?), ("questionIds", ids()?)])?)?,
        if fits(&option.label) {
            text_row(&format!("{id}.label"), labels.label.as_str(), &option.label, "patchQuestionOptions", arguments(vec![("field", ui_value_text("label")?), ("optionValue", ui_value_text(&option.value)?), ("questionIds", ids()?)])?)?
        } else {
            tree_item_desc(format!("{id}.label"), labels.label.as_str(), Some(ui::UI_TEXT_CLIP_MARK.to_string()))?
        },
        text_row(&format!("{id}.src"), labels.option_image.as_str(), option.src.as_deref().filter(|src| fits(src)).unwrap_or(""), "patchQuestionOptions", arguments(vec![("field", ui_value_text("src")?), ("optionValue", ui_value_text(&option.value)?), ("questionIds", ids()?)])?)?,
    ];
    if option.src.as_deref().is_some_and(|src| !fits(src)) {
        rows.push(tree_item_desc(format!("{id}.src.present"), labels.option_image.as_str(), Some(labels.image_source_set.as_str().to_string()))?);
    }
    if option.src.as_deref().is_some_and(|src| !src.is_empty()) {
        rows.push(button(&format!("{id}.src.remove"), labels.remove_image.as_str(), "patchQuestionOptions", arguments(vec![("field", ui_value_text("src")?), ("optionValue", ui_value_text(&option.value)?), ("questionIds", ids()?), ("value", ui_value_text("")?)])?)?);
    }
    rows.extend(move_buttons(&id, question, question.options.as_deref(), &option.value, ["up", "down"], labels)?);
    rows.push(button(&format!("{id}.remove"), labels.remove_option.as_str(), "removeQuestionOption", arguments(vec![("optionValue", ui_value_text(&option.value)?), ("questionId", ui_value_text(&question.id)?)])?)?);
    named_group(&id, Some(&option.label), &option.value, rows)
}

pub fn vector_row(question: &FormQuestion, field: &crate::FormVectorField, labels: &FormsLabels) -> UiAssemblyResult<BuiltNode> {
    let id = format!("forms-play-inspector.vector.{}", field.key);
    let args = |property: &str| arguments(vec![("field", ui_value_text(property)?), ("fieldKey", ui_value_text(&field.key)?), ("questionId", ui_value_text(&question.id)?)]);
    named_group(&id, field.label.as_deref(), &field.key, vec![
        text_row(&format!("{id}.label"), labels.label.as_str(), field.label.as_deref().unwrap_or(&field.key), "patchVectorField", args("label")?)?,
        input_row(&format!("{id}.value"), labels.default.as_str(), ui::InputKind::Number, field.value.map(|value| value.to_string()).unwrap_or_default(), "patchVectorField", args("value")?)?,
        button(&format!("{id}.remove"), labels.remove.as_str(), "removeVectorField", arguments(vec![("fieldKey", ui_value_text(&field.key)?), ("questionId", ui_value_text(&question.id)?)])?)?,
    ])
}
