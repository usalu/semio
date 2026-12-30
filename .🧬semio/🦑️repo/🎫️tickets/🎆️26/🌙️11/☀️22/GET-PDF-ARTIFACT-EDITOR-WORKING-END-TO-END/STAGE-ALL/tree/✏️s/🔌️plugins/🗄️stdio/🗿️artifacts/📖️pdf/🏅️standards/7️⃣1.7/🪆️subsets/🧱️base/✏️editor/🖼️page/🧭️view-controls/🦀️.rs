//! 🧭️ PDF page view controls: the visible page, zoom and find controls over the ephemeral local view, in English and German.
//! [WAI-ARIA toolbar](https://www.w3.org/WAI/ARIA/apg/patterns/toolbar/)

use super::*;
use semio_ui_contract::{EdgeSpace, HasStackLayout, LayoutSpec, LeafLayout, ScrollAxes, ScrollLayout, Sizing, SpaceToken, UiListBuilder};

#[path = "🔤️text-rows/🦀️.rs"]
mod text_rows;
use self::text_rows::text_rows;

//#region 🧭️ViewControls
#[path = "🧰️tool-rows/🦀️.rs"]
mod tool_rows;
use self::tool_rows::tool_rows;

pub const VIEW_CONTROLS_WINDOW_KIND_ID: &str = "pdf.view";
pub const VIEW_CONTROLS_BODY_KEY: &str = "pdf.view";
/// ➕️ Every kind the insert row offers: the armed kinds, and a page that is added at once.
pub const PLACEMENT_KINDS: [&str; 15] = ["text", "rectangle", "ellipse", "line", "image", "note", "freeText", "stamp", "signature", "text-field", "checkbox-field", "radio-field", "list-field", "button-field", "page"];

/// 🪟 The controls window; it declares the view tools it dispatches.
pub fn view_controls_window_definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: VIEW_CONTROLS_WINDOW_KIND_ID.into(),
        label: LocalizedLabel::native("Tools", "Werkzeuge"),
        body_key: VIEW_CONTROLS_BODY_KEY.into(),
        surface_kind: SurfaceKind::BlockList,
        icon_id: "search".into(),
        options: WindowOptions::default(),
        actions: view_action_definitions().into_iter().filter(|action| action.id != CONTINUE_FIND).collect(),
        utilities: Vec::new(),
        interactions: Vec::new(),
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
    }
}

/// ⌨️ Binds [`VIEW_KEYBINDINGS`] through the framework keybinding roster of `builder`.
pub fn view_keybindings_with(builder: semio_plugin::app::EditorBuilder) -> semio_plugin::app::EditorBuilder {
    VIEW_KEYBINDINGS.iter().fold(builder, |builder, (keys, action)| builder.keybinding(*keys, *action))
}

/// 📍️ The insert action and arguments for placing `kind` at the canvas point; `None` outside every page or for a kind that is not armed.
pub fn placement_call(snapshot: &PdfSnapshot, sheet: &PageSheet, kind: &str, x: f64, y: f64) -> Option<(&'static str, semio_framework_value::DslValue)> {
    let index = sheet.page_at(x, y)?;
    let viewport = sheet.viewport(index)?;
    let (page, (across, up)) = (page_number(index), viewport.user_point(x, y));
    let (action, arguments) = match kind {
        "text" => ("insert-text", json!({ "page": page, "x": across, "y": up, "text": "Text", "height": 14.0 })),
        "rectangle" => ("insert-rectangle", json!({ "page": page, "x": across - 60.0, "y": up - 40.0, "width": 120.0, "height": 80.0 })),
        "ellipse" => ("insert-ellipse", json!({ "page": page, "x": across - 60.0, "y": up - 40.0, "width": 120.0, "height": 80.0 })),
        "line" => ("insert-line", json!({ "page": page, "x": across - 60.0, "y": up, "width": 120.0, "height": 0.0 })),
        "image" => ("insert-image", json!({ "page": page, "x": across, "y": up, "width": 0.0, "height": 0.0 })),
        "note" => ("create-annotation", json!({ "page": page, "object": "note", "x": across, "y": up - 20.0 })),
        "freeText" => ("create-annotation", json!({ "page": page, "object": "freeText", "x": across, "y": up - 28.0 })),
        "stamp" => ("create-annotation", json!({ "page": page, "object": "stamp", "x": across - 60.0, "y": up - 14.0 })),
        "text-field" => ("create-form-field", json!({ "page": page, "object": "text", "x": across, "y": up - 18.0 })),
        "checkbox-field" => ("create-form-field", json!({ "page": page, "object": "checkbox", "x": across - 7.0, "y": up - 7.0 })),
        "radio-field" => ("create-form-field", json!({ "page": page, "object": "radio", "x": across - 7.0, "y": up - 7.0 })),
        "list-field" => ("create-form-field", json!({ "page": page, "object": "list", "x": across, "y": up - 60.0 })),
        "button-field" => ("create-form-field", json!({ "page": page, "object": "button", "x": across - 45.0, "y": up - 11.0 })),
        _ => return None,
    };
    Some((action, semio_framework_value::DslValue::from(arguments)))
}

/// 📄️ The action and arguments that add a page of the current page's size right after it.
pub fn page_call(snapshot: &PdfSnapshot, current: usize) -> (&'static str, semio_framework_value::DslValue) {
    let index = current.min(snapshot.pages.len().saturating_sub(1));
    let (width, height) = snapshot.pages.get(index).map_or((595.0, 842.0), |page| ((page.media_box[2] - page.media_box[0]).abs(), (page.media_box[3] - page.media_box[1]).abs()));
    let slot = if snapshot.pages.is_empty() { 0 } else { index + 1 };
    ("insert-page", semio_framework_value::DslValue::from(json!({ "page": page_number(slot), "width": width, "height": height })))
}

/// 🗑️ The `delete` arguments for every selected object, highest position first so earlier deletions never shift a later target; page papers are not objects.
pub fn deletion_calls(selected: &[String]) -> Vec<semio_framework_value::DslValue> {
    let mut targets: Vec<(usize, &str, usize, &String)> = selected.iter().filter_map(|id| {
        let (_, local) = id.split_once(':')?;
        let kind = local.trim_end_matches(|symbol: char| symbol.is_ascii_digit());
        let position = local[kind.len()..].parse().ok()?;
        Some((object_page_index(id)?, kind, position, id))
    }).collect();
    targets.sort_unstable_by(|left, right| right.cmp(left));
    targets.dedup();
    targets.into_iter().map(|(page, _, _, id)| semio_framework_value::DslValue::from(json!({ "page": page_number(page), "object": id }))).collect()
}

/// 🔀️ The `arrange-objects` arguments for the selected objects of the first selected object's page.
pub fn arrange_call(selected: &[String], operation: &str) -> Option<semio_framework_value::DslValue> {
    let page = selected.iter().find_map(|id| id.contains(':').then(|| object_page_index(id)).flatten())?;
    let ids: Vec<&str> = selected.iter().filter(|id| id.contains(':') && object_page_index(id) == Some(page)).map(String::as_str).collect();
    Some(semio_framework_value::DslValue::from(json!({ "page": page_number(page), "object": ids.join(","), "text": operation })))
}

/// 🎯️ The Find target and exact committed source presented by this controls render.
pub enum FindEditing<'a> {
    Hidden,
    Unavailable,
    Committed { source: DocumentIndexSource<'a>, hit: Option<&'a SearchHit> },
}

/// 🔎️ Selects the first result before navigation, or the exact selected result after navigation.
pub fn select_find_hit<'a>(view: &ViewState, hits: &'a [SearchHit]) -> Option<&'a SearchHit> {
    hits.get(view.active.unwrap_or(0))
}

enum FindReplacement<'a> {
    Match(&'a SearchHit),
    All { locale: Locale, hidden: bool },
}

fn find_replacement_arguments(source: DocumentIndexSource<'_>, view: &ViewState, replacement: FindReplacement<'_>) -> UiAssemblyResult<UiValue> {
    let text = |value| UiText::try_from_str(value).map(UiValue::Text).ok_or_else(|| controls_error("pdf.view.text"));
    let mut revision = String::with_capacity(64);
    let hex = b"0123456789abcdef";
    for byte in source.revision {
        revision.push(char::from(hex[usize::from(byte >> 4)]));
        revision.push(char::from(hex[usize::from(byte & 15)]));
    }
    let mut arguments = UiMapBuilder::try_new().ok_or_else(|| controls_error("pdf.view.args"))?;
    let mut insert = |key: &str, value| arguments.try_insert(key.to_owned(), value).map_err(|_| controls_error("pdf.view.args"));
    insert("sourceInstance", UiValue::Number(f64::from(source.instance)))?;
    insert("sourceDocument", text(source.document)?)?;
    insert("sourceRevision", text(&revision)?)?;
    insert("text", text(&view.replacement)?)?;
    insert("extra", text(&view.query)?)?;
    insert("x", UiValue::Number(f64::from(u8::from(view.match_case))))?;
    match replacement {
        FindReplacement::Match(hit) => {
            insert("page", UiValue::Number(page_number(hit.page) as f64))?;
            insert("object", text(hit.object.as_ref())?)?;
            insert("y", UiValue::Number(hit.offset as f64))?;
        }
        FindReplacement::All { locale, hidden } => {
            let mut layers = UiListBuilder::try_new().ok_or_else(|| controls_error("pdf.view.args"))?;
            if !hidden {
                for layer in view.layers.lines() {
                    layers.push(text(layer)?).map_err(|_| controls_error("pdf.view.args"))?;
                }
            }
            insert("object", text(pick_label(locale, "en", "de"))?)?;
            insert("layers", UiValue::List(layers.finish()))?;
            insert("hidden", UiValue::Bool(hidden))?;
        }
    }
    Ok(UiValue::Map(arguments.finish()))
}

/// 📣️ The match count line: position among the hits, or the scan progress while pages remain.
pub fn match_status(search: Option<SearchProgress>, active: Option<usize>, locale: Locale) -> String {
    let Some(search) = search else { return String::new() };
    if search.hits == 0 && !search.complete() {
        if search.scanned == 0 {
            return pick(locale, "Searching…", "Suche läuft…").to_string();
        }
        return format!("{} {} {} {} {}", pick(locale, "Searching,", "Suche läuft,"), search.scanned,
            pick(locale, "of", "von"), search.total, pick(locale, "pages scanned", "Seiten durchsucht"));
    }
    let count = match (search.hits, active.filter(|at| *at < search.hits)) {
        (0, _) => pick(locale, "No matches", "Keine Treffer"),
        (hits, Some(at)) => format!("{} {} {hits}", at + 1, pick(locale, "of", "von")),
        (1, None) => pick(locale, "1 match", "1 Treffer"),
        (hits, None) => format!("{hits} {}", pick(locale, "matches", "Treffer")),
    };
    if search.complete() { return count; }
    format!("{count} – {} {} {} {}", pick(locale, "searching, page", "Suche läuft, Seite"), search.scanned, pick(locale, "of", "von"), search.total)
}

fn controls_error(code: &'static str) -> PluginAssemblyError {
    PluginAssemblyError::new(code, "pdf view controls admission failed")
}

fn button(id: &str, label: &'static str, controller_id: &str, action: &str, disabled: bool) -> UiAssemblyResult<semio_ui_contract::BuiltNode> {
    ui::button(ui::Label(UiText::clipped(label))).disabled(disabled).try_id(id).map_err(|_| controls_error("pdf.view.button-id"))?
        .try_on(ui::Trigger::Activate, inspector_action(controller_id, action)?).map_err(|_| controls_error("pdf.view.button-binding"))?
        .try_build().map_err(|_| controls_error("pdf.view.button"))
}

fn bound_button(id: &str, label: &'static str, controller_id: &str, action: &str, args: Option<UiValue>) -> UiAssemblyResult<semio_ui_contract::BuiltNode> {
    let button = ui::button(ui::Label(UiText::clipped(label))).disabled(args.is_none()).try_id(id).map_err(|_| controls_error("pdf.view.button-id"))?;
    let button = if let Some(args) = args {
        button.try_on_with(ui::Trigger::Activate, inspector_action(controller_id, action)?, args).map_err(|_| controls_error("pdf.view.button-binding"))?
    } else {
        button
    };
    button.try_build().map_err(|_| controls_error("pdf.view.button"))
}

#[allow(clippy::too_many_arguments)]
fn input(id: &str, label: &str, value: &str, commit: &str, trigger: ui::Trigger, controller_id: &str, action: &str, field: &str) -> UiAssemblyResult<semio_ui_contract::BuiltNode> {
    let text = |value: &str| UiText::try_from_str(value).ok_or_else(|| controls_error("pdf.view.text"));
    let mut arguments = UiMapBuilder::try_new().ok_or_else(|| controls_error("pdf.view.args"))?;
    arguments.try_insert("field".to_string(), UiValue::Text(text(field)?)).map_err(|_| controls_error("pdf.view.args"))?;
    ui::input(ui::InputKind::Text).value(text(value)?).commit(text(commit)?)
        .try_label(label).map_err(|_| controls_error("pdf.view.input-label"))?
        .try_id(id).map_err(|_| controls_error("pdf.view.input-id"))?
        .try_on_with(trigger, inspector_action(controller_id, action)?, UiValue::Map(arguments.finish())).map_err(|_| controls_error("pdf.view.input-binding"))?
        .try_build().map_err(|_| controls_error("pdf.view.input"))
}

/// 🏷️ `control` under its visible label.
fn labelled(id: &str, label: &str, control: semio_ui_contract::BuiltNode) -> UiAssemblyResult<semio_ui_contract::BuiltNode> {
    ui::field(ui::Label(UiText::clipped(label)))
        .try_id(format!("{id}-field")).map_err(|_| controls_error("pdf.view.field-id"))?
        .try_child(control).map_err(|_| controls_error("pdf.view.field-child"))?
        .try_build().map_err(|_| controls_error("pdf.view.field"))
}

/// 🔢️ `control` a few digits wide instead of as wide as its row.
fn digits(mut control: semio_ui_contract::BuiltNode) -> semio_ui_contract::BuiltNode {
    control.layout = LayoutSpec::Leaf(LeafLayout { width: Sizing::Fixed(SpaceToken::Xxl), height: Sizing::Hug });
    control
}

/// 📜️ The rows in one vertically scrolling viewport, so a short pane hides none; the bottom padding keeps the last row clear of the window's overlaid chips.
fn scrolled(rows: semio_ui_contract::BuiltNode) -> UiAssemblyResult<semio_ui_contract::BuiltNode> {
    let mut viewport = ui::column().try_id("pdf-view").map_err(|_| controls_error("pdf.view.root-id"))?.try_child(rows).map_err(|_| controls_error("pdf.view.row"))?.try_build().map_err(|_| controls_error("pdf.view.root"))?;
    viewport.layout = LayoutSpec::Scroll(ScrollLayout { axes: ScrollAxes::Vertical, padding: EdgeSpace::Each { top: SpaceToken::None, right: SpaceToken::None, bottom: SpaceToken::Xl, left: SpaceToken::None }, sizing: Sizing::Fill });
    Ok(viewport)
}

fn line(id: &str, value: &str, live: bool) -> UiAssemblyResult<semio_ui_contract::BuiltNode> {
    let builder = ui::text(ui::Label(UiText::clipped(value)));
    let builder = if live { builder.live(ui::Liveness::Polite) } else { builder };
    builder.try_id(id).map_err(|_| controls_error("pdf.view.line-id"))?.try_build().map_err(|_| controls_error("pdf.view.line"))
}

fn group(id: &str, label: &str, children: Vec<semio_ui_contract::BuiltNode>) -> UiAssemblyResult<semio_ui_contract::BuiltNode> {
    let mut row = ui::row().wrap(true).try_id(id).map_err(|_| controls_error("pdf.view.group-id"))?.try_label(label).map_err(|_| controls_error("pdf.view.group-label"))?;
    for child in children {
        row = row.try_child(child).map_err(|_| controls_error("pdf.view.group-child"))?;
    }
    row.try_build().map_err(|_| controls_error("pdf.view.group"))
}

/// 🗂️ One foldable family of tools; folded ones take a single line.
fn family(id: &str, label: &str, open: bool, rows: Vec<semio_ui_contract::BuiltNode>) -> UiAssemblyResult<semio_ui_contract::BuiltNode> {
    let mut section = ui::section(ui::Label(UiText::clipped(label))).default_open(open).try_id(id).map_err(|_| controls_error("pdf.view.family-id"))?;
    for row in rows {
        section = section.try_child(row).map_err(|_| controls_error("pdf.view.family-child"))?;
    }
    section.try_build().map_err(|_| controls_error("pdf.view.family"))
}

fn choice(id: &str, label: &'static str, controller_id: &str, kind: &str, armed: &str) -> UiAssemblyResult<semio_ui_contract::BuiltNode> {
    let value = if armed == kind { "" } else { kind };
    let mut arguments = UiMapBuilder::try_new().ok_or_else(|| controls_error("pdf.view.args"))?;
    arguments.try_insert("text".to_string(), UiValue::Text(UiText::try_from_str(value).ok_or_else(|| controls_error("pdf.view.text"))?)).map_err(|_| controls_error("pdf.view.args"))?;
    let action = inspector_action(controller_id, "set-placement")?;
    if kind == "page" {
        return ui::button(ui::Label(UiText::clipped(label))).try_id(id).map_err(|_| controls_error("pdf.view.button-id"))?
            .try_on_with(ui::Trigger::Activate, action, UiValue::Map(arguments.finish())).map_err(|_| controls_error("pdf.view.button-binding"))?
            .try_build().map_err(|_| controls_error("pdf.view.button"));
    }
    ui::toggle(armed == kind).text(ui::Label(UiText::clipped(label)))
        .try_id(id).map_err(|_| controls_error("pdf.view.toggle-id"))?
        .try_on_with(ui::Trigger::Change, action, UiValue::Map(arguments.finish())).map_err(|_| controls_error("pdf.view.toggle-binding"))?
        .try_build().map_err(|_| controls_error("pdf.view.toggle"))
}

/// 🎛️ The page, zoom, find and insert rows of `view` over a document of `pages` pages; `search` is the progress of the view's query and `placements` the kinds of [`PLACEMENT_KINDS`] the editor can insert.
#[allow(clippy::too_many_arguments)]
pub fn render_view_controls(controller_id: &str, view: &ViewState, pages: usize, zoom: f64, search: Option<SearchProgress>, placements: &[&str], locale: Locale) -> UiAssemblyResult<semio_ui_contract::BuiltNode> {
    render_view_controls_of(FindEditing::Unavailable, controller_id, view, pages, zoom, search, placements, 0, locale)
}

/// 🧭️ [`render_view_controls`], with replacement availability from `editing` and inserting only the `placements` the editor can carry out.
#[allow(clippy::too_many_arguments)]
pub fn render_view_controls_of(editing: FindEditing<'_>, controller_id: &str, view: &ViewState, pages: usize, zoom: f64, search: Option<SearchProgress>, placements: &[&str], stamped: usize, locale: Locale) -> UiAssemblyResult<semio_ui_contract::BuiltNode> {
    let label = |en: &'static str, de: &'static str| pick_label(locale, en, de);
    if pages == 0 {
        let mut available = vec![line("pdf-view-page-count", empty_label(locale), false)?];
        if placements.contains(&"page") {
            available.push(choice("pdf-view-insert-page", label("Insert page", "Seite einfügen"), controller_id, "page", "")?);
        }
        return view_rows(vec![family("pdf-view-family-view", label("View", "Ansicht"), true,
            vec![group("pdf-view-pages", label("Pages", "Seiten"), available)?])?]);
    }
    let current = view.page.min(pages - 1);
    let page_label = format!("{} (1–{pages})", label("Page number", "Seitenzahl"));
    let navigation = vec![
        button("pdf-view-previous", label("Previous page", "Vorherige Seite"), controller_id, "previous-page", current == 0)?,
        digits(input("pdf-view-page", &page_label, &page_number(current).to_string(), "blur", ui::Trigger::Commit, controller_id, "go-to-page", "page")?),
        line("pdf-view-page-count", &format!("{} {} {pages}", page_number(current), label("of", "von")), false)?,
        button("pdf-view-next", label("Next page", "Nächste Seite"), controller_id, "next-page", current + 1 >= pages)?,
    ];
    let level = match view.mode {
        ZoomMode::FitPage => label("Fit page", "Seite eingepasst").to_string(),
        ZoomMode::FitWidth => label("Fit width", "Breite eingepasst").to_string(),
        _ => format!("{:.0} %", zoom * 100.0),
    };
    let zooming = vec![
        button("pdf-view-zoom-out", label("Zoom out", "Verkleinern"), controller_id, "zoom-out", zoom <= ZOOM_MIN)?,
        line("pdf-view-zoom-level", &level, true)?,
        button("pdf-view-zoom-in", label("Zoom in", "Vergrößern"), controller_id, "zoom-in", zoom >= ZOOM_MAX)?,
        button("pdf-view-fit-page", label("Fit page", "Seite einpassen"), controller_id, "fit-page", false)?,
        button("pdf-view-fit-width", label("Fit width", "Breite einpassen"), controller_id, "fit-width", false)?,
        button("pdf-view-actual-size", label("Actual size", "Originalgröße"), controller_id, "actual-size", false)?,
    ];
    let none = search.is_none_or(|search| search.hits == 0);
    let match_case = ui::toggle(view.match_case).text(ui::Label(UiText::clipped(label("Match case", "Groß-/Kleinschreibung"))))
        .try_id("pdf-view-match-case").map_err(|_| controls_error("pdf.view.toggle-id"))?
        .try_on(ui::Trigger::Change, inspector_action(controller_id, "toggle-match-case")?).map_err(|_| controls_error("pdf.view.toggle-binding"))?
        .try_build().map_err(|_| controls_error("pdf.view.toggle"))?;
    let status = if search.is_none() && !view.query.is_empty() {
        label("Search results are paused during the preview.", "Die Suchergebnisse werden während der Vorschau angehalten.").to_owned()
    } else {
        match_status(search, view.active, locale)
    };
    let mut finding = vec![
        labelled("pdf-view-find", label("Find in document", "Im Dokument suchen"), input("pdf-view-find", label("Find in document", "Im Dokument suchen"), &view.query, "live", ui::Trigger::Change, controller_id, "set-query", "text")?)?,
        match_case,
        button("pdf-view-find-previous", label("Previous match", "Vorheriger Treffer"), controller_id, "previous-hit", none)?,
        button("pdf-view-find-next", label("Next match", "Nächster Treffer"), controller_id, "next-hit", none)?,
        line("pdf-view-matches", &status, true)?,
    ];
    let edits = !matches!(editing, FindEditing::Hidden);
    if edits {
        let (single, visible, all) = match editing {
            FindEditing::Committed { source, hit } if !view.query.is_empty() => (
                hit.map(|hit| find_replacement_arguments(source, view, FindReplacement::Match(hit))),
                (!none).then(|| find_replacement_arguments(source, view, FindReplacement::All { locale, hidden: false })),
                Some(find_replacement_arguments(source, view, FindReplacement::All { locale, hidden: true })),
            ),
            _ => (None, None, None),
        };
        let replacement_binding_refused = [&single, &visible, &all].into_iter().any(|args| args.as_ref().is_some_and(Result::is_err));
        let admitted = |args: Option<UiAssemblyResult<UiValue>>| args.and_then(Result::ok);
        finding.extend([
            labelled("pdf-view-replacement", label("Replace with", "Ersetzen durch"), input("pdf-view-replacement", label("Replace with", "Ersetzen durch"), &view.replacement, "live", ui::Trigger::Change, controller_id, "set-replacement", "text")?)?,
            bound_button("pdf-view-replace", label("Replace", "Ersetzen"), controller_id, "replace-match", admitted(single))?,
            bound_button("pdf-view-replace-all", label("Replace all", "Alle ersetzen"), controller_id, "replace-all", admitted(visible))?,
            bound_button("pdf-view-replace-all-hidden", label("Replace all, hidden layers too", "Alle ersetzen, auch ausgeblendete Ebenen"), controller_id, "replace-all", admitted(all))?,
        ]);
        if replacement_binding_refused {
            finding.push(line("pdf-view-replacement-status", label("The disabled Replace command could not carry its current input.", "Der deaktivierte Ersetzen-Befehl konnte seine aktuelle Eingabe nicht übernehmen."), true)?);
        }
    }
    let (mut writing, mut shaping, mut forms, mut paging) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for kind in PLACEMENT_KINDS.into_iter().filter(|kind| placements.contains(kind)) {
        let (id, name) = match kind {
            "text" => ("pdf-view-insert-text", label("Insert text", "Text einfügen")),
            "rectangle" => ("pdf-view-insert-rectangle", label("Insert rectangle", "Rechteck einfügen")),
            "ellipse" => ("pdf-view-insert-ellipse", label("Insert ellipse", "Ellipse einfügen")),
            "line" => ("pdf-view-insert-line", label("Insert line", "Linie einfügen")),
            "image" => ("pdf-view-insert-image", label("Insert image", "Bild einfügen")),
            "note" => ("pdf-view-insert-note", label("Insert note", "Notiz einfügen")),
            "freeText" => ("pdf-view-insert-free-text", label("Insert free text", "Freitext einfügen")),
            "stamp" => ("pdf-view-insert-stamp", label("Insert stamp", "Stempel einfügen")),
            "signature" => ("pdf-view-draw-signature", label("Draw signature", "Unterschrift zeichnen")),
            "text-field" => ("pdf-view-insert-text-field", label("Insert text field", "Textfeld einfügen")),
            "checkbox-field" => ("pdf-view-insert-checkbox", label("Insert checkbox", "Kontrollkästchen einfügen")),
            "radio-field" => ("pdf-view-insert-radio", label("Insert radio button", "Optionsfeld einfügen")),
            "list-field" => ("pdf-view-insert-list", label("Insert list box", "Listenfeld einfügen")),
            "button-field" => ("pdf-view-insert-button", label("Insert push button", "Schaltfläche einfügen")),
            _ => ("pdf-view-insert-page", label("Insert page", "Seite einfügen")),
        };
        let target = match kind {
            "text" | "note" | "freeText" | "stamp" => &mut writing,
            "rectangle" | "ellipse" | "line" | "image" | "signature" => &mut shaping,
            "page" => &mut paging,
            _ => &mut forms,
        };
        target.push(choice(id, name, controller_id, kind, &view.placement)?);
    }
    let hint = if view.placement.is_empty() || view.placement == TEXT_TOOL { "" } else if view.placement == "signature" { label("Draw your signature on a page; nearby strokes stay together. Escape ends drawing. This is not a digital signature.", "Die Unterschrift auf einer Seite zeichnen; nahe Striche bleiben zusammen. Escape beendet das Zeichnen. Dies ist keine digitale Signatur.") } else { label("Click on a page to place it. Drag to set its size. Escape cancels. The actions form takes exact values.", "Zum Platzieren auf eine Seite klicken. Ziehen legt die Größe fest. Escape bricht ab. Das Aktionsformular nimmt genaue Werte an.") };
    let tools = if edits && !placements.is_empty() { Some(tool_rows(controller_id, view, stamped, locale)?) } else { None };
    let armed = view.placement.as_str();
    let mut viewing = vec![group("pdf-view-pages", label("Pages", "Seiten"), navigation)?, group("pdf-view-zoom", label("Zoom", "Zoom"), zooming)?];
    let mut shortcuts = None;
    let (mut drawing, mut cropping, mut stamping) = (Vec::new(), Vec::new(), Vec::new());
    if let Some(tools) = tools {
        viewing.push(group("pdf-view-tools", label("Layout", "Anordnung"), tools.view)?);
        (drawing, cropping, stamping, shortcuts) = (tools.draw, tools.crop, tools.stamps, tools.shortcuts);
    }
    if edits {
        viewing.push(group("pdf-view-document", label("Document", "Dokument"), vec![button("pdf-view-print", label("Print", "Drucken"), controller_id, "print", false)?])?);
    }
    viewing.extend(shortcuts);
    let mut rows = vec![family("pdf-view-family-view", label("View", "Ansicht"), true, viewing)?, family("pdf-view-family-find", label("Find and replace", "Suchen und ersetzen"), true, vec![group("pdf-view-search", label("Search", "Suche"), finding)?])?];
    let selecting = text_rows(edits, !placements.is_empty(), controller_id, view, locale)?;
    let mut texts = Vec::new();
    if !writing.is_empty() {
        texts.push(group("pdf-view-insert-texts", label("Insert", "Einfügen"), writing)?);
    }
    texts.extend(selecting);
    if !texts.is_empty() {
        rows.push(family("pdf-view-family-text", label("Text and comments", "Text und Kommentare"), [TEXT_TOOL, "text", "note", "freeText", "stamp"].contains(&armed), texts)?);
    }
    shaping.extend(drawing);
    if !shaping.is_empty() {
        rows.push(family("pdf-view-family-shapes", label("Shapes, images and drawing", "Formen, Bilder und Zeichnen"), ["rectangle", "ellipse", "line", "image", "ink", "signature"].contains(&armed), vec![group("pdf-view-insert-shapes", label("Shapes", "Formen"), shaping)?])?);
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
        rows.push(family("pdf-view-family-pages", label("Pages, headers and crop", "Seiten, Kopfzeilen und Zuschnitt"), armed == "crop", pages_rows)?);
    }
    if !placements.is_empty() {
        rows.insert(if hint.is_empty() { rows.len() } else { 0 }, line("pdf-view-placement", hint, true)?);
    }
    view_rows(rows)
}

fn view_rows(rows: Vec<semio_ui_contract::BuiltNode>) -> UiAssemblyResult<semio_ui_contract::BuiltNode> {
    let mut column = ui::column().try_id("pdf-view-rows").map_err(|_| controls_error("pdf.view.root-id"))?;
    for row in rows {
        column = column.try_child(row).map_err(|_| controls_error("pdf.view.row"))?;
    }
    scrolled(column.try_build().map_err(|_| controls_error("pdf.view.root"))?)
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_commands_carry_the_rendered_text_and_source() {
        let _ui_arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
        let source = DocumentIndexSource { instance: 7, document: "alpha", revision: [0xab; 32] };
        let view = ViewState { query: "Needle".into(), replacement: String::new(), match_case: true, layers: "layerA".into(), ..Default::default() };
        let hit = SearchHit { page: 1, object: "p1:t0".into(), offset: 6 };
        let hit = serde_json::to_value(find_replacement_arguments(source, &view, FindReplacement::Match(&hit)).expect("match args")).expect("serialize match");
        assert_eq!(hit, json!({
            "sourceInstance": 7.0, "sourceDocument": "alpha", "sourceRevision": "ab".repeat(32),
            "page": 2.0, "object": "p1:t0", "y": 6.0, "x": 1.0, "extra": "Needle", "text": "",
        }));
        let layers = (0..72).map(|id| format!("group-{id:03}")).collect::<Vec<_>>();
        let view = ViewState { layers: layers.join("\n"), ..view };
        assert!(view.layers.len() > 512);
        for hidden in [false, true] {
            let all = serde_json::to_value(find_replacement_arguments(source, &view, FindReplacement::All { locale: Locale::De, hidden }).expect("bulk args")).expect("serialize bulk");
            assert_eq!(all, json!({
                "sourceInstance": 7.0, "sourceDocument": "alpha", "sourceRevision": "ab".repeat(32),
                "object": "de", "layers": if hidden { &[][..] } else { layers.as_slice() },
                "hidden": hidden, "x": 1.0, "extra": "Needle", "text": "",
            }));
        }
    }

    #[test]
    fn replace_uses_the_first_match_only_when_no_match_was_selected() {
        let hits = [SearchHit { page: 0, object: "p0:t0".into(), offset: 0 }];
        let view = ViewState { query: "Needle".into(), replacement: "Changed".into(), ..Default::default() };
        assert!(select_find_hit(&view, &hits).is_some());
        assert!(select_find_hit(&ViewState { active: Some(0), ..view.clone() }, &hits).is_some());
        assert!(select_find_hit(&ViewState { active: Some(1), ..view.clone() }, &hits).is_none());
        assert!(select_find_hit(&view, &[]).is_none());
    }
}
//#endregion 🧭️ViewControls
