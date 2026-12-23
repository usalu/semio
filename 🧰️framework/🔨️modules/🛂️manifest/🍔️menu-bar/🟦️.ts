/** 🍔️ The menu bar of an app: which menu and which section every invocable entry of the manifest and the shell belongs to. Twin of `🦀️.rs`. */

/** 🗃️ The menus, left to right. */
export type MenuBarMenuIdV1 = "file" | "edit" | "view" | "create" | "tools" | "actions" | "window" | "help";

/** 🌐️ A label in both authored languages. */
export type MenuBarLabelV1 = { readonly en: string; readonly de: string };

/** 📇️ One invocable entry and the command category its author gave it. */
export type MenuBarEntryV1 = { readonly id: string; readonly category: string };

/** 📋️ One menu: its sections are divided by separators, each in the order the entries came in. */
export type MenuBarMenuV1 = { readonly id: MenuBarMenuIdV1; readonly label: MenuBarLabelV1; readonly sections: readonly (readonly string[])[] };

/** 🗺️ Every menu with the categories it holds, in section order. A category no menu names is listed under `actions`. */
export const MENU_BAR_LAYOUT_V1: readonly { readonly id: MenuBarMenuIdV1; readonly label: MenuBarLabelV1; readonly categories: readonly string[] }[] = [
  { id: "file", label: { en: "File", de: "Datei" }, categories: ["open", "artifact", "save", "transfer", "export", "sync", "general"] },
  { id: "edit", label: { en: "Edit", de: "Bearbeiten" }, categories: ["history", "selection", "lasso", "filter", "transform", "settings"] },
  { id: "view", label: { en: "View", de: "Ansicht" }, categories: ["view", "hand", "mode", "layout", "appearance", "language"] },
  { id: "create", label: { en: "Create", de: "Erstellen" }, categories: ["create"] },
  { id: "tools", label: { en: "Tools", de: "Werkzeuge" }, categories: ["tools", "utilities", "methods", "targets"] },
  { id: "actions", label: { en: "Actions", de: "Aktionen" }, categories: ["actions"] },
  { id: "window", label: { en: "Window", de: "Fenster" }, categories: ["window", "windows", "panels"] },
  { id: "help", label: { en: "Help", de: "Hilfe" }, categories: ["help", "app"] },
];

/** 🍔️ The menus `entries` fill: empty menus are left out, and an id is listed once, at its first appearance. */
export function menuBarV1(entries: readonly MenuBarEntryV1[]): readonly MenuBarMenuV1[] {
  const known = new Set(MENU_BAR_LAYOUT_V1.flatMap((menu) => menu.categories));
  const sections = new Map<string, string[]>();
  const seen = new Set<string>();
  for (const { id, category } of entries) {
    if (seen.has(id)) continue;
    seen.add(id);
    const section = sections.get(category);
    if (section) section.push(id);
    else sections.set(category, [id]);
  }
  const unknown = [...sections.keys()].filter((category) => !known.has(category));
  return MENU_BAR_LAYOUT_V1.flatMap(({ id, label, categories }) => {
    const filled = (id === "actions" ? [...categories, ...unknown] : categories).flatMap((category) => {
      const section = sections.get(category);
      return section ? [section] : [];
    });
    return filled.length ? [{ id, label, sections: filled }] : [];
  });
}
