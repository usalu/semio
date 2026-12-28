//! 🔗️ Typed, source-bound intent for a worksheet external link.

use semio_framework_value::{DslValue, FromValue, ToValue};
use semio_plugin::Fault;

pub const ACTION: &str = "open-link";
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::hyperlink::{self, Area};

/// 🪪️ A click names its source and original view; it never supplies a URL.
#[derive(Clone, Debug, PartialEq, Eq, ToValue, FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
pub struct OpenLinkIntent {
    pub instance: u32,
    pub revision: String,
    pub window: String,
    pub sheet: String,
    pub sheet_name: String,
    pub source: String,
}

/// 🧭 The current selection that the workbook owner must still authenticate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowSelection { Pinned, Navigator, WorkbookDefault }

impl OpenLinkIntent {
    /// 📐 Checks the complete bounded identity and parses its authored source rectangle.
    pub fn area(&self) -> Option<Area> {
        if self.revision.len() != 64 || !self.revision.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
            || [&self.window, &self.sheet, &self.sheet_name].iter().any(|value| value.is_empty() || value.len() > 256 || value.chars().any(char::is_control))
            || self.source.len() > 21 {
            return None;
        }
        hyperlink::area(&self.source)
    }

    /// 🪟 Verifies the originating view and selects the sheet authority to check in the workbook.
    pub fn authenticate_window<'a>(
        &self, instance: u32, revision: [u8; 32], window: Option<&str>,
        windows: impl Iterator<Item = (&'a str, &'a str)>,
        config_window: Option<&str>, pin: Option<&str>, navigator: Option<&str>,
    ) -> Option<WindowSelection> {
        if self.instance != instance || self.revision_bytes()? != revision || window != Some(self.window.as_str())
            || config_window.is_some_and(|id| id != self.window) { return None; }
        let mut count = 0;
        let mut matching = 0;
        for (id, kind) in windows {
            count += 1;
            if count > 64 { return None; }
            if id == self.window {
                if kind != "framework.window.table" { return None; }
                matching += 1;
            }
        }
        if matching != 1 { return None; }
        match (pin, navigator) {
            (Some(id), _) if id == self.sheet => Some(WindowSelection::Pinned),
            (Some(_), _) => None,
            (None, Some(id)) if id == self.sheet => Some(WindowSelection::Navigator),
            (None, Some(_)) => None,
            (None, None) => Some(WindowSelection::WorkbookDefault),
        }
    }

    /// 🧾 Decodes the rendered committed revision without accepting alternate spellings.
    pub fn revision_bytes(&self) -> Option<[u8; 32]> {
        self.area()?;
        let mut bytes = [0; 32];
        for (index, pair) in self.revision.as_bytes().chunks_exact(2).enumerate() {
            let digit = |byte: u8| if byte.is_ascii_digit() { byte - b'0' } else { byte - b'a' + 10 };
            bytes[index] = digit(pair[0]) * 16 + digit(pair[1]);
        }
        Some(bytes)
    }
}

/// 🔗️ Declares the authored link action on a read-only worksheet grid.
pub fn definition(mut grid: semio_plugin::WindowKindDefinition) -> semio_plugin::WindowKindDefinition {
    use semio_plugin::{ActionArgDef, ActionDefinition, ActionKind, InteractiveJobClassification};
    use semio_ui_locale::LocalizedLabel;
    let text = |id, en, de| ActionArgDef::text(id, LocalizedLabel::native(en, de)).required().hidden();
    let mut action = ActionDefinition::bounded_catalog(ACTION, LocalizedLabel::native("Open Worksheet Link", "Arbeitsblattlink öffnen"), ActionKind::View)
        .with_args([
            ActionArgDef::index("instance", LocalizedLabel::native("Viewer instance", "Ansichtsinstanz")).required().hidden(),
            text("revision", "Workbook revision", "Arbeitsmappenrevision"),
            text("window", "Worksheet window", "Arbeitsblattfenster"),
            text("sheet", "Worksheet identity", "Arbeitsblattkennung"),
            text("sheetName", "Worksheet name", "Arbeitsblattname"),
            text("source", "Linked cell range", "Verknüpfter Zellbereich"),
        ]).in_palette(false);
    action.semantics.execution.interactive_job = InteractiveJobClassification::Migrated;
    grid.actions.push(action);
    grid
}

/// 📥 Parses an exact action object and rejects extra or duplicate authority.
pub fn parse(args: Option<&DslValue>) -> Result<OpenLinkIntent, Fault> {
    let bad = || Fault::from("invalid worksheet hyperlink intent");
    let fields = args.and_then(DslValue::as_object).ok_or_else(bad)?;
    let names = ["instance", "revision", "window", "sheet", "sheetName", "source"];
    let scoped = fields.iter().filter(|(key, _)| key == "windowId").count();
    if scoped > 1 || fields.len() != names.len() + scoped || names.iter().any(|name| fields.iter().filter(|(key, _)| key == name).count() != 1) {
        return Err(bad());
    }
    let field = |name| fields.iter().find(|(key, _)| key == name).map(|(_, value)| value);
    if field("windowId").is_some_and(|value| value.as_str().is_none_or(|id| id.is_empty() || id.len() > 256 || id.chars().any(char::is_control))) {
        return Err(bad());
    }
    for (name, maximum) in [("revision", 64), ("window", 256), ("sheet", 256), ("sheetName", 256), ("source", 21)] {
        let value = field(name).and_then(DslValue::as_str).ok_or_else(bad)?;
        if value.len() > maximum { return Err(bad()); }
    }
    let intent = OpenLinkIntent {
        instance: field("instance").and_then(DslValue::as_u64).and_then(|value| u32::try_from(value).ok()).ok_or_else(bad)?,
        revision: field("revision").and_then(DslValue::as_str).ok_or_else(bad)?.to_owned(),
        window: field("window").and_then(DslValue::as_str).ok_or_else(bad)?.to_owned(),
        sheet: field("sheet").and_then(DslValue::as_str).ok_or_else(bad)?.to_owned(),
        sheet_name: field("sheetName").and_then(DslValue::as_str).ok_or_else(bad)?.to_owned(),
        source: field("source").and_then(DslValue::as_str).ok_or_else(bad)?.to_owned(),
    };
    intent.area().ok_or_else(bad)?;
    Ok(intent)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neutral_windows_require_origin_and_sheet_authority() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/open-link-window.json")).unwrap();
        let intent = OpenLinkIntent { instance: 7, revision: "a".repeat(64), window: "grid".into(), sheet: "rId1".into(), sheet_name: "Sheet 1".into(), source: "A1".into() };
        for case in fixture["cases"].as_array().unwrap() {
            let revision = if case["revision"].as_str().unwrap().starts_with('a') { [0xaa; 32] } else { [0xbb; 32] };
            let windows = case["windows"].as_array().unwrap().iter().map(|window| (window[0].as_str().unwrap(), window[1].as_str().unwrap()));
            let actual = intent.authenticate_window(case["instance"].as_u64().unwrap() as u32, revision, case["window"].as_str(), windows, case["config"].as_str(), case["pin"].as_str(), case["navigator"].as_str());
            let expected = match case["expected"].as_str().unwrap() {
                "pinned" => Some(WindowSelection::Pinned),
                "navigator" => Some(WindowSelection::Navigator),
                "default" => Some(WindowSelection::WorkbookDefault),
                _ => None,
            };
            assert_eq!(actual, expected, "{}", case["name"]);
        }
    }

    #[test]
    fn neutral_intents_accept_only_source_identity() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/open-link-intent.json")).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            let fields = case["intent"].as_object().unwrap().iter().map(|(key, value)| {
                let value = match value {
                    serde_json::Value::String(value) => DslValue::String(value.clone()),
                    serde_json::Value::Number(value) => DslValue::uint(value.as_u64().unwrap()),
                    _ => panic!("unexpected fixture value"),
                };
                (key.clone(), value)
            }).collect();
            assert_eq!(parse(Some(&DslValue::Object(fields))).is_ok(), case["valid"].as_bool().unwrap(), "{}", case["name"]);
        }
    }
}
