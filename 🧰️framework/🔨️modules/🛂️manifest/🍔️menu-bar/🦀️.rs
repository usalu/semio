//! 🍔️ The menu bar of an app: which menu and which section every invocable entry of the manifest and the shell belongs to. Twin of `🟦️.ts`.

/// 🗺️ One menu with its two authored names and the categories it holds, in section order.
pub struct MenuBarLayout {
    pub id: &'static str,
    pub en: &'static str,
    pub de: &'static str,
    pub categories: &'static [&'static str],
}

/// 🗺️ Every menu, left to right. A category no menu names is listed under `actions`.
pub const MENU_BAR_LAYOUT: [MenuBarLayout; 8] = [
    MenuBarLayout { id: "file", en: "File", de: "Datei", categories: &["open", "artifact", "save", "transfer", "export", "sync", "general"] },
    MenuBarLayout { id: "edit", en: "Edit", de: "Bearbeiten", categories: &["history", "edit", "selection", "lasso", "filter", "transform", "settings"] },
    MenuBarLayout { id: "view", en: "View", de: "Ansicht", categories: &["view", "hand", "mode", "layout", "appearance", "language"] },
    MenuBarLayout { id: "create", en: "Create", de: "Erstellen", categories: &["create"] },
    MenuBarLayout { id: "tools", en: "Tools", de: "Werkzeuge", categories: &["tools", "utilities", "methods", "targets"] },
    MenuBarLayout { id: "actions", en: "Actions", de: "Aktionen", categories: &["actions"] },
    MenuBarLayout { id: "window", en: "Window", de: "Fenster", categories: &["window", "windows", "panels"] },
    MenuBarLayout { id: "help", en: "Help", de: "Hilfe", categories: &["help", "app"] },
];

/// 📇️ One invocable entry and the command category its author gave it.
#[derive(Clone, Copy, Debug)]
pub struct MenuBarEntry<'a> {
    pub id: &'a str,
    pub category: &'a str,
}

/// 📋️ One filled menu: its sections are divided by separators, each in the order the entries came in.
pub struct MenuBarMenu<'a> {
    pub layout: &'static MenuBarLayout,
    pub sections: Vec<Vec<&'a str>>,
}

/// 🍔️ The menus `entries` fill: empty menus are left out, and an id is listed once, at its first appearance.
pub fn menu_bar<'a>(entries: &[MenuBarEntry<'a>]) -> Vec<MenuBarMenu<'a>> {
    let mut sections: Vec<(&str, Vec<&'a str>)> = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for entry in entries {
        if !seen.insert(entry.id) { continue; }
        match sections.iter_mut().find(|(category, _)| *category == entry.category) {
            Some((_, ids)) => ids.push(entry.id),
            None => sections.push((entry.category, vec![entry.id])),
        }
    }
    let unknown: Vec<&str> = sections.iter().map(|(category, _)| *category).filter(|category| !MENU_BAR_LAYOUT.iter().any(|menu| menu.categories.contains(category))).collect();
    MENU_BAR_LAYOUT
        .iter()
        .filter_map(|layout| {
            let extra: &[&str] = if layout.id == "actions" { &unknown } else { &[] };
            let filled: Vec<Vec<&'a str>> = layout.categories.iter().chain(extra).filter_map(|category| sections.iter().find(|(name, _)| name == category).map(|(_, ids)| ids.clone())).collect();
            (!filled.is_empty()).then_some(MenuBarMenu { layout, sections: filled })
        })
        .collect()
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
