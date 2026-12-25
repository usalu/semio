"""🧮️ Guest side of the first screen: product name, default layout, grid bounds, gridlines and the toolbar of an unpicked sheet."""
P = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/"
B = P + "🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/"
E = B + "✏️editor/"
F = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/"
W = B + "📌️worksheet-pin/"

r = W + "🪟️windows.rs"
edit(r, """pub fn layout(details_kinds: &[&str]) -> semio_plugin::WindowLayout {""", """/// 🪟️ A narrow worksheet navigator beside the grid. `details_kinds` are inactive tabs behind the grid, so the grid keeps the width and a compact screen, which shows one window at a time, offers the same windows.
pub fn layout(details_kinds: &[&str]) -> semio_plugin::WindowLayout {""")
edit(r, """    let mut children = vec![stack(0.20, &[NAVIGATOR_KIND_ID]), stack(if details_kinds.is_empty() { 0.80 } else { 0.55 }, &[WINDOW_KIND_ID])];
    if !details_kinds.is_empty() { children.push(stack(0.25, details_kinds)); }
""", """    let grid: Vec<&str> = std::iter::once(WINDOW_KIND_ID).chain(details_kinds.iter().copied()).collect();
    let children = vec![stack(0.18, &[NAVIGATOR_KIND_ID]), stack(0.82, &grid)];
""")
edit(r, """fn command_button(id: &str, title: &str, icon: &str, controller_id: &str, command: &str, args: ui::UiValue, disabled_because: Option<&str>) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let mut builder = ui::button(ui::Label(UiText::clipped(title))).icon(UiText::clipped(icon)).try_id(id).map_err(|_| row_error("xlsx.sheet-control"))?;""", """fn command_button(id: &str, (shown, title): (&str, &str), icon: &str, controller_id: &str, command: &str, args: ui::UiValue, disabled_because: Option<&str>) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let mut builder = ui::button(ui::Label(UiText::clipped(shown))).icon(UiText::clipped(icon)).try_id(id).map_err(|_| row_error("xlsx.sheet-control"))?.try_label(title).map_err(|_| row_error("xlsx.sheet-control"))?;""")
edit(r, """    for (suffix, title, icon, destination) in [("up", labels.move_up.as_str(), "arrow-up", row.move_up), ("down", labels.move_down.as_str(), "arrow-down", row.move_down)] {""", """    for (suffix, title, icon, destination) in [("up", (labels.up.as_str(), labels.move_up.as_str()), "arrow-up", row.move_up), ("down", (labels.down.as_str(), labels.move_down.as_str()), "arrow-down", row.move_down)] {""")
edit(r, """labels.remove.as_str(), "trash-2",""", """(labels.delete.as_str(), labels.remove.as_str()), "trash-2",""")
edit(r, """    let button = ui::button(ui::Label(UiText::clipped(&name))).icon""", """    let button = ui::button(ui::Label(UiText::clipped(labels.create.as_str()))).icon""")
edit(r, """    ui::tree_item_builder(ui::Label(UiText::clipped(labels.add.as_str()))).try_id(ADD_ROW_ID)""", """    ui::tree_item_builder(ui::Label(UiText::clipped(labels.new_sheet.as_str()))).try_id(ADD_ROW_ID)""")

r = W + "🔁️lifecycle.rs"
edit(r, """        default_name: native_en "Sheet", native_de "Tabelle", reuse_en "Sheet", reuse_de "Tabelle";
""", """        default_name: native_en "Sheet", native_de "Tabelle", reuse_en "Sheet", reuse_de "Tabelle";
        up: native_en "Up", native_de "Hoch", reuse_en "Up", reuse_de "Hoch";
        down: native_en "Down", native_de "Runter", reuse_en "Down", reuse_de "Runter";
        delete: native_en "Remove", native_de "Entfernen", reuse_en "Remove", reuse_de "Entfernen";
        create: native_en "Add", native_de "Neu", reuse_en "Add", reuse_de "Neu";
        new_sheet: native_en "New sheet", native_de "Neues Blatt", reuse_en "New sheet", reuse_de "Neues Blatt";
""")

r = W + "🧪️tests/🦀️.rs"
append(r, """
#[test]
fn the_visible_navigator_words_are_short_and_the_control_names_stay_complete() {
    use crate::lifecycle::lifecycle_labels;
    use semio_ui_locale::Locale;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔤️short-labels.json")).unwrap();
    for (name, locale) in [("en", Locale::En), ("de", Locale::De)] {
        let labels = lifecycle_labels(locale);
        let shown = [labels.up.as_str(), labels.down.as_str(), labels.delete.as_str(), labels.create.as_str(), labels.new_sheet.as_str()];
        let expected: Vec<&str> = fixture[name].as_array().unwrap().iter().map(|word| word.as_str().unwrap()).collect();
        assert_eq!(shown.to_vec(), expected, "{name}");
        assert!(shown.iter().all(|word| word.chars().count() <= fixture["maximumCharacters"].as_u64().unwrap() as usize), "{name}");
    }
}
""")
create(W + "🧪️tests/🧫️fixtures/🔤️short-labels.json", '{ "maximumCharacters": 11, "en": ["Up", "Down", "Remove", "Add", "New sheet"], "de": ["Hoch", "Runter", "Entfernen", "Neu", "Neues Blatt"] }\n')

r = E + "🧪️tests/🔬️unit/🦀️.rs"
edit(r, """panic!("expected separate windows") };
    assert_eq!(children.len(), 3);""", """panic!("expected separate windows") };
    assert_eq!(children.len(), 2);""")

r = P + "🧪️tests/🔬️window-model-laws/🦀️.rs"
edit(r, """        assert_eq!(kinds, [details, source], "{name}");
        let first = tabs[0]["instanceId"].as_str().unwrap_or(details);
        assert_eq!(stack["activeWindowId"].as_str().unwrap_or(first), first, "{name}");""", """        assert_eq!(kinds, ["s.stdio.window.table", details, source], "{name}");
        let first = tabs[0]["instanceId"].as_str().unwrap_or("s.stdio.window.table");
        assert_eq!(stack["activeWindowId"].as_str().unwrap_or(first), first, "{name}");""")
append(r, """
#[test]
fn every_dialect_is_named_as_a_spreadsheet_in_english_and_german() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    for (name, build, _) in BUILDS {
        let app = build();
        for (locale, product) in [(semio_ui_locale::Locale::En, "Spreadsheet"), (semio_ui_locale::Locale::De, "Tabelle")] {
            let segments = &app.terminology_breadcrumbs["native"];
            assert_eq!(segments[0].resolve(semio_ui_locale::Terminology::Native, locale), product, "{name}");
            assert!(segments.iter().all(|segment| !segment.resolve(semio_ui_locale::Terminology::Native, locale).contains("stdio")), "{name}");
        }
    }
}
""")

names = {"": "", "strict": 'LocalizedLabel::native("Strict", "Streng")', "transitional": 'LocalizedLabel::native("Transitional", "Übergang")'}
for folder, extra in [("🧱️base", ""), ("🔒️strict", "strict"), ("🌉️transitional", "transitional")]:
    for role in ["✏️editor", "👁️viewer"]:
        rel = P + f"🏅️standards/🔖️ecma-376/🪆️subsets/{folder}/{role}/🦀️.rs"
        document = f'.document(["stdio", "xlsx", "{extra}"])' if extra else '.document(["stdio", "xlsx"])'
        segments = 'semio_plugin::LocalizedLabel::native("Spreadsheet", "Tabelle")' + (", semio_plugin::" + names[extra] if extra else "")
        edit(rel, document, document + f'.terminology_document("native", [{segments}])')

r = F + "🏗️builder/🧩️app/🏗️try-build-definition/🦀️.rs"
edit(r, """            if !(self.terminologies.iter().any(|id| id == terminology_id)) {""", """            if !(terminology_id == "native" || self.terminologies.iter().any(|id| id == terminology_id)) {""")

r = F + "🪟️window-kits/📊️table/🧮️data-grid/🦀️.rs"
edit(r, """impl TableWindowKit {
    /// 🗜️ A grid as a data window""", """impl TableWindowKit {
    /// 🔭️ The first row and column beyond what the host asks this grid to show (its scroll windows and its active cell), zero before its first request. A sheet without a fixed end grows past this.
    pub fn data_grid_reach(windows: &TreeWindows<'_>, id: &str) -> (usize, usize) {
        let reach = |key: &str| windows.requested_end(key);
        (reach(id).max(reach(&format!("{id}.active-row"))), reach(&super::table_column_window_key(id)).max(reach(&format!("{id}.active-column"))))
    }

    /// 🗜️ A grid as a data window""")
r = F + "🪟️window-kits/🌳️tree/🦀️.rs"
edit(r, """    pub fn take_position(&self, node_key: &str) -> Option<usize> {""", """    pub fn requested_end(&self, node_key: &str) -> usize {
        self.seat(&self.path_of(node_key)).map_or(0, |(request, _)| (request.offset as usize).saturating_add((request.rows as usize).max(1)))
    }

    /// 📍️ Takes a position the host filed as a request of its own, releasing the rows it held.
    pub fn take_position(&self, node_key: &str) -> Option<usize> {""")

r = E + "🎯️cell-selection/🦀️.rs"
edit(r, """/// 📏️ The rows and columns the grid of a sheet with these used lines""", """/// 🔭️ `extent` grown by the margins past the `reach` of the host's requests, up to the last row and column a worksheet has.
pub fn reached_extent((rows, columns): (usize, usize), (row_reach, column_reach): (usize, usize)) -> (usize, usize) {
    let grown = |base: usize, reach: usize, margin: u32, most: usize| if reach == 0 { base } else { base.max(reach.saturating_add(margin as usize)).min(most) };
    (grown(rows, row_reach, GRID_ROW_MARGIN, XLSX_MAX_ROW as usize), grown(columns, column_reach, GRID_COLUMN_MARGIN, XLSX_MAX_COLUMN as usize + 1))
}

/// 📏️ The rows and columns the grid of a sheet with these used lines""")
append(r, """
#[cfg(test)]
mod reach_laws {
    use super::{reached_extent, XLSX_MAX_COLUMN, XLSX_MAX_ROW};

    #[test]
    fn a_sheet_grows_past_what_is_asked_for_and_ends_at_xfd1048576() {
        assert_eq!(reached_extent((50, 11), (0, 0)), (50, 11));
        assert_eq!(reached_extent((50, 11), (50, 11)), (100, 21));
        assert_eq!(reached_extent((50, 11), (20, 3)), (70, 13));
        assert_eq!(reached_extent((50, 11), (XLSX_MAX_ROW as usize, XLSX_MAX_COLUMN as usize + 1)), (XLSX_MAX_ROW as usize, XLSX_MAX_COLUMN as usize + 1));
    }
}
""")

r = E + "🎭️modes/✏️edit/🪟️windows/🪟️main/🦀️.rs"
edit(r, """    let (row_total, column_total) = grid_extent((used_rows.max(figure_rows).max(geometry.reach.0), used_column.max(figure_column).max(geometry.reach.1)));
    let table_id = format!("xlsx-sheet-{sheet_ordinal}-grid");
""", """    let base_extent = grid_extent((used_rows.max(figure_rows).max(geometry.reach.0), used_column.max(figure_column).max(geometry.reach.1)));
    let table_id = format!("xlsx-sheet-{sheet_ordinal}-grid");
    let (row_total, column_total) = reached_extent(base_extent, TableWindowKit::data_grid_reach(windows, &table_id));
""")
edit(r, "use semio_s_artifact_stdio_xlsx_base_cell_value::selection::grid_extent;", "use semio_s_artifact_stdio_xlsx_base_cell_value::selection::{grid_extent, reached_extent};")
edit(r, """            sheets_domain: (semio_s_artifact_stdio_xlsx_worksheet_pin::SHEETS_DOMAIN, "worksheet"), summary: selection_summary::CAPABILITY,""", """            sheets_domain: (semio_s_artifact_stdio_xlsx_worksheet_pin::SHEETS_DOMAIN, "worksheet"), summary: selection_summary::CAPABILITY, extent: base_extent,""")

r = E + "🗺️sheet-view/🦀️.rs"
edit(r, """pub fn view_value(request: &ViewRequest<'_>, frozen_rows: usize, frozen_columns: usize)""", """pub fn view_value(request: &ViewRequest<'_>, frozen_rows: usize, frozen_columns: usize)""") if False else None
edit(r, """        ("summary", text(request.summary)?),
""", """        ("summary", text(request.summary)?),
        ("gridLines", ui::UiValue::Bool(worksheet_root(request.document, request.sheet_id).is_none_or(shows_grid_lines))),
        ("bounds", numbers([request.extent.0 as f64, request.extent.1 as f64, f64::from(XLSX_MAX_ROW), f64::from(XLSX_MAX_COLUMN) + 1.0])?),
""")
edit(r, """/// 🧾️ The argument map of the grid's view binding""", """/// #️⃣ Whether the first view of a worksheet shows its gridlines, which it does unless the file says `showGridLines="0"`.
pub fn shows_grid_lines(root: &XmlNode) -> bool {
    let child = |node: &XmlNode, name: &str| match node {
        XmlNode::Element { children, .. } => children.iter().find(|child| matches!(child, XmlNode::Element { name: own, .. } if own.rsplit(':').next() == Some(name))),
        _ => None,
    };
    let Some(XmlNode::Element { attrs, .. }) = child(root, "sheetViews").and_then(|views| child(views, "sheetView")) else { return true };
    !attrs.iter().any(|attr| attr.name == "showGridLines" && matches!(attr.value.as_str(), "0" | "false"))
}

/// 🧾️ The argument map of the grid's view binding""")

r = E + "🎨️cell-format/🦀️.rs"
edit(r, """    let all_rows = top == 0 && bottom as usize + 1 >= rows;
    let all_columns = left == 0 && right as usize + 1 >= columns;""", """    let all_rows = top == 0 && bottom as usize + 1 == rows;
    let all_columns = left == 0 && right as usize + 1 == columns;""")
edit(r, """/// 🧰️ The formatting toolbar of one grid window: every control shows the state of the first picked cell and names the picked ranges.""", """/// 🧰️ The formatting toolbar of one grid window: every control shows the state of the first picked cell. Before anything is picked on the shown sheet it shows and formats A1, the cell the grid starts on.""")
edit(r, """    let Some((_, areas)) = picked(ids).filter(|(sheet, _)| sheet == sheet_id) else {
        let text = say(locale, "Select cells to format them.", "Zum Formatieren Zellen auswählen.");
        return Some(WindowEngagement { status: Some(vec![WindowEngagementStatus { id: format!("xlsx-format/{window}/select"), text: text.into() }]), ..empty });
    };
""", """    let held = picked(ids).filter(|(sheet, _)| sheet == sheet_id).map(|(_, areas)| areas);
    let unpicked = held.is_none();
    let areas = held.unwrap_or_else(|| vec![[0; 4]]);
""")
edit(r, """        if let Some(value) = value {
            args.push(("value".to_owned(), DslValue::String(value.into())));
        }
""", """        if let Some(value) = value {
            args.push(("value".to_owned(), DslValue::String(value.into())));
        }
        if unpicked {
            args.push(("sheet".to_owned(), DslValue::String(sheet_id.into())));
            args.push(("ranges".to_owned(), DslValue::String("0,0,0,0".into())));
        }
""")
start = """    let horizontal = look.horizontal.as_deref();"""
old_options = read(r).split("    let options = vec![\n", 1)[1].split("    ];\n    let code = code_of(&look);", 1)[0]
new_options = """        run("undo", "Undo (↶)", "Rückgängig (↶)", "undo"),
        run("redo", "Redo (↷)", "Wiederholen (↷)", "redo"),
        toggle("bold", "Bold (B)", "Fett (F)", look.font.bold, "bold"),
        toggle("italic", "Italic (I)", "Kursiv (K)", look.font.italic, "italic"),
        toggle("underline", "Underline (U)", "Unterstrichen (U)", look.font.underline, "underline"),
        aligned("left", "Align left (⇤)", "Linksbündig (⇤)", "horizontal", horizontal, "left"),
        aligned("center", "Center (↔)", "Zentriert (↔)", "horizontal", horizontal, "center"),
        aligned("right", "Align right (⇥)", "Rechtsbündig (⇥)", "horizontal", horizontal, "right"),
        run("sort-ascending", "Sort ascending (A→Z)", "Aufsteigend sortieren (A→Z)", "sort-ascending"),
        run("sort-descending", "Sort descending (Z→A)", "Absteigend sortieren (Z→A)", "sort-descending"),
        run("filter", "Filter (▽)", "Filtern (▽)", "filter-toggle"),
        toggle("strike", "Strikethrough (S)", "Durchgestrichen (D)", look.font.strike, "strike"),
        aligned("top", "Align top (⤒)", "Oben ausrichten (⤒)", "vertical", vertical, "top"),
        aligned("middle", "Align middle (↕)", "Mittig ausrichten (↕)", "vertical", vertical, "center"),
        aligned("bottom", "Align bottom (⤓)", "Unten ausrichten (⤓)", "vertical", vertical, "bottom"),
        toggle("wrap", "Wrap text (↵)", "Textumbruch (↵)", look.wrap, "wrap"),
        option("outdent", "Decrease indent (⇐)", "Einzug verkleinern (⇐)", None, "indent", Some("-1")),
        option("indent", "Increase indent (⇒)", "Einzug vergrößern (⇒)", None, "indent", Some("1")),
        option("more-decimals", "More decimals (.0+)", "Mehr Dezimalstellen (.0+)", None, "decimals", Some("1")),
        option("fewer-decimals", "Fewer decimals (.0−)", "Weniger Dezimalstellen (.0−)", None, "decimals", Some("-1")),
        option("clear", "Clear formats (✕)", "Formate löschen (✕)", None, "clear", None),
"""
edit(r, "    let options = vec![\n" + old_options, """    let run = |key: &str, en: &'static str, de: &'static str, command: &str| WindowEngagementOption {
        id: format!("xlsx-format/{window}/{key}"), label: Some(say(locale, en, de).into()), icon_id: None, pressed: None, disabled: None, action: Some(ActionDescriptor { controller_id: controller.into(), action: command.into(), args: None }),
    };
    let options = vec![
""" + new_options)

r = E + "🎨️cell-format/🧪️tests/🦀️.rs"
edit(r, """    for (locale, label) in [(Locale::En, "Underline"), (Locale::De, "Unterstrichen")] {""", """    for (locale, label) in [(Locale::En, "Underline (U)"), (Locale::De, "Unterstrichen (U)")] {""")
edit(r, """    for option in bar.options.unwrap() {
        let arguments = option.action.and_then(|action| action.args).unwrap();""", """    for option in bar.options.unwrap() {
        let Some(arguments) = option.action.and_then(|action| action.args) else { continue };""")
edit(r, """    assert!(idle.options.is_none() && idle.status.is_some());""", """    let options = idle.options.unwrap();
    for key in ["undo", "redo", "bold", "italic", "underline", "left", "center", "right", "sort-ascending", "sort-descending", "filter"] {
        assert!(options.iter().any(|option| option.id == format!("xlsx-format/w/{key}")), "{key} is one press away before anything is picked");
    }
    let bold = options.into_iter().find(|option| option.id == "xlsx-format/w/bold").unwrap();
    let arguments = bold.action.and_then(|action| action.args).unwrap();
    assert!(arguments.get("ranges").is_some() && arguments.get("sheet").is_some(), "an unpicked sheet formats A1");
    assert_eq!(idle.controls.unwrap().len(), 6);""")

edit(E + "🗺️sheet-view/🦀️.rs", """    pub summary: &'a str,
}""", """    pub summary: &'a str,
    /// 📐️ The rows and columns a click on a whole column or row selects.
    pub extent: (usize, usize),
}""")
edit(B + "🧪️tests/🔬️performance/window.rs", """sheets_domain: ("sheets", "worksheet"), summary: "" };""", """sheets_domain: ("sheets", "worksheet"), summary: "", extent: (1000, 16) };""")
append(E + "🗺️sheet-view/🦀️.rs", """
#[cfg(test)]
#[path = "🧪️tests/🔲️gridlines.rs"]
mod gridline_tests;
""")
create(E + "🗺️sheet-view/🧪️tests/🔲️gridlines.rs", """//! 🔲️ The gridline setting of a sheet view against a workbook openpyxl writes, see `🐍️gridlines.py`.

use super::shows_grid_lines;
use semio_s_artifact_stdio_xlsx_base_io::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::xlsx_worksheet_part_path;

#[test]
fn a_sheet_hides_its_gridlines_only_where_openpyxl_turned_them_off() {
    let snapshot = decode_xlsx(include_bytes!("🧫️fixtures/🔲️gridlines.xlsx")).unwrap();
    for (sheet, shown) in [("Shown", true), ("Hidden", false)] {
        let part = xlsx_worksheet_part_path(&snapshot, sheet).unwrap();
        assert_eq!(shows_grid_lines(snapshot.xml_part(&part).unwrap().document.root.as_ref().unwrap()), shown, "{sheet}");
    }
}
""")
create(E + "🗺️sheet-view/🧪️tests/🐍️gridlines.py", '''"""🔲️ Writes and checks the gridline fixture with openpyxl. Run: python3 -I 🐍️gridlines.py [--write]"""
import pathlib, sys
import openpyxl

FIXTURE = pathlib.Path(__file__).parent / "🧫️fixtures" / "🔲️gridlines.xlsx"
SHEETS = {"Shown": True, "Hidden": False}

if "--write" in sys.argv:
    book = openpyxl.Workbook()
    book.remove(book.active)
    for name, shown in SHEETS.items():
        book.create_sheet(name).sheet_view.showGridLines = shown
    book.save(FIXTURE)
read = openpyxl.load_workbook(FIXTURE)
assert {sheet.title: sheet.sheet_view.showGridLines is not False for sheet in read} == SHEETS
print("ok")
''')
