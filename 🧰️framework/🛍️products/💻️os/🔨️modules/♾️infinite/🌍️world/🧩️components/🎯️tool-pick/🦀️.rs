//! 🎯️ World3d tool pick state: what a running tool asks this surface for, what a click would take now and why the last one was refused.

use serde::Deserialize;

/// 🙋️ `selection_json.toolPick`: the operand kinds a tool accepts and the operands it already holds.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct WorldToolPickRequest {
    pub accept: Vec<String>,
    #[serde(default)]
    pub picked: Vec<String>,
}

/// 🧩️ What of an object a pick takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorldToolPickElement {
    Object,
    Vertex,
    Edge,
    Face,
}

impl WorldToolPickElement {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Object => "object",
            Self::Vertex => "vertex",
            Self::Edge => "edge",
            Self::Face => "face",
        }
    }
}

/// 📌️ One pickable element of one rendered instance; an object carries index 0.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorldToolPickMark {
    pub instance: String,
    pub element: WorldToolPickElement,
    pub index: u32,
}

/// 🎯️ The tool pick of one surface, kept apart from the user's selection, which it never changes.
#[derive(Clone, Debug, Default)]
pub struct WorldToolPickState {
    pub request: Option<WorldToolPickRequest>,
    /// 🔢️ Counts the changes of the accepted kinds, so a finger still down never answers a later question.
    pub epoch: u64,
    pub hover: Option<WorldToolPickMark>,
    /// 🚫️ The kind of the object the last click was refused for.
    pub refusal: Option<String>,
}

impl WorldToolPickState {
    /// 📥️ Takes over what the scene asks for and tells whether it changed; other accepted kinds end the hover mark and the refusal.
    pub fn ask(&mut self, request: Option<WorldToolPickRequest>) -> bool {
        if self.request == request {
            return false;
        }
        let accept = |request: &Option<WorldToolPickRequest>| request.as_ref().map(|request| request.accept.clone());
        if accept(&self.request) != accept(&request) {
            self.epoch += 1;
            self.hover = None;
            self.refusal = None;
        }
        self.request = request;
        true
    }

    /// 🗣️ The refusal of the last click in the given language.
    pub fn refusal_text(&self, locale: &str) -> Option<String> {
        self.refusal.as_ref().zip(self.request.as_ref()).map(|(kind, request)| world3d_tool_pick_message(kind, &request.accept, locale))
    }
}

/// 🗣️ Why a click was refused and what can be clicked instead, worded like `world3dToolPickMessage` of the React host.
pub fn world3d_tool_pick_message(kind: &str, accept: &[String], locale: &str) -> String {
    let german = locale.to_ascii_lowercase().starts_with("de");
    let name = |kind: &str| -> String {
        let (english, deutsch) = match kind {
            "vertex" => ("vertex", "Eckpunkt"),
            "edge" => ("edge", "Kante"),
            "wire" => ("curve", "Kurve"),
            "face" => ("face", "Fläche"),
            "shell" => ("surface", "Oberfläche"),
            "solid" => ("solid", "Körper"),
            other => (other, other),
        };
        String::from(if german { deutsch } else { english })
    };
    let list = accept.iter().map(|kind| name(kind)).collect::<Vec<_>>().join(", ");
    if german {
        format!("Hier nicht wählbar: {}. Anklickbar: {list}.", name(kind))
    } else {
        format!("Not accepted here: {}. Click: {list}.", name(kind))
    }
}
