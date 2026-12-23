//! 🔌️ Flow extension manifest contracts.
use neural_engine::{ColdRetire, OperatorInfo, Registry, Schema, Tree};
use semio_framework_value::{DslValue, FromValue, ToValue};
use std::collections::BTreeMap;

// #region 🔖️Manifest
/// 📋️ `flow.extension` manifest encoded through the first-party value contract.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct FlowExtensionManifest {
    pub schema: String,
    pub id: String,
    pub name: String,
    pub version: String,
    pub activation_events: Vec<String>,
    pub contributes: FlowExtensionContributes,
}

/// 🎁️ Contributed extension surface.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct FlowExtensionContributes {
    pub schemas: Vec<Schema>,
    pub operators: Vec<OperatorInfo>,
    #[value(default)]
    pub conversions: Vec<FlowConversion>,
    #[value(default)]
    pub controls: Vec<FlowControl>,
    #[value(default)]
    pub displays: Vec<FlowDisplay>,
    #[value(default)]
    pub templates: Vec<FlowTemplate>,
    #[value(default)]
    pub translations: FlowTranslations,
}

/// 🔀️ One direct value type conversion: the operator Flow evaluates when a wire joins `from` to `to`.
#[derive(Clone, Debug, PartialEq, Eq, ToValue, FromValue)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct FlowConversion {
    pub from: String,
    pub to: String,
    pub operator: String,
}

/// 🎚️ The closed set of input controls a canvas draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub enum FlowControlKind {
    Slider,
    Number,
    Toggle,
    Text,
    Choice,
    Color,
    Date,
    Button,
    File,
}

/// 🕹️ The control of one input channel, with its range, choices or accepted file types.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct FlowControl {
    pub operator: String,
    pub channel: String,
    pub kind: FlowControlKind,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub min: Option<f64>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub step: Option<f64>,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<String>,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub accept: Vec<String>,
}

/// 🖥️ The closed set of output displays a canvas draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub enum FlowDisplayKind {
    Text,
    Number,
    Table,
    Chart,
    Image,
    Color,
    Geometry,
    Tree,
}

/// 📺️ The display of one output channel (`operator` and `channel`) or of every value of one type (`value_type`).
#[derive(Clone, Debug, PartialEq, Eq, ToValue, FromValue)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct FlowDisplay {
    pub kind: FlowDisplayKind,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub operator: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub channel: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub value_type: Option<String>,
}

/// 🧬️ One named cluster shown in the palette, its graph as data.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct FlowTemplate {
    pub id: String,
    pub tree: Tree,
}

/// 🗣️ One text in every supported language; neither is a fallback of the other.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, ToValue, FromValue)]
#[value(deny_unknown_fields)]
pub struct FlowText {
    pub en: String,
    pub de: String,
}

/// 🌐️ The texts of one operator, schema or template.
#[derive(Clone, Debug, Default, PartialEq, Eq, ToValue, FromValue)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct FlowTranslation {
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<FlowText>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<FlowText>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<FlowText>,
    #[value(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub channels: BTreeMap<String, FlowText>,
    #[value(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub choices: BTreeMap<String, FlowText>,
}

/// 📚️ Translations of one extension by operator, schema or template id — the shape of its `🌐️translations/🔣️.json`.
pub type FlowTranslations = BTreeMap<String, FlowTranslation>;
// #endregion 🔖️Manifest

// #region 🔖️Surface
/// 🧷️ One admitted template with its graph as canonical JSON.
#[derive(Clone, Debug, PartialEq, Eq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct FlowTemplateRecord {
    pub id: String,
    pub tree_json: String,
}

/// 🪟️ Everything one admitted extension contributes besides its operators and schemas, as a canvas reads it.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct FlowExtensionSurface {
    pub id: String,
    pub plugin_id: String,
    pub name: String,
    pub version: String,
    pub operators: Vec<String>,
    pub conversions: Vec<FlowConversion>,
    pub controls: Vec<FlowControl>,
    pub displays: Vec<FlowDisplay>,
    pub templates: Vec<FlowTemplateRecord>,
    pub translations: FlowTranslations,
}

/// 🩺️ Why one manifest, or one member of it, was left out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub enum FlowDiagnosticCode {
    Unreadable,
    DuplicateExtension,
    DuplicateOperator,
    DuplicateSchema,
    DuplicateConversion,
    DuplicateTemplate,
    UnknownOperator,
    UnknownChannel,
    InvalidControl,
    InvalidDisplay,
    InvalidTemplate,
    DanglingWire,
    InvalidVersion,
    InvalidConversion,
}

/// 🚨️ One left-out contribution: the extension it came from, the manifest member, the subject and, for a conflict, who keeps it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct FlowExtensionDiagnostic {
    pub extension_id: String,
    pub plugin_id: String,
    pub code: FlowDiagnosticCode,
    pub member: String,
    pub subject: String,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub other: Option<String>,
    pub message: FlowText,
}

impl FlowExtensionDiagnostic {
    /// 🏗️ Writes the English and German message of one left-out contribution.
    pub fn new(extension_id: &str, plugin_id: &str, code: FlowDiagnosticCode, member: &str, subject: &str, other: Option<&str>) -> Self {
        let kept = other.unwrap_or_default();
        let (en, de) = match code {
            FlowDiagnosticCode::Unreadable => (format!("The manifest cannot be read: {subject}"), format!("Das Manifest ist nicht lesbar: {subject}")),
            FlowDiagnosticCode::DuplicateExtension => (format!("Extension {subject:?} is also contributed by {kept:?}, which keeps it"), format!("Die Erweiterung {subject:?} wird auch von {kept:?} beigesteuert und dort behalten")),
            FlowDiagnosticCode::DuplicateOperator => (format!("Operator {subject:?} of {extension_id:?} is kept by {kept:?}"), format!("Der Operator {subject:?} aus {extension_id:?} bleibt bei {kept:?}")),
            FlowDiagnosticCode::DuplicateSchema => (format!("Schema {subject:?} of {extension_id:?} is kept by {kept:?}"), format!("Das Schema {subject:?} aus {extension_id:?} bleibt bei {kept:?}")),
            FlowDiagnosticCode::DuplicateConversion => (format!("Conversion {subject:?} of {extension_id:?} is kept by {kept:?}"), format!("Die Umwandlung {subject:?} aus {extension_id:?} bleibt bei {kept:?}")),
            FlowDiagnosticCode::DuplicateTemplate => (format!("Template {subject:?} of {extension_id:?} is kept by {kept:?}"), format!("Die Vorlage {subject:?} aus {extension_id:?} bleibt bei {kept:?}")),
            FlowDiagnosticCode::UnknownOperator => (format!("The {member} member names the unknown operator {subject:?}"), format!("Der Eintrag in {member} nennt den unbekannten Operator {subject:?}")),
            FlowDiagnosticCode::UnknownChannel => (format!("The {member} member names the unknown channel {subject:?}"), format!("Der Eintrag in {member} nennt den unbekannten Kanal {subject:?}")),
            FlowDiagnosticCode::InvalidControl => (format!("The control of {subject:?} has no valid range or choices"), format!("Das Bedienelement für {subject:?} hat keinen gültigen Bereich oder keine Auswahl")),
            FlowDiagnosticCode::InvalidDisplay => (format!("The display {subject:?} names neither an output channel nor a value type"), format!("Die Anzeige {subject:?} nennt weder einen Ausgabekanal noch einen Werttyp")),
            FlowDiagnosticCode::InvalidTemplate => (format!("The template {subject:?} has no id or no nodes"), format!("Die Vorlage {subject:?} hat keine Kennung oder keine Knoten")),
            FlowDiagnosticCode::InvalidVersion => (format!("The version {subject:?} of {extension_id:?} is not a version number such as 1.0.0"), format!("Die Version {subject:?} von {extension_id:?} ist keine Versionsnummer wie 1.0.0")),
            FlowDiagnosticCode::InvalidConversion => (format!("The operator {kept:?} cannot convert {subject:?}"), format!("Der Operator {kept:?} kann {subject:?} nicht umwandeln")),
            FlowDiagnosticCode::DanglingWire => (format!("The wire {kept:?} of template {subject:?} from extension {extension_id:?} names a node the template lacks"), format!("Die Leitung {kept:?} der Vorlage {subject:?} aus der Erweiterung {extension_id:?} nennt einen Knoten, den die Vorlage nicht hat")),
        };
        Self { extension_id: extension_id.into(), plugin_id: plugin_id.into(), code, member: member.into(), subject: subject.into(), other: other.map(Into::into), message: FlowText { en, de } }
    }
}
// #endregion 🔖️Surface

/// 🧩️ Declared widget contribution.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct FlowExtensionWidget {
    pub kind: String,
    pub name: String,
    pub summary: String,
}

/// ⌘️ Declared command contribution.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct FlowExtensionCommand {
    pub id: String,
    pub title: String,
}

/// ⚙️ Declared setting contribution. `default` is a `DslValue` directly (was `serde_json::Value`) —
/// the same tenth-seam pass; no bridge needed since `DslValue` already implements `ToValue`/`FromValue`.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct FlowExtensionSetting {
    pub id: String,
    #[value(rename = "type")]
    pub setting_type: String,
    pub default: DslValue,
    pub description: String,
}

/// 🔢️ Builds the `DslValue` for a [`FlowExtensionSetting::default`] of a whole number — factored
/// out so extension crates never need to construct one themselves.
pub fn integer_setting_default(value: i64) -> DslValue {
    value.to_value()
}

// #region 🔖️Builder
/// 🧩️ Everything one extension declares besides its operators and schemas.
#[derive(Default)]
pub struct FlowExtensionMembers {
    pub conversions: Vec<FlowConversion>,
    pub controls: Vec<FlowControl>,
    pub displays: Vec<FlowDisplay>,
    pub templates: Vec<FlowTemplate>,
}

/// 📇️ The one declaration an extension hands the SDK: its identity, registry, translations file text and members.
pub struct FlowExtensionDefinition<'a> {
    pub id: &'a str,
    pub name: &'a str,
    pub version: &'a str,
    pub registry: &'a Registry,
    pub translations_json: &'a str,
    pub members: FlowExtensionMembers,
}

/// 📦️ Builds the `flow.extension` manifest JSON of one extension, refusing a translations file that cannot be read.
pub fn extension_manifest(definition: FlowExtensionDefinition<'_>) -> Result<String, semio_framework_value::ValueError> {
    let translations = semio_framework_pack_json::from_json_str::<FlowTranslations>(definition.translations_json, semio_framework_pack_json::JsonMemberPolicy::Reject)
        .map_err(|error| semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, error.to_string()))?;
    let FlowExtensionMembers { conversions, controls, displays, templates } = definition.members;
    Ok(encode_manifest(FlowExtensionManifest {
        schema: "flow.extension".into(),
        id: definition.id.into(),
        name: definition.name.into(),
        version: definition.version.into(),
        activation_events: vec!["onStartup".into()],
        contributes: FlowExtensionContributes { schemas: definition.registry.schema_catalogue(), operators: definition.registry.operator_catalogue(), conversions, controls, displays, templates, translations },
    }))
}

fn encode_manifest(mut manifest: FlowExtensionManifest) -> String {
    let encoded = semio_framework_pack_json::to_json_string(&manifest);
    std::mem::take(&mut manifest.contributes.schemas).retire_cold();
    std::mem::take(&mut manifest.contributes.operators).retire_cold();
    for template in std::mem::take(&mut manifest.contributes.templates) {
        template.tree.retire_cold();
    }
    encoded
}

/// 📦️ Builds a `flow.extension` JSON manifest from registry catalogue metadata.
#[allow(clippy::too_many_arguments, reason = "the signature the extension bundles call until each moves to extension_manifest")]
pub fn build_manifest_json(id: &str, name: &str, version: &str, registry: &Registry, activation_events: Vec<String>, _widgets: Vec<FlowExtensionWidget>, _commands: Vec<FlowExtensionCommand>, _settings: Vec<FlowExtensionSetting>) -> String {
    encode_manifest(FlowExtensionManifest {
        schema: "flow.extension".into(),
        id: id.into(),
        name: name.into(),
        version: version.into(),
        activation_events,
        contributes: FlowExtensionContributes { schemas: registry.schema_catalogue(), operators: registry.operator_catalogue(), conversions: Vec::new(), controls: Vec::new(), displays: Vec::new(), templates: Vec::new(), translations: FlowTranslations::new() },
    })
}
// #endregion 🔖️Builder
