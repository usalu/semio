//! 🧿 Typed gumball metadata retained with its authoritative Canvas layer.

/// 🧿 The gumball record of a `meta:gumball` layer.
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GumballMeta {
    pub active: bool,
    #[serde(default)] pub live_dispatch: bool,
    #[serde(default)] pub gesture_actions: Option<GumballGestureActions>,
    pub pivot_layer: [f64; 2],
    #[serde(default)] pub model_to_layer: Option<ModelToLayer>,
    #[serde(default)] pub bodies: Vec<[f64; 4]>,
    pub selection_ids: Vec<String>,
    pub config: GumballConfig,
}

/// 🧾 Keeps malformed gumball metadata distinct from a missing or null value.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum CanvasGumballValue { #[default] Absent, Invalid, Valid(GumballMeta) }

impl<'de> serde::Deserialize<'de> for CanvasGumballValue {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw: Box<serde_json::value::RawValue> = serde::Deserialize::deserialize(deserializer)?;
        Ok(match serde_json::from_str::<Option<GumballMeta>>(raw.get()) {
            Ok(None) => Self::Absent,
            Ok(Some(value)) => Self::Valid(value),
            Err(_) => Self::Invalid,
        })
    }
}
