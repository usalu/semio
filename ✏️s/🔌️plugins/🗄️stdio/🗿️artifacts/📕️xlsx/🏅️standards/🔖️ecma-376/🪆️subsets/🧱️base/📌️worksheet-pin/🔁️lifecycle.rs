//! 🔁️ Interactive worksheet lifecycle: the per-row verbs the editor navigator offers and the arguments each one pre-fills on its app command. Pure, so the language-neutral fixture `🧪️tests/🧫️fixtures/🔁️lifecycle.json` and the Python oracle check the same arithmetic.

use semio_ui_locale::{AppLabels, Locale, Terminology};

pub const ADD_COMMAND: &str = "add-worksheet";
pub const RENAME_COMMAND: &str = "rename-worksheet";
pub const MOVE_COMMAND: &str = "move-worksheet";
pub const REMOVE_COMMAND: &str = "remove-worksheet";

// 🗣️ Complete multilingual labels of the navigator lifecycle controls; `default_name` is the stem of a generated new worksheet name.
semio_ui_locale::app_labels! {
    pub struct SheetLifecycleLabels {
        rename: native_en "Rename worksheet", native_de "Arbeitsblatt umbenennen", reuse_en "Rename worksheet", reuse_de "Arbeitsblatt umbenennen";
        move_up: native_en "Move worksheet up", native_de "Arbeitsblatt nach oben", reuse_en "Move worksheet up", reuse_de "Arbeitsblatt nach oben";
        move_down: native_en "Move worksheet down", native_de "Arbeitsblatt nach unten", reuse_en "Move worksheet down", reuse_de "Arbeitsblatt nach unten";
        remove: native_en "Remove worksheet", native_de "Arbeitsblatt entfernen", reuse_en "Remove worksheet", reuse_de "Arbeitsblatt entfernen";
        remove_last: native_en "A workbook must contain at least one worksheet.", native_de "Eine Arbeitsmappe muss mindestens ein Arbeitsblatt enthalten.", reuse_en "A workbook must contain at least one worksheet.", reuse_de "Eine Arbeitsmappe muss mindestens ein Arbeitsblatt enthalten.";
        add: native_en "Add worksheet", native_de "Arbeitsblatt hinzufügen", reuse_en "Add worksheet", reuse_de "Arbeitsblatt hinzufügen";
        default_name: native_en "Sheet", native_de "Tabelle", reuse_en "Sheet", reuse_de "Tabelle";
    }
}

/// 🗣️ Resolves the lifecycle label set for the session locale in the native terminology.
pub fn lifecycle_labels(locale: Locale) -> &'static SheetLifecycleLabels {
    SheetLifecycleLabels::labels(locale, Terminology::Native)
}

/// 🧾️ What one worksheet row offers: the 1-based destination of each move (`None` at the ends) and whether removal is allowed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowPlan {
    pub id: String,
    pub name: String,
    pub move_up: Option<u32>,
    pub move_down: Option<u32>,
    pub remove: bool,
}

/// 🧮️ Plans every row of the workbook order; the last remaining worksheet cannot be removed.
pub fn plan(index: &[(String, String)]) -> Vec<RowPlan> {
    let count = index.len();
    index.iter().enumerate().map(|(position, (id, name))| RowPlan {
        id: id.clone(),
        name: name.clone(),
        move_up: (position > 0).then_some(position as u32),
        move_down: (position + 1 < count).then_some(position as u32 + 2),
        remove: count > 1,
    }).collect()
}

/// 🏷️ The first free `{stem}{n}` for `n` from the worksheet count plus one, compared case-insensitively like the workbook does.
pub fn default_name(index: &[(String, String)], stem: &str) -> String {
    let first = index.len() + 1;
    let normalized_stem = stem.to_lowercase();
    let occupied: std::collections::HashSet<usize> = index.iter().filter_map(|(_, name)| {
        let normalized_name = name.to_lowercase();
        let suffix = normalized_name.strip_prefix(&normalized_stem)?;
        if !matches!(suffix.as_bytes().first(), Some(b'1'..=b'9')) {
            return None;
        }
        suffix.parse().ok().filter(|number| *number >= first)
    }).collect();
    let number = (first..).find(|number| !occupied.contains(number)).expect("the number of occupied names is finite");
    format!("{stem}{number}")
}
