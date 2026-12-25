exec(open("apply.py", encoding="utf-8").read())
CL = X + "🎮️commands/🦀️.rs"
edit(CL, '#[path = "sheet-actions.rs"]\npub mod sheet_actions;\n', '#[path = "sheet-actions.rs"]\npub mod sheet_actions;\n#[path = "menus.rs"]\npub mod menus;\n')
ED = X + "🦀️.rs"
edit(ED, """//#region 🔖️Manifest
""", """//#region 🔖️Manifest
/// 🍔️ Puts every command under the menu a spreadsheet user looks for it in, with its icon, for the menu bar, the palette and the command panel.
pub fn xlsx_group_commands(definition: &mut semio_plugin::AppDefinition) {
    for command in &mut definition.commands {
        if let Some((group, icon)) = semio_s_artifact_stdio_xlsx_base_commands::menus::place(&command.id) {
            command.category = group.into();
            command.icon_id = icon.into();
        }
    }
}

""")
edit(ED, """    semio_s_artifact_stdio_xlsx_worksheet_pin::windows::install_sheet_interaction(&mut definition, main::WINDOW_KIND_ID, semio_s_artifact_stdio_xlsx_worksheet_pin::windows::NAVIGATOR_KIND_ID);
    definition
}""", """    semio_s_artifact_stdio_xlsx_worksheet_pin::windows::install_sheet_interaction(&mut definition, main::WINDOW_KIND_ID, semio_s_artifact_stdio_xlsx_worksheet_pin::windows::NAVIGATOR_KIND_ID);
    xlsx_group_commands(&mut definition);
    definition
}""")
edit(ED, """#[cfg(test)]
mod artifact_tree_contract {""", """#[cfg(test)]
mod menu_laws {
    /// 🍔️ Law: the compiled menu table is the table of record, and no palette command of the editor stays in the flat list.
    #[test]
    fn every_command_of_the_palette_lies_in_a_spreadsheet_menu() {
        let record: serde_json::Value = serde_json::from_str(include_str!("🎮️commands/🍔️menus.json")).unwrap();
        let rows: usize = record.as_object().unwrap().values().map(|commands| commands.as_object().unwrap().len()).sum();
        assert_eq!(rows, semio_s_artifact_stdio_xlsx_base_commands::menus::MENUS.len());
        for (id, group, icon) in semio_s_artifact_stdio_xlsx_base_commands::menus::MENUS {
            assert_eq!(record[group][id].as_str(), Some(icon), "{id}");
        }
        let flat: Vec<String> = super::create_xlsx_editor().commands.iter().filter(|command| command.in_palette && command.category == "document" && !command.id.contains("snapshot")).map(|command| command.id.clone()).collect();
        assert_eq!(flat, Vec::<String>::new());
    }

    /// 🚀️ Law: a command of the palette asks in a form only where it needs an answer; every other one runs at once.
    #[test]
    fn only_commands_that_need_an_answer_ask_before_they_run() {
        let asking: std::collections::BTreeSet<String> = super::create_xlsx_editor().commands.iter()
            .filter(|command| command.in_palette && !command.id.contains("snapshot") && command.args.iter().any(|argument| !matches!(argument.presentation, Some(semio_plugin::ArgPresentation::Hidden))))
            .map(|command| command.id.clone()).collect();
        assert_eq!(asking.into_iter().collect::<Vec<_>>(), ["add-worksheet", "copy-format", "custom-number-format", "move-worksheet", "remove-worksheet", "rename-worksheet"]);
    }
}

#[cfg(test)]
mod artifact_tree_contract {""")
S = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/"
for subset in ["🔒️strict", "🌉️transitional"]:
    rel = S + subset + "/✏️editor/🦀️.rs"
    edit(rel, """    worksheet_windows::install_sheet_interaction(&mut definition, main::WINDOW_KIND_ID, worksheet_windows::NAVIGATOR_KIND_ID);
    definition
}""", """    worksheet_windows::install_sheet_interaction(&mut definition, main::WINDOW_KIND_ID, worksheet_windows::NAVIGATOR_KIND_ID);
    semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::xlsx_group_commands(&mut definition);
    definition
}""")
V = X + "🖼️drawings/view.rs"
edit(V, """        let mut declared = arguments();
        if id == INSERT_PICTURE_FILE {""", """        let mut declared: Vec<ActionArgDef> = arguments().into_iter().map(unasked).collect();
        if id == INSERT_PICTURE_FILE {""")
edit(V, """        if id == INSERT_PICTURE_FILE {
            let hidden = |mut argument: ActionArgDef| {
                argument.presentation = Some(semio_plugin::ArgPresentation::Hidden);
                argument
            };
            declared.extend([""", """        if id == INSERT_PICTURE_FILE {
            let hidden = unasked;
            declared.extend([""")
UNASKED = """/// ⌨️ What a command of this module states is filled in by the panel or the selection, never asked of a person: an argument a person
/// could enter would make the shell open the command's form instead of running it.
fn unasked(mut argument: ActionArgDef) -> ActionArgDef {
    argument.presentation = Some(semio_plugin::ArgPresentation::Hidden);
    argument
}

"""
edit(V, "/// 🎛️ Declares the picture and chart commands.\n", UNASKED + "/// 🎛️ Declares the picture and chart commands.\n")
RV = X + "🚦️rules/view.rs"
edit(RV, "let command = CommandDefinition::bounded_catalog(id, LocalizedLabel::native(en, de), \"document\", kind).with_args(arguments()).with_in_palette(palette);", "let command = CommandDefinition::bounded_catalog(id, LocalizedLabel::native(en, de), \"document\", kind).with_args(arguments().into_iter().map(unasked)).with_in_palette(palette);")
edit(RV, """            let mut argument = text(name, name, name);
            argument.presentation = Some(semio_plugin::ArgPresentation::Hidden);
            argument""", """            unasked(text(name, name, name))""")
text = open(f"{N}/{RV}", encoding="utf-8").read()
at = text.index("pub fn with_commands(builder")
doc = text.rfind("\n\n", 0, at) + 2
head = text[doc:at]
edit(RV, head + "pub fn with_commands(builder", UNASKED + head + "pub fn with_commands(builder")
PV = X + "🔄️pivot/view.rs"
edit(PV, "let command = CommandDefinition::bounded_catalog(id, LocalizedLabel::native(en, de), \"document\", kind).with_args(arguments()).with_in_palette(palette);", "let command = CommandDefinition::bounded_catalog(id, LocalizedLabel::native(en, de), \"document\", kind).with_args(arguments().into_iter().map(unasked)).with_in_palette(palette);")
text = open(f"{N}/{PV}", encoding="utf-8").read()
at = text.index("pub fn with_commands(builder")
doc = text.rfind("\n\n", 0, at) + 2
head = text[doc:at]
edit(PV, head + "pub fn with_commands(builder", UNASKED + head + "pub fn with_commands(builder")
print(repr(head))
MB = "🧰️framework/🔨️modules/🛂️manifest/🍔️menu-bar/"
edit(MB + "🟦️.ts", """  { id: "create", label: { en: "Create", de: "Erstellen" }, categories: ["create"] },
""", """  { id: "insert", label: { en: "Insert", de: "Einfügen" }, categories: ["insert"] },
  { id: "format", label: { en: "Format", de: "Format" }, categories: ["format"] },
  { id: "page", label: { en: "Page", de: "Seite" }, categories: ["page"] },
  { id: "formulas", label: { en: "Formulas", de: "Formeln" }, categories: ["formulas"] },
  { id: "data", label: { en: "Data", de: "Daten" }, categories: ["data"] },
  { id: "review", label: { en: "Review", de: "Überprüfen" }, categories: ["review"] },
  { id: "sheet", label: { en: "Sheet", de: "Blatt" }, categories: ["sheet"] },
  { id: "create", label: { en: "Create", de: "Erstellen" }, categories: ["create"] },
""")
edit(MB + "🦀️.rs", "pub const MENU_BAR_LAYOUT: [MenuBarLayout; 8] = [", "pub const MENU_BAR_LAYOUT: [MenuBarLayout; 15] = [")
edit(MB + "🦀️.rs", """    MenuBarLayout { id: "create", en: "Create", de: "Erstellen", categories: &["create"] },
""", """    MenuBarLayout { id: "insert", en: "Insert", de: "Einfügen", categories: &["insert"] },
    MenuBarLayout { id: "format", en: "Format", de: "Format", categories: &["format"] },
    MenuBarLayout { id: "page", en: "Page", de: "Seite", categories: &["page"] },
    MenuBarLayout { id: "formulas", en: "Formulas", de: "Formeln", categories: &["formulas"] },
    MenuBarLayout { id: "data", en: "Data", de: "Daten", categories: &["data"] },
    MenuBarLayout { id: "review", en: "Review", de: "Überprüfen", categories: &["review"] },
    MenuBarLayout { id: "sheet", en: "Sheet", de: "Blatt", categories: &["sheet"] },
    MenuBarLayout { id: "create", en: "Create", de: "Erstellen", categories: &["create"] },
""")
p = MB + "🧪️tests/🧫️fixtures/🔣️.json"
edit(p, """    {
      "name": "categories no menu names go under actions, an id is listed once",""", """    {
      "name": "the spreadsheet menus stand between view and create, in their own order",
      "entries": [
        { "id": "insert-chart", "category": "insert" },
        { "id": "duplicate-sheet", "category": "sheet" },
        { "id": "note-edit", "category": "review" },
        { "id": "sort-ascending", "category": "data" },
        { "id": "recalculate", "category": "formulas" },
        { "id": "page-setup", "category": "page" },
        { "id": "toggle-bold", "category": "format" },
        { "id": "find-open", "category": "selection" }
      ],
      "expected": [
        { "id": "edit", "en": "Edit", "de": "Bearbeiten", "sections": [["find-open"]] },
        { "id": "insert", "en": "Insert", "de": "Einfügen", "sections": [["insert-chart"]] },
        { "id": "format", "en": "Format", "de": "Format", "sections": [["toggle-bold"]] },
        { "id": "page", "en": "Page", "de": "Seite", "sections": [["page-setup"]] },
        { "id": "formulas", "en": "Formulas", "de": "Formeln", "sections": [["recalculate"]] },
        { "id": "data", "en": "Data", "de": "Daten", "sections": [["sort-ascending"]] },
        { "id": "review", "en": "Review", "de": "Überprüfen", "sections": [["note-edit"]] },
        { "id": "sheet", "en": "Sheet", "de": "Blatt", "sections": [["duplicate-sheet"]] }
      ]
    },
    {
      "name": "categories no menu names go under actions, an id is listed once",""")
put(X + "🎮️commands/🧪️tests/🔬️menus/🟦️.ts", '''/** 🍔️ The spreadsheet's command table against the framework: every menu it names is a menu of the bar, every icon one of the repository's
 * set, and lodash finds no command listed twice. */
import { expect, test } from "bun:test";
import uniq from "lodash/uniq";
import { MENU_BAR_LAYOUT_V1 } from "../../../../../../../../../../../../../🧰️framework/🔨️modules/🛂️manifest/🍔️menu-bar/🟦️.ts";
import { ICON_NAMES } from "../../../../../../../../../../../../../🧰️framework/🔨️modules/🖼️assets/🔣️icons/🤖️generated/🖼️icons/🟦️.ts";
import table from "../../🍔️menus.json";

const rows = Object.entries(table).flatMap(([group, commands]) => Object.entries(commands).map(([id, icon]) => ({ group, id, icon })));

test("every command has one menu of the bar and an icon of the set", () => {
  const categories = new Set(MENU_BAR_LAYOUT_V1.flatMap((menu) => menu.categories));
  expect(rows.filter((row) => !categories.has(row.group))).toEqual([]);
  expect(rows.filter((row) => !(ICON_NAMES as readonly string[]).includes(row.icon))).toEqual([]);
  expect(uniq(rows.map((row) => row.id))).toHaveLength(rows.length);
});
''')
