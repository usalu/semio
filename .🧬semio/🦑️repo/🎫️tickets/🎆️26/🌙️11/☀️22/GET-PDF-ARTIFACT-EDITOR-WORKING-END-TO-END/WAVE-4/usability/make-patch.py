"""🩹️ Writes view-controls-grouping.patch from the current Rust sources without touching them: python3 -I make-patch.py (run from the repository root)."""
import difflib, pathlib

PAGE = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page"
CONTROLS, TOOLS, TEXT, WINDOWS = f"{PAGE}/🧭️view-controls/🦀️.rs", f"{PAGE}/🧭️view-controls/🧰️tool-rows/🦀️.rs", f"{PAGE}/🧭️view-controls/🔤️text-rows/🦀️.rs", f"{PAGE}/🪟️windows/🦀️.rs"
changed = {}


def edit(path, old, new, count=1):
    text = changed.get(path) or pathlib.Path(path).read_text(encoding="utf8")
    assert text.count(old) == count, (path, old, text.count(old))
    changed[path] = text.replace(old, new)


edit(CONTROLS, """fn choice(id: &str,""", """/// 🗂️ One foldable family of tools; folded ones take a single line.
fn family(id: &str, label: &str, open: bool, rows: Vec<semio_ui_contract::BuiltNode>) -> UiAssemblyResult<semio_ui_contract::BuiltNode> {
    let mut section = ui::section(ui::Label(UiText::clipped(label))).default_open(open).try_id(id).map_err(|_| controls_error("pdf.view.family-id"))?;
    for row in rows {
        section = section.try_child(row).map_err(|_| controls_error("pdf.view.family-child"))?;
    }
    section.try_build().map_err(|_| controls_error("pdf.view.family"))
}

fn choice(id: &str,""")
edit(CONTROLS, """    let mut inserting = Vec::new();
    for kind""", """    let (mut writing, mut shaping, mut forms, mut paging) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for kind""")
edit(CONTROLS, """        inserting.push(choice(id, name, controller_id, kind, &view.placement)?);
    }""", """        let target = match kind {
            "text" | "note" | "freeText" | "stamp" => &mut writing,
            "rectangle" | "ellipse" | "line" | "image" => &mut shaping,
            "page" => &mut paging,
            _ => &mut forms,
        };
        target.push(choice(id, name, controller_id, kind, &view.placement)?);
    }""")
text = changed[CONTROLS]
start, end = text.index("    if !placements.is_empty() {\n        inserting.push("), text.index("    for row in rows {\n        column")
changed[CONTROLS] = text[:start] + """    let tools = if replaces && !placements.is_empty() { Some(tool_rows(controller_id, view, stamped, locale)?) } else { None };
    let armed = view.placement.as_str();
    let mut viewing = vec![group("pdf-view-pages", label("Pages", "Seiten"), navigation)?, group("pdf-view-zoom", label("Zoom", "Zoom"), zooming)?];
    let mut shortcuts = None;
    let (mut drawing, mut cropping, mut stamping) = (Vec::new(), Vec::new(), Vec::new());
    if let Some(tools) = tools {
        viewing.push(group("pdf-view-tools", label("Layout", "Anordnung"), tools.view)?);
        (drawing, cropping, stamping, shortcuts) = (tools.draw, tools.crop, tools.stamps, tools.shortcuts);
    }
    viewing.extend(shortcuts);
    let mut rows = vec![family("pdf-view-family-view", label("View", "Ansicht"), true, viewing)?, family("pdf-view-family-find", label("Find and replace", "Suchen und ersetzen"), !view.query.is_empty(), vec![group("pdf-view-search", label("Search", "Suche"), finding)?])?];
    let selecting = text_rows(replaces, !placements.is_empty(), controller_id, view, locale)?;
    let mut texts = Vec::new();
    if !writing.is_empty() {
        texts.push(group("pdf-view-insert-texts", label("Insert", "Einfügen"), writing)?);
    }
    texts.extend(selecting);
    if !texts.is_empty() {
        rows.push(family("pdf-view-family-text", label("Text", "Text"), [TEXT_TOOL, "text", "note", "freeText", "stamp"].contains(&armed), texts)?);
    }
    shaping.extend(drawing);
    if !shaping.is_empty() {
        rows.push(family("pdf-view-family-shapes", label("Shapes and drawing", "Formen und Zeichnen"), ["rectangle", "ellipse", "line", "image", "ink"].contains(&armed), vec![group("pdf-view-insert-shapes", label("Shapes", "Formen"), shaping)?])?);
    }
    if !forms.is_empty() {
        rows.push(family("pdf-view-family-forms", label("Form fields", "Formularfelder"), armed.ends_with("-field"), vec![group("pdf-view-insert-fields", label("Form fields", "Formularfelder"), forms)?])?);
    }
    paging.extend(cropping);
    let mut pages_rows = Vec::new();
    if !paging.is_empty() {
        pages_rows.push(group("pdf-view-insert-pages", label("Pages", "Seiten"), paging)?);
    }
    if !stamping.is_empty() {
        pages_rows.push(group("pdf-view-stamps", label("Headers, footers, watermark", "Kopf-, Fußzeilen, Wasserzeichen"), stamping)?);
    }
    if !pages_rows.is_empty() {
        rows.push(family("pdf-view-family-pages", label("Page tools", "Seitenwerkzeuge"), armed == "crop", pages_rows)?);
    }
    if !placements.is_empty() {
        rows.push(line("pdf-view-placement", hint, true)?);
    }
    let mut column = ui::column().try_id("pdf-view-rows").map_err(|_| controls_error("pdf.view.root-id"))?;
""" + text[end:]

edit(TOOLS, """/// 🧰️ The pen, crop, stamp and help rows of `view`; `stamped` counts the pages that carry a stamp.
pub fn tool_rows(controller_id: &str, view: &ViewState, stamped: usize, locale: Locale) -> UiAssemblyResult<Vec<semio_ui_contract::BuiltNode>> {""", """/// 🧰️ The tool controls of one view, by the family they belong to.
pub struct ToolRows {
    pub view: Vec<semio_ui_contract::BuiltNode>,
    pub draw: Vec<semio_ui_contract::BuiltNode>,
    pub crop: Vec<semio_ui_contract::BuiltNode>,
    pub stamps: Vec<semio_ui_contract::BuiltNode>,
    pub shortcuts: Option<semio_ui_contract::BuiltNode>,
}

/// 🧰️ The pen, crop, stamp and help controls of `view`; `stamped` counts the pages that carry a stamp.
pub fn tool_rows(controller_id: &str, view: &ViewState, stamped: usize, locale: Locale) -> UiAssemblyResult<ToolRows> {""")
edit(TOOLS, """    let mut tools = vec![
        mode_toggle("pdf-view-draw", label("Draw freehand", "Freihand zeichnen"), controller_id, "draw-ink", drawing)?,
        mode_toggle("pdf-view-crop", label("Crop pages", "Seiten zuschneiden"), controller_id, "crop-tool", cropping)?,
        mode_toggle("pdf-view-two-pages\"""", """    let mut draw = vec![mode_toggle("pdf-view-draw", label("Draw freehand", "Freihand zeichnen"), controller_id, "draw-ink", drawing)?];
    let mut crop = vec![mode_toggle("pdf-view-crop", label("Crop pages", "Seiten zuschneiden"), controller_id, "crop-tool", cropping)?];
    let layout = vec![
        mode_toggle("pdf-view-two-pages\"""")
text = changed[TOOLS]
start, end = text.index("    if drawing {"), text.index("    let blank =")
middle = text[start:end]
ink, cut = middle[:middle.index("    if cropping {")], middle[middle.index("    if cropping {"):]
changed[TOOLS] = text[:start] + ink.replace("tools.push", "draw.push") + cut.replace("tools.push", "crop.push") + text[end:]
text = changed[TOOLS]
start, end = text.index("    let mut rows = vec![group(\"pdf-view-tools\""), text.index("//#endregion 🧰️ToolRows")
changed[TOOLS] = text[:start] + """    let mut shortcuts = None;
    if settings.help {
        let mut keys = Vec::new();
        for (index, (chord, action)) in VIEW_KEYBINDINGS.iter().enumerate() {
            let Some(position) = VIEW_ACTION_IDS.iter().position(|id| id == action) else { continue };
            let (en, de) = VIEW_ACTION_LABELS[position];
            keys.push(line(&format!("pdf-view-shortcut-{index}"), &format!("{chord}: {}", label(en, de)), false)?);
        }
        shortcuts = Some(group("pdf-view-shortcut-list", label("Keyboard shortcuts", "Tastenkürzel"), keys)?);
    }
    Ok(ToolRows { view: layout, draw, crop, stamps, shortcuts })
}
""" + text[end:]

edit(WINDOWS, """Split { axis: Axis::Vertical, size: Some(0.58), children: vec![stack(0.3, &[VIEW_CONTROLS_WINDOW_KIND_ID]), stack(0.7, &[main_window_kind_id])] }""", """Split { axis: Axis::Vertical, size: Some(0.58), children: vec![stack(0.2, &[VIEW_CONTROLS_WINDOW_KIND_ID]), stack(0.8, &[main_window_kind_id])] }""")
edit(WINDOWS, """vec![stack(0.24, &[VIEW_CONTROLS_WINDOW_KIND_ID]), stack(0.76, &[main_window_kind_id])]""", """vec![stack(0.18, &[VIEW_CONTROLS_WINDOW_KIND_ID]), stack(0.82, &[main_window_kind_id])]""")

for old, new in [("stack(0.2, &[THUMBNAILS_WINDOW_KIND_ID", "stack(0.16, &[THUMBNAILS_WINDOW_KIND_ID"), ("stack(0.22, &[INSPECTOR_WINDOW_KIND_ID", "stack(0.26, &[INSPECTOR_WINDOW_KIND_ID")]:
    edit(WINDOWS, old, new)
PAGE_WINDOW = f"{PAGE}/🔭️view/🪟️page-window/🦀️.rs"
edit(PAGE_WINDOW, '''"wheelPans": true, "cameraRevision": view.revision, "menuArgs": menu_args, "viewReport"''', '''"wheelPans": true, "touchDragPans": view.placement.is_empty(), "cameraRevision": view.revision, "menuArgs": menu_args, "viewReport"''')
FIXTURE = f"{PAGE}/🧪️tests/🔬️unit/🧪️view-controls.json"
edit(FIXTURE, '"wrapped": ["pdf-view-pages", "pdf-view-zoom", "pdf-view-search", "pdf-view-insert", "pdf-view-tools", "pdf-view-stamps"]', '"wrapped": ["pdf-view-pages", "pdf-view-zoom", "pdf-view-search", "pdf-view-insert-texts", "pdf-view-insert-shapes", "pdf-view-insert-fields", "pdf-view-insert-pages", "pdf-view-tools", "pdf-view-stamps"]')

patch = "".join("".join(difflib.unified_diff(pathlib.Path(path).read_text(encoding="utf8").splitlines(True), text.splitlines(True), f"a/{path}", f"b/{path}")) for path, text in changed.items())
pathlib.Path(__file__).with_name("view-controls-grouping.patch").write_text(patch, encoding="utf8")
print(len(patch.splitlines()), "lines")
