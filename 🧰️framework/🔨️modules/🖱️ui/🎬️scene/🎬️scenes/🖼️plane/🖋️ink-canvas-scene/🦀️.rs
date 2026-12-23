//! 🖋️ Ink canvas scene: the ink canvas interaction domain and the `InkCanvasScene` payload with its scene doc and value conversions. See [`super`].

use super::*;

//#region 🔖️InkCanvasScene
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct InkCanvasInteractionDomain {
    #[serde(deserialize_with = "deserialize_non_empty_interaction_domain_text")]
    pub id: String,
    #[serde(deserialize_with = "deserialize_non_empty_interaction_domain_text")]
    pub granularity_id: String,
}

impl ToValue for InkCanvasInteractionDomain {
    fn to_value(&self) -> DslValue {
        let mut entries = Vec::new();
        value_push(&mut entries, "id", &self.id);
        value_push(&mut entries, "granularityId", &self.granularity_id);
        DslValue::Object(entries)
    }
}

impl FromValue for InkCanvasInteractionDomain {
    fn from_value(value: DslValue) -> Result<Self, ValueError> {
        let entries = value.into_object()?;
        if let Some((field, _)) = entries.iter().find(|(field, _)| field != "id" && field != "granularityId") {
            return Err(ValueError::new(protocol::value::ValueRefusalKind::InvalidValue, format!("unknown field `{field}`")));
        }
        for field in ["id", "granularityId"] {
            if entries.iter().filter(|(candidate, _)| candidate == field).count() > 1 {
                return Err(ValueError::new(protocol::value::ValueRefusalKind::InvalidValue, format!("duplicate field `{field}`")));
            }
        }
        let domain = Self { id: value_decode(&entries, "id")?, granularity_id: value_decode(&entries, "granularityId")? };
        if domain.id.is_empty() || domain.granularity_id.is_empty() {
            return Err(ValueError::new(protocol::value::ValueRefusalKind::InvalidValue, "ink canvas interaction domain fields must be non-empty"));
        }
        Ok(domain)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct InkCanvasScene {
    pub document_json: String,
    #[serde(default = "ink_canvas_default_selection_json")]
    pub selection_json: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hovered_id: Option<String>,
    pub active_utility: String,
    pub view_mode: String,
    #[serde(default)]
    pub interactive: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub interaction_domain: Option<InkCanvasInteractionDomain>,
}

impl SceneDoc for InkCanvasScene {
    const SCHEMA: &'static str = "ink-canvas@1";
}

// 🚫️async: E1 pure accessor consumed by external-trait impls (serde default) — see R9
pub fn ink_canvas_default_selection_json() -> String {
    "[]".into()
}

impl InkCanvasScene {
    /** 🖊️ Builds an ink canvas scene with the default empty selection. */
    pub fn base(document_json: String, active_utility: String, view_mode: String, interactive: bool) -> Self {
        Self { document_json, selection_json: ink_canvas_default_selection_json(), hovered_id: None, active_utility, view_mode, interactive, interaction_domain: None }
    }
}

impl ToValue for InkCanvasScene {
    fn to_value(&self) -> DslValue {
        let mut entries = Vec::new();
        value_push(&mut entries, "documentJson", &self.document_json);
        value_push(&mut entries, "selectionJson", &self.selection_json);
        value_push_option(&mut entries, "hoveredId", &self.hovered_id);
        value_push(&mut entries, "activeUtility", &self.active_utility);
        value_push(&mut entries, "viewMode", &self.view_mode);
        value_push(&mut entries, "interactive", &self.interactive);
        value_push_option(&mut entries, "interactionDomain", &self.interaction_domain);
        DslValue::Object(entries)
    }
}

impl FromValue for InkCanvasScene {
    fn from_value(value: DslValue) -> Result<Self, ValueError> {
        let entries = value.into_object()?;
        Ok(Self {
            document_json: value_decode(&entries, "documentJson")?,
            selection_json: value_decode_default(&entries, "selectionJson", ink_canvas_default_selection_json)?,
            hovered_id: value_decode_option(&entries, "hoveredId")?,
            active_utility: value_decode(&entries, "activeUtility")?,
            view_mode: value_decode(&entries, "viewMode")?,
            interactive: value_decode_default(&entries, "interactive", Default::default)?,
            interaction_domain: value_decode_option(&entries, "interactionDomain")?,
        })
    }
}
//#endregion 🔖️InkCanvasScene

//#region 🔖️InkSignature
/// 🔢️ The serialized bytes of a signature value one scene carries; the TypeScript control commits no larger one.
pub const INK_SIGNATURE_MAX_BYTES: usize = 16_000;

/// ✒️ A signature as flat `x,y` integer strokes inside its own `width` × `height` coordinate space.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InkSignatureValue {
    pub width: u32,
    pub height: u32,
    pub strokes: Vec<Vec<u32>>,
}

/// 📨️ Where a changed signature goes: `action` receives `arguments` plus `argument` holding the value's JSON as UTF-8 chunks.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InkSignatureCommit {
    pub controller_id: String,
    pub action: String,
    pub argument: String,
    pub arguments: Vec<(String, String)>,
}

/// 🖊️ One signature control; without a `commit` it is a read-only preview. `locale` is `en` or `de`.
///
/// Schema: `🎬️scene/🧬️schema/✒️ink-signature/🔣️.json`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InkSignature {
    pub label: String,
    pub locale: String,
    pub disabled: bool,
    pub value: Option<InkSignatureValue>,
    pub commit: Option<InkSignatureCommit>,
}

fn json_string(value: &str) -> String {
    let mut text = String::with_capacity(value.len() + 2);
    text.push('"');
    for letter in value.chars() {
        match letter {
            '"' | '\\' => text.extend(['\\', letter]),
            control if control < ' ' => text.push_str(&format!("\\u{:04x}", u32::from(control))),
            other => text.push(other),
        }
    }
    text.push('"');
    text
}

fn json_members(members: &[(&str, String)]) -> String {
    format!("{{{}}}", members.iter().map(|(key, value)| format!("{}:{value}", json_string(key))).collect::<Vec<_>>().join(","))
}

fn value_json(width: u32, height: u32, strokes: &[Vec<u32>]) -> String {
    let strokes = strokes.iter().map(|stroke| format!("[{}]", stroke.iter().map(u32::to_string).collect::<Vec<_>>().join(","))).collect::<Vec<_>>().join(",");
    json_members(&[("width", width.to_string()), ("height", height.to_string()), ("strokes", format!("[{strokes}]"))])
}

/// 🪡️ The value's JSON within [`INK_SIGNATURE_MAX_BYTES`] and whether points had to go: every second inner point first, whole trailing strokes last.
fn bounded_value_json(value: &InkSignatureValue) -> (String, bool) {
    let mut json = value_json(value.width, value.height, &value.strokes);
    if json.len() <= INK_SIGNATURE_MAX_BYTES { return (json, false); }
    let mut strokes = value.strokes.clone();
    while json.len() > INK_SIGNATURE_MAX_BYTES {
        if strokes.iter().any(|stroke| stroke.len() > 4) {
            for stroke in strokes.iter_mut().filter(|stroke| stroke.len() > 4) {
                let points = stroke.len() / 2;
                *stroke = stroke.chunks_exact(2).enumerate().filter(|(index, _)| index % 2 == 0 || *index == points - 1).flat_map(|(_, point)| point.iter().copied()).collect();
            }
        } else {
            strokes.truncate(strokes.len() * 3 / 4);
        }
        json = value_json(value.width, value.height, &strokes);
    }
    (json, true)
}

impl InkCanvasScene {
    /// ✒️ The ink canvas in its `signature` view mode.
    pub fn signature(signature: &InkSignature) -> Self {
        let (value, reduced) = signature.value.as_ref().map_or_else(|| ("null".to_string(), false), bounded_value_json);
        let mut members = vec![
            ("schema", json_string("ink.signature")),
            ("label", json_string(&signature.label)),
            ("locale", json_string(&signature.locale)),
            ("disabled", signature.disabled.to_string()),
            ("reduced", reduced.to_string()),
            ("value", value),
        ];
        if let Some(commit) = &signature.commit {
            let arguments = commit.arguments.iter().map(|(key, value)| (key.as_str(), json_string(value))).collect::<Vec<_>>();
            members.push(("commit", json_members(&[("controllerId", json_string(&commit.controller_id)), ("action", json_string(&commit.action)), ("argument", json_string(&commit.argument)), ("arguments", json_members(&arguments))])));
        }
        Self::base(json_members(&members), "pencil".into(), "signature".into(), signature.commit.is_some() && !signature.disabled)
    }
}
//#endregion 🔖️InkSignature
