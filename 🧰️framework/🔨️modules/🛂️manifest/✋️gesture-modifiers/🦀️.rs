//! ✋️ Gesture modifiers of an app: what holding a key does while pointing, declared once and listed in the shortcut
//! overview. Schema: `🧬️schema/🔣️.json`; twin of `🟦️.ts`; neutral cases: `🧪️tests/🧫️fixtures/🔣️.json`.

use std::collections::BTreeSet;

use semio_ui_locale::LocalizedLabel;
use serde::Deserialize;

use super::shortcuts::{ShortcutRow, ShortcutScope, ShortcutTopic};

/// ⌨️ A key held during a pointer gesture; `Mod` is Command on Apple and Control elsewhere.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GestureKey {
    Shift,
    Alt,
    Mod,
    Space,
}

impl GestureKey {
    pub fn chord_part(self) -> &'static str {
        match self {
            Self::Shift => "shift",
            Self::Alt => "alt",
            Self::Mod => "mod",
            Self::Space => "space",
        }
    }
}

/// 🌐️ A label in both authored languages.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GestureText {
    pub en: String,
    pub de: String,
}

/// ✋️ One declared modifier; `utilities` empty means every utility.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GestureModifierDefinition {
    pub id: String,
    pub keys: Vec<GestureKey>,
    pub gesture: GestureText,
    pub effect: GestureText,
    pub utilities: Vec<String>,
}

/// 📇️ The overview rows of the declared modifiers: the held keys as chords, "gesture: effect" as the label, limited to the
/// utilities that have them. They are never dispatched and never collide with key bindings.
pub fn gesture_modifier_rows(modifiers: &[GestureModifierDefinition]) -> Vec<ShortcutRow> {
    modifiers
        .iter()
        .map(|modifier| ShortcutRow {
            control_id: format!("gesture:{}", modifier.id),
            label: LocalizedLabel::native(&format!("{}: {}", modifier.gesture.en, modifier.effect.en), &format!("{}: {}", modifier.gesture.de, modifier.effect.de)),
            keys: modifier.keys.iter().map(|key| key.chord_part()).collect::<Vec<_>>().join("+"),
            topic: ShortcutTopic::Tools,
            scope: ShortcutScope::App,
            yields: false,
            contexts: modifier.utilities.iter().map(|utility| format!("utility:{utility}")).collect::<BTreeSet<_>>(),
        })
        .collect()
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
