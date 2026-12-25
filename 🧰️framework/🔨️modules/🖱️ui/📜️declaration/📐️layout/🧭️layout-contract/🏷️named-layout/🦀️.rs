//! 🏷️ Named layouts: a catalogue entry wrapping one contract [`WindowLayout`] (the schema-owned window tree lives in `semio-ui-contract`, `presentation/layout`). See [`super`].

use super::*;
use semio_ui_locale::{Locale, LocalizedLabel, Terminology};

/// 🗂️ One selectable layout in the shell's layout catalogue.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValue, FromValue, semio_framework_value::RetireOwned)]
#[serde(rename_all = "camelCase")]
#[value(rename_all = "camelCase")]
pub struct NamedLayout {
    pub id: String,
    pub label: LocalizedLabel,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[value(skip_serializing_if = "Option::is_none")]
    pub icon_id: Option<IconName>,
    pub layout: WindowLayout,
    pub origin: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[value(skip_serializing_if = "Option::is_none")]
    pub group_path: Option<Vec<String>>,
}

pub fn create_named_layout(id: impl Into<String>, label: LocalizedLabel, layout: WindowLayout, origin: impl Into<String>, icon_id: Option<IconName>, group_path: Option<Vec<String>>) -> NamedLayout {
    NamedLayout { id: id.into(), label, icon_id, layout, origin: origin.into(), group_path }
}

impl NamedLayout {
    /// 💾️ A layout the user saved under their own name, which reads the same in every language.
    pub fn saved(id: impl Into<String>, name: impl Into<String>, layout: WindowLayout) -> NamedLayout {
        create_named_layout(id, LocalizedLabel::data(name), layout, "user", None, None)
    }

    /// 🔤️ The native-terminology name in German or English.
    pub fn title(&self, german: bool) -> &str {
        self.label.resolve(Terminology::Native, if german { Locale::De } else { Locale::En })
    }
}

pub fn merge_named_layouts(base: &[NamedLayout], extension: &[NamedLayout]) -> Vec<NamedLayout> {
    let mut merged: HashMap<String, NamedLayout> = HashMap::new();
    for entry in base {
        merged.insert(entry.id.clone(), entry.clone());
    }
    for entry in extension {
        merged.insert(entry.id.clone(), entry.clone());
    }
    merged.into_values().collect()
}
