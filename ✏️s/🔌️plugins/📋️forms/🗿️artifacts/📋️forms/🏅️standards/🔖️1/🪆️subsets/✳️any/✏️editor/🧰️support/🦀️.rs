//! 🧰️ Forms editor support — the action factory, the fixed-capacity UI admission helpers and the interaction domain ids that every window, panel and mode of the editor builds with, so none of them reaches back into the editor root.

use semio_framework_pack_json::Value;

//#region 🔖️Constants
pub const FORMS_PLAY_APP_ID: &str = "forms-play";
pub const FORMS_PLAY_WINDOW_TRY: &str = "forms-try";

/// 🎯️ An `ActionDescriptor` addressed at this app — the single factory every taxonomy node's chrome
/// (`🪟️windows/*`, `📌️panels/*`) builds its `on_change`/item actions with.
pub fn forms_action(action: &str, args: Option<semio_plugin::UiValue>) -> semio_plugin::UiAssemblyResult<(semio_plugin::ActionId, Option<semio_plugin::UiValue>)> {
    semio_plugin::ActionFactory::new(FORMS_PLAY_APP_ID).action(action, args)
}

/// 🏷️ Admits display text into a bounded semantic label.
pub fn ui_label(value: impl AsRef<str>) -> semio_plugin::UiAssemblyResult<semio_ui_contract::Label> {
    value.as_ref().try_into().map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "forms label admission failed"))
}

/// 🎟️ Propagates a rejected semantic UI admission.
pub fn ui_admit<T, E>(value: Result<T, E>) -> semio_plugin::UiAssemblyResult<T> {
    value.map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "forms UI admission failed"))
}

/// 🔤️ Admits text used by semantic controls.
pub fn ui_text_value(value: impl AsRef<str>) -> semio_plugin::UiAssemblyResult<semio_plugin::UiText> {
    semio_plugin::UiText::try_from_str(value.as_ref()).ok_or_else(|| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "forms text admission failed"))
}

/// 🧱️ Admits one fixed UI text action value without JSON staging.
pub fn ui_value_text(value: impl AsRef<str>) -> semio_plugin::UiAssemblyResult<semio_plugin::UiValue> {
    semio_plugin::UiText::try_from_str(value.as_ref()).map(semio_plugin::UiValue::Text).ok_or_else(|| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "fixed UI text admission failed"))
}

/// 🔘️ Admits one boolean UI action value.
pub fn ui_value_bool(value: bool) -> semio_plugin::UiValue {
    semio_plugin::UiValue::Bool(value)
}

/// 🔢️ Admits one numeric UI action value.
pub fn ui_value_number(value: impl Into<f64>) -> semio_plugin::UiValue {
    semio_plugin::UiValue::Number(value.into())
}

/// 📚️ Admits one fixed UI list action value without dynamic staging.
pub fn ui_value_list(values: impl IntoIterator<Item = semio_plugin::UiValue>) -> semio_plugin::UiAssemblyResult<semio_plugin::UiValue> {
    let mut builder = semio_plugin::UiListBuilder::try_new().ok_or_else(|| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "fixed UI list admission failed"))?;
    for value in values {
        builder.push(value).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "fixed UI list item admission failed"))?;
    }
    Ok(semio_plugin::UiValue::List(builder.finish()))
}

/// 🗺️ Admits one ordered fixed UI map action value without JSON staging.
pub fn ui_value_map(values: impl IntoIterator<Item = (&'static str, semio_plugin::UiValue)>) -> semio_plugin::UiAssemblyResult<semio_plugin::UiValue> {
    let mut builder = semio_plugin::UiMapBuilder::try_new().ok_or_else(|| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "fixed UI map admission failed"))?;
    for (key, value) in values {
        builder.push(key.to_owned(), value).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "fixed UI map entry admission failed"))?;
    }
    Ok(semio_plugin::UiValue::Map(builder.finish()))
}
//#endregion 🔖️Constants

//#region 🔖️Interaction
/// 🕹️ "fields" — the single FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM (26/08/14) interaction domain
/// this app declares: `HierarchyProvider::Topology` over the document's own step/question nesting
/// (steps are the "section" granularity, questions are the "field" granularity), transitive (selecting/
/// hovering a step covers its questions).
pub const FORMS_INTERACTION_FIELDS: &str = "fields";
pub const FORMS_INTERACTION_GRANULARITY_FIELD: &str = "field";
pub const FORMS_INTERACTION_GRANULARITY_SECTION: &str = "section";
//#endregion 🔖️Interaction

//#region 🔖️Values
/// 🔠️ Parses a command's JSON-blob payload field (`value_json`/`values_json`/…), falling back to
/// `Value::Null` on malformed or absent JSON — every one of these fields is best-effort text carried
/// across the wire, not a validated protocol.
pub fn parse_value_json(value_json: &str) -> Value {
    semio_framework_pack_json::parse(value_json, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap_or(Value::Null)
}
//#endregion 🔖️Values

//#region 🔖️Faults
/// 🚨️ A refused authoring input; its code selects the localized notice the shell shows.
pub fn forms_fault(code: impl Into<String>) -> semio_plugin::Fault {
    let code = code.into();
    semio_plugin::Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(code.clone()), code)
}

const FAULT_NOTICES: &[(&str, &str, &str)] = &[
    ("forms.question.missing", "This question no longer exists.", "Diese Frage gibt es nicht mehr."),
    ("forms.question.missing-step", "This page no longer exists.", "Diese Seite gibt es nicht mehr."),
    ("forms.question.missing-target", "The place to move to no longer exists.", "Das Ziel gibt es nicht mehr."),
    ("forms.question.invalid-position", "A question cannot go there.", "Dorthin kann keine Frage gelegt werden."),
    ("forms.question.duplicate-question", "This question already exists.", "Diese Frage gibt es schon."),
    ("forms.question.invalid-question", "This question is not valid.", "Diese Frage ist ungültig."),
    ("forms.step.missing", "This page no longer exists.", "Diese Seite gibt es nicht mehr."),
    ("forms.step.unknown-field", "This page has no such setting.", "Diese Seite hat keine solche Einstellung."),
    ("forms.selection.empty", "Select a question or a page first.", "Zuerst eine Frage oder Seite auswählen."),
    ("forms.selection.unmovable", "The selection cannot move further.", "Die Auswahl lässt sich nicht weiter verschieben."),
    ("forms.options.empty", "Enter at least one line.", "Mindestens eine Zeile eingeben."),
    ("forms.options.too-many", "Enter at most 200 lines.", "Höchstens 200 Zeilen eingeben."),
    ("forms.choice.missing-question", "This question no longer exists.", "Diese Frage gibt es nicht mehr."),
    ("forms.choice.missing-option", "This choice no longer exists.", "Diese Auswahlmöglichkeit gibt es nicht mehr."),
    ("forms.choice.invalid-json", "The choice value is not readable.", "Der Wert der Auswahl ist nicht lesbar."),
    ("forms.choice.invalid-value", "The choice value is not valid.", "Der Wert der Auswahl ist ungültig."),
    ("forms.choice.duplicate-option", "Another choice already has this value.", "Eine andere Auswahl hat bereits diesen Wert."),
    ("forms.choice.unknown-field", "A choice has no such property.", "Eine Auswahl hat keine solche Eigenschaft."),
    ("forms.vector.missing", "This component no longer exists.", "Diese Komponente gibt es nicht mehr."),
    ("forms.vector.duplicate-field", "This component already exists.", "Diese Komponente gibt es schon."),
    ("forms.patch.invalid-value", "This value is not valid for the question.", "Dieser Wert passt nicht zur Frage."),
    ("forms.patch.invalid-range", "The minimum must not exceed the maximum, and the step must be positive.", "Das Minimum darf das Maximum nicht übersteigen, und die Schrittweite muss positiv sein."),
    ("forms.patch.invalid-rules", "These rules contradict each other or use an unsupported pattern.", "Diese Regeln widersprechen sich oder verwenden ein nicht unterstütztes Muster."),
    ("forms.patch.unknown-field", "The question has no such setting.", "Die Frage hat keine solche Einstellung."),
    ("forms.patch.invalid-json", "The entered value is not readable.", "Der eingegebene Wert ist nicht lesbar."),
    ("forms.patch.invalid-condition", "This condition is not valid.", "Diese Bedingung ist ungültig."),
    ("forms.patch.invalid-target", "The questions to change are not valid.", "Die zu ändernden Fragen sind ungültig."),
    ("forms.form.invalid-value", "This value is not valid for the setting.", "Dieser Wert passt nicht zur Einstellung."),
    ("forms.form.schedule-order", "The form must open before it closes.", "Das Formular muss öffnen, bevor es schließt."),
    ("forms.form.link", "The link needs an https address.", "Der Link braucht eine https-Adresse."),
    ("forms.form.unknown-field", "The form has no such setting.", "Das Formular hat keine solche Einstellung."),
    ("forms.window.context-required", "This view change needs an open window.", "Diese Ansichtsänderung braucht ein offenes Fenster."),
];

/// 📣️ The English and German notice of every authoring fault.
pub fn fault_notices() -> &'static [(&'static str, semio_ui_locale::LocalizedLabel)] {
    static NOTICES: std::sync::LazyLock<Vec<(&'static str, semio_ui_locale::LocalizedLabel)>> = std::sync::LazyLock::new(|| FAULT_NOTICES.iter().map(|(code, en, de)| (*code, semio_ui_locale::LocalizedLabel::native(*en, *de))).collect());
    NOTICES.as_slice()
}
//#endregion 🔖️Faults

//#region 🔖️Appearances
/// 🎨️ The appearances a kind offers; the first is what an absent value means.
pub fn appearances(kind: &str) -> &'static [&'static str] {
    match kind {
        "single" => &["menu", "list", "buttons", "images"],
        "multi" => &["list", "buttons", "images"],
        "rating" => &["star", "heart", "number"],
        _ => &[],
    }
}
//#endregion 🔖️Appearances
