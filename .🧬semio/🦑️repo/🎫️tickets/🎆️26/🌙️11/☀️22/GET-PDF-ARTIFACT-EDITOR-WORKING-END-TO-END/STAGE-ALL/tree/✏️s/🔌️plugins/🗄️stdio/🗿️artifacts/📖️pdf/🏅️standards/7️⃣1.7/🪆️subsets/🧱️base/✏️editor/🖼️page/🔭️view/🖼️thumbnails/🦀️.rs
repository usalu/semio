//! 🖼️ PDF page thumbnail strip: one row per page that shows its picture, selects the page, drags onto another row to reorder through the existing `move-page` action, offers the selected page's move earlier or later as child rows and acts on several selected pages at once.
//! [PDF page tree](https://www.iso.org/standard/51502.html)

use super::*;
use semio_plugin::plugin_app_close_prelude as ui;
use semio_plugin::{tree_window_indexed_section, ActionId, Buildable, HasBase, HasChildren, PluginAssemblyError, SurfaceKind, TreeWindows, UiAssemblyResult, UiMapBuilder, UiText, UiValue, WindowKindDefinition, WindowOptions};
use semio_ui_locale::{Locale, LocalizedLabel};
use semio_s_artifact_stdio_pdf_snapshot_2::standards::v1_7::subsets::base::schema::snapshot::{PdfPageLabelStyle, PdfPageLabels};

//#region 🖼️Thumbnails
pub const THUMBNAILS_WINDOW_KIND_ID: &str = "pdf.thumbnails";
pub const THUMBNAILS_BODY_KEY: &str = "pdf.thumbnails";
pub const THUMBNAIL_EDGE: f64 = 96.0;
/// 🖐️ The drag payload key; the framework merges a drop's payload into the drop action's arguments, so a dragged page arrives as the `page` argument of `move-page`.
pub const THUMBNAIL_DRAG_KEY: &str = "page";

/// 🪟 The thumbnail strip window.
pub fn thumbnails_window_definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: THUMBNAILS_WINDOW_KIND_ID.into(),
        label: LocalizedLabel::native("Pages", "Seiten"),
        body_key: THUMBNAILS_BODY_KEY.into(),
        surface_kind: SurfaceKind::BlockList,
        icon_id: "layout-grid".into(),
        options: WindowOptions::default(),
        actions: view_action_definitions_of(&["go-to-page"]),
        utilities: Vec::new(),
        interactions: Vec::new(),
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
    }
}

/// 🖼️ One strip entry: the page and its scaled frame (the longest side is `edge`).
#[derive(Clone, Debug, PartialEq)]
pub struct Thumbnail {
    pub page: usize,
    pub width: f64,
    pub height: f64,
    pub target: String,
}

pub fn thumbnails(snapshot: &PdfSnapshot, edge: f64) -> Vec<Thumbnail> {
    thumbnail_range(snapshot, edge, 0..snapshot.pages.len())
}

/// 🖼️ Scales only the requested pages, independently of their stacked positions.
pub fn thumbnail_range(snapshot: &PdfSnapshot, edge: f64, range: std::ops::Range<usize>) -> Vec<Thumbnail> {
    let start = range.start.min(snapshot.pages.len());
    let end = range.end.min(snapshot.pages.len()).max(start);
    snapshot.pages[start..end].iter().enumerate().map(|(offset, source)| {
        let page = start + offset;
        let viewport = PageViewport::new(source.media_box, source.crop_box, source.rotate, source.user_unit, 0.0);
        let [_, _, width, height] = viewport.clip_rect();
        let scale = edge / width.max(height).max(1.0);
        Thumbnail { page, width: (width * scale).round().max(1.0), height: (height * scale).round().max(1.0), target: format!("p{page}:paper") }
    }).collect()
}

/// 🔀 The `move-page` arguments (page, destination index) that drop page `from` at slot `to`, or none when nothing changes.
pub fn reorder_args(count: usize, from: usize, to: usize) -> Option<(usize, usize)> {
    (from < count && to < count && from != to).then_some((from, to))
}

fn label(locale: Locale, en: &str, de: &str) -> String {
    match locale {
        Locale::De => de.to_string(),
        Locale::En => en.to_string(),
    }
}

/// 🔀 The accessible name of a move row; it names the page so the row is unambiguous when read on its own.
pub fn move_label(locale: Locale, page: usize, later: bool) -> String {
    let number = page_number(page);
    match (locale, later) {
        (Locale::En, false) => format!("Move page {number} earlier"),
        (Locale::En, true) => format!("Move page {number} later"),
        (Locale::De, false) => format!("Seite {number} nach vorne verschieben"),
        (Locale::De, true) => format!("Seite {number} nach hinten verschieben"),
    }
}

fn error(code: &'static str) -> PluginAssemblyError {
    PluginAssemblyError::new(code, "pdf thumbnail strip admission failed")
}

fn thumbnail_label_suffix(style: Option<&PdfPageLabelStyle>, number: u64) -> String {
    use PdfPageLabelStyle::*;
    let maximum = semio_ui_contract::UI_TEXT_MAX_BYTES as u64 + 1;
    match style {
        None => String::new(),
        Some(Decimal) => number.to_string(),
        Some(LettersUpper | LettersLower) => {
            let first = if matches!(style, Some(LettersUpper)) { b'A' } else { b'a' };
            let index = number - 1;
            char::from(first + (index % 26) as u8).to_string().repeat((index / 26 + 1).min(maximum) as usize)
        }
        Some(RomanUpper | RomanLower) => {
            let mut numeral = "M".repeat((number / 1000).min(maximum) as usize);
            let mut remaining = number % 1000;
            for (value, digit) in [(900, "CM"), (500, "D"), (400, "CD"), (100, "C"), (90, "XC"), (50, "L"),
                (40, "XL"), (10, "X"), (9, "IX"), (5, "V"), (4, "IV"), (1, "I")]
            {
                for _ in 0..remaining / value { numeral.push_str(digit); }
                remaining %= value;
            }
            if matches!(style, Some(RomanLower)) { numeral.make_ascii_lowercase(); }
            numeral
        }
    }
}

/// 🏷️ Adds the document's logical label to the existing physical page caption.
fn thumbnail_caption(labels: &PdfPageLabels<'_>, page: usize, locale: Locale, physical: &str, tail: &str) -> UiText {
    let Some(range) = labels.at(page) else {
        return UiText::clipped_parts(&[physical, tail]);
    };
    let number = PdfPageLabels::number(range, page);
    let prefix = range.prefix.as_deref().unwrap_or("");
    let suffix = thumbnail_label_suffix(range.style.as_ref(), number);
    if prefix.is_empty() && (suffix.is_empty() || suffix == page_number(page).to_string()) {
        return UiText::clipped_parts(&[physical, tail]);
    }
    let heading = label(locale, "Page label", "Seitenbezeichnung");
    UiText::clipped_parts(&[physical, " · ", &heading, " ", prefix, &suffix, tail])
}

fn numbers(entries: &[(&str, f64)]) -> UiAssemblyResult<UiValue> {
    let mut map = UiMapBuilder::try_new().ok_or_else(|| error("pdf.thumbnails.args"))?;
    for (key, value) in entries {
        map.try_insert((*key).to_owned(), UiValue::Number(*value)).map_err(|_| error("pdf.thumbnails.args"))?;
    }
    Ok(UiValue::Map(map.finish()))
}

/// 🧮️ Optional pictures share one quarter of the surface credit, leaving room for page rows and controls.
const STRIP_PICTURE_CREDIT: usize = semio_ui_contract::UI_RESIDENT_SURFACE_BYTES / 4;

fn strip_picture(windows: &TreeWindows<'_>, row_id: &str, page: usize, picture: &mut dyn FnMut(usize) -> Option<std::rc::Rc<str>>) -> UiAssemblyResult<Option<semio_ui_contract::BuiltNode>> {
    if !windows.can_retain_image() { return Ok(None); }
    let Some(source) = picture(page) else { return Ok(None); };
    windows.retained_image(&format!("{row_id}-picture"), &source, None)
}

/// 🖼️ The strip body: one tree section of page rows. Activating a row navigates to its page; the editor's page-navigation command also selects the corresponding paper. `object_domain` identifies the selection used for batch page actions. Rows activate through their [`semio_plugin::activation_target`], never a record `Activate` binding, which the retained UI contract refuses (`invalidRowTarget`).
pub fn render_thumbnail_strip(snapshot: &PdfSnapshot, windows: &TreeWindows<'_>, controller_id: &str, object_domain: &str, locale: Locale) -> UiAssemblyResult<semio_ui_contract::BuiltNode> {
    render_thumbnail_strip_marked(snapshot, windows, controller_id, object_domain, locale, &[], &mut |_| None, &|_| Vec::new())
}

/// 👥️ [`render_thumbnail_strip`] with the captions of the collaborators on each page appended to its row text, so the row says who is there in words and not only in colour. `picture` is asked only for the pages the window builds, and rows without a funded picture retain their navigation controls; `selected` holds the selected object ids.
#[allow(clippy::too_many_arguments)]
pub fn render_thumbnail_strip_marked(snapshot: &PdfSnapshot, windows: &TreeWindows<'_>, controller_id: &str, object_domain: &str, locale: Locale, selected: &[String], picture: &mut dyn FnMut(usize) -> Option<std::rc::Rc<str>>, peers: &dyn Fn(usize) -> Vec<String>) -> UiAssemblyResult<semio_ui_contract::BuiltNode> {
    let action = |name: &str| ActionId::try_v1(controller_id, name).ok_or_else(|| error("pdf.thumbnails.action"));
    let count = snapshot.pages.len();
    let held: std::collections::HashSet<&str> = selected.iter().map(String::as_str).collect();
    let chosen = selected_pages(selected, count);
    let page_labels = PdfPageLabels::new(&snapshot.page_labels);
    let title = ui::Label(UiText::clipped(&label(locale, "Pages", "Seiten")));
    windows.limit_retained_body(STRIP_PICTURE_CREDIT);
    let section = if count == 0 {
        let empty = semio_ui_contract::tree_item(ui::Label(UiText::clipped(empty_label(locale)))).try_id("pdf-thumbnails-empty").map_err(|_| error("pdf.thumbnails.empty-id"))?.try_build().map_err(|_| error("pdf.thumbnails.empty"))?;
        semio_ui_contract::tree_section(title).try_id("pdf-thumbnails-pages").map_err(|_| error("pdf.thumbnails.section-id"))?.default_open(true).try_child(empty).map_err(|_| error("pdf.thumbnails.child"))?.try_build().map_err(|_| error("pdf.thumbnails.section"))?
    } else { tree_window_indexed_section(windows, "pdf-thumbnails-pages", title, true, count, |page| {
        let thumbnail = thumbnail_range(snapshot, THUMBNAIL_EDGE, page..page + 1).into_iter().next().ok_or_else(|| error("pdf.thumbnails.page"))?;
        let page_label = format!("{} {} / {count}", label(locale, "Page", "Seite"), page_number(page));
        let mut text = page_label.clone();
        let here = peers(page);
        if !here.is_empty() {
            text.push_str(&format!(" - {}: {}", label(locale, "here", "hier"), here.join(", ")));
        }
        let mut drag = semio_ui_contract::UiFixedMap::default();
        drag.try_push(UiText::clipped(THUMBNAIL_DRAG_KEY), UiText::clipped(&page_number(page).to_string())).map_err(|_| error("pdf.thumbnails.drag"))?;
        let row_id = format!("pdf-thumbnail-{page}");
        let caption = thumbnail_caption(&page_labels, page, locale, &page_label, &text[page_label.len()..]);
        let row = semio_ui_contract::tree_item(ui::Label(caption)).try_id(&row_id).map_err(|_| error("pdf.thumbnails.entry-id"))?
            .default_open(true).draggable(true).drag_data(drag)
            .target(semio_plugin::activation_target((action("go-to-page")?, Some(numbers(&[("page", page_number(page) as f64)])?)))?)
            .try_on_with(ui::Trigger::Drop, action("move-page")?, numbers(&[("x", page_number(page) as f64)])?).map_err(|_| error("pdf.thumbnails.drop"))?;
        let mut row = row;
        if !chosen.is_empty() {
            let state = if held.contains(thumbnail.target.as_str()) { label(locale, "Selected", "Ausgewählt") } else { label(locale, "Not selected", "Nicht ausgewählt") };
            let selected = format!("{page_label}: {state}");
            row = row.try_label(thumbnail_caption(&page_labels, page, locale, &selected, &text[page_label.len()..]).as_str()).map_err(|_| error("pdf.thumbnails.selection-label"))?;
        }
        if let Some(image) = strip_picture(windows, &row_id, page, picture)? {
            row = row.try_child(image).map_err(|_| error("pdf.thumbnails.picture"))?;
        }
        if held.contains(thumbnail.target.as_str()) {
            for (id, to) in [("earlier", page.checked_sub(1)), ("later", Some(page + 1).filter(|to| *to < count))] {
                let Some(to) = to else { continue };
                let item = semio_ui_contract::tree_item(ui::Label(UiText::clipped(&move_label(locale, page, to > page)))).try_id(format!("{row_id}-{id}")).map_err(|_| error("pdf.thumbnails.move-id"))?
                    .target(semio_plugin::activation_target((action("move-page")?, Some(numbers(&[("page", page_number(page) as f64), ("x", page_number(to) as f64)])?)))?)
                    .try_build().map_err(|_| error("pdf.thumbnails.move"))?;
                row = row.try_child(item).map_err(|_| error("pdf.thumbnails.move"))?;
            }
        }
        row.try_build().map_err(|_| error("pdf.thumbnails.entry"))
    })? };
    let mut tree = semio_ui_contract::tree().try_id("pdf-thumbnails").map_err(|_| error("pdf.thumbnails.root-id"))?.try_child(section).map_err(|_| error("pdf.thumbnails.section"))?;
    if !chosen.is_empty() {
        tree = tree.try_child(selection_actions(controller_id, &chosen, locale)?).map_err(|_| error("pdf.thumbnails.section"))?;
    }
    if count > 1 && !chosen.is_empty() {
        let title = ui::Label(UiText::clipped(&label(locale, "Select several pages", "Mehrere Seiten auswählen")));
        let picker = tree_window_indexed_section(windows, "pdf-thumbnails-select", title, false, count, |page| {
            let targets = json!([{ "granularity": "object", "id": format!("p{page}:paper") }]).to_string();
            let mut selection = UiMapBuilder::try_new().ok_or_else(|| error("pdf.thumbnails.selection"))?;
            for (key, value) in [("domainId", object_domain), ("targets", targets.as_str()), ("merge", "invertive"), ("method", "pick")] {
                selection.try_insert(key.to_owned(), UiValue::Text(UiText::clipped(value))).map_err(|_| error("pdf.thumbnails.selection"))?;
            }
            let held = chosen.binary_search(&page).is_ok();
            let name = if held { label(locale, "Deselect page", "Auswahl aufheben: Seite") } else { label(locale, "Also select page", "Zusätzlich auswählen: Seite") };
            semio_ui_contract::tree_item(ui::Label(UiText::clipped(&format!("{name} {}", page_number(page))))).try_id(format!("pdf-thumbnail-select-{page}")).map_err(|_| error("pdf.thumbnails.entry-id"))?
                .target(semio_plugin::activation_target((action(semio_plugin::INTERACTION_SELECT_ACTION_ID)?, Some(UiValue::Map(selection.finish()))))?)
                .try_build().map_err(|_| error("pdf.thumbnails.entry"))
        })?;
        tree = tree.try_child(picker).map_err(|_| error("pdf.thumbnails.section"))?;
    }
    tree.try_build().map_err(|_| error("pdf.thumbnails.root"))
}

/// 📖️ The strip of a read-only host: each row shows its page picture and goes to the page.
pub fn render_thumbnail_strip_reader(snapshot: &PdfSnapshot, windows: &TreeWindows<'_>, controller_id: &str, locale: Locale, picture: &mut dyn FnMut(usize) -> Option<std::rc::Rc<str>>) -> UiAssemblyResult<semio_ui_contract::BuiltNode> {
    let count = snapshot.pages.len();
    let page_labels = PdfPageLabels::new(&snapshot.page_labels);
    let title = ui::Label(UiText::clipped(&label(locale, "Pages", "Seiten")));
    windows.limit_retained_body(STRIP_PICTURE_CREDIT);
    let section = tree_window_indexed_section(windows, "pdf-thumbnails-pages", title, true, count, |page| {
        let action = ActionId::try_v1(controller_id, "go-to-page").ok_or_else(|| error("pdf.thumbnails.action"))?;
        let row_id = format!("pdf-thumbnail-{page}");
        let physical = format!("{} {} / {count}", label(locale, "Page", "Seite"), page_number(page));
        let caption = thumbnail_caption(&page_labels, page, locale, &physical, "");
        let mut row = semio_ui_contract::tree_item(ui::Label(caption)).try_id(&row_id).map_err(|_| error("pdf.thumbnails.entry-id"))?
            .default_open(true)
            .target(semio_plugin::activation_target((action, Some(numbers(&[("page", page_number(page) as f64)])?)))?);
        if let Some(image) = strip_picture(windows, &row_id, page, picture)? {
            row = row.try_child(image).map_err(|_| error("pdf.thumbnails.picture"))?;
        }
        row.try_build().map_err(|_| error("pdf.thumbnails.entry"))
    })?;
    semio_ui_contract::tree().try_id("pdf-thumbnails").map_err(|_| error("pdf.thumbnails.root-id"))?.try_child(section).map_err(|_| error("pdf.thumbnails.section"))?.try_build().map_err(|_| error("pdf.thumbnails.root"))
}

/// 🔢️ The zero-based pages whose paper the selection holds, in page order.
pub fn selected_pages(selected: &[String], count: usize) -> Vec<usize> {
    let mut pages: Vec<usize> = selected.iter().filter_map(|id| id.strip_prefix('p')?.strip_suffix(":paper")?.parse().ok()).filter(|page| *page < count).collect();
    pages.sort_unstable();
    pages.dedup();
    pages
}

/// 🔗️ Encodes sorted page indices in the batch actions' bounded page-range syntax.
fn thumbnail_page_ranges(chosen: &[usize]) -> Option<String> {
    use std::fmt::Write as _;
    if chosen.is_empty() { return None; }
    let mut ranges = String::new();
    for run in chosen.chunk_by(|first, second| first.checked_add(1) == Some(*second)) {
        if !ranges.is_empty() { ranges.push(','); }
        write!(ranges, "{}", page_number(run[0])).ok()?;
        if run.len() > 1 {
            write!(ranges, "-{}", page_number(run[run.len() - 1])).ok()?;
        }
        if ranges.len() > semio_ui_contract::UI_TEXT_MAX_BYTES { return None; }
    }
    Some(ranges)
}

fn selection_actions(controller_id: &str, chosen: &[usize], locale: Locale) -> UiAssemblyResult<semio_ui_contract::BuiltNode> {
    let title = format!("{} ({})", label(locale, "Selected pages", "Ausgewählte Seiten"), chosen.len());
    let mut section = semio_ui_contract::tree_section(ui::Label(UiText::clipped(&title))).try_id("pdf-thumbnails-selected").map_err(|_| error("pdf.thumbnails.section-id"))?.default_open(true);
    let Some(pages) = thumbnail_page_ranges(chosen) else {
        let message = label(locale, "Select fewer separate page ranges to use batch actions", "Weniger getrennte Seitenbereiche für Sammelaktionen auswählen");
        let row = semio_ui_contract::tree_item(ui::Label(UiText::clipped(&message))).try_id("pdf-thumbnails-selection-limit").map_err(|_| error("pdf.thumbnails.entry-id"))?
            .try_build().map_err(|_| error("pdf.thumbnails.entry"))?;
        return section.try_child(row).map_err(|_| error("pdf.thumbnails.child"))?.try_build().map_err(|_| error("pdf.thumbnails.section"));
    };
    for (op, en, de) in [("duplicate", "Duplicate", "Duplizieren"), ("left", "Rotate left", "Nach links drehen"), ("right", "Rotate right", "Nach rechts drehen"), ("up", "Move up", "Nach oben"), ("down", "Move down", "Nach unten"), ("extract", "Extract", "Extrahieren"), ("delete", "Delete", "Löschen")] {
        let mut arguments = UiMapBuilder::try_new().ok_or_else(|| error("pdf.thumbnails.args"))?;
        let (command, fields) = if op == "extract" { ("extract-pages", vec![("extra", pages.as_str())]) } else { ("edit-pages", vec![("extra", op), ("text", pages.as_str())]) };
        for (key, value) in fields {
            arguments.try_insert(key.to_owned(), UiValue::Text(UiText::try_from_str(value).ok_or_else(|| error("pdf.thumbnails.args"))?)).map_err(|_| error("pdf.thumbnails.args"))?;
        }
        let action = ActionId::try_v1(controller_id, command).ok_or_else(|| error("pdf.thumbnails.action"))?;
        let row = semio_ui_contract::tree_item(ui::Label(UiText::clipped(&label(locale, en, de)))).try_id(format!("pdf-thumbnails-{op}")).map_err(|_| error("pdf.thumbnails.entry-id"))?
            .target(semio_plugin::activation_target((action, Some(UiValue::Map(arguments.finish()))))?)
            .try_build().map_err(|_| error("pdf.thumbnails.entry"))?;
        section = section.try_child(row).map_err(|_| error("pdf.thumbnails.child"))?;
    }
    section.try_build().map_err(|_| error("pdf.thumbnails.section"))
}

/// 🫙 The row a document without pages shows, so the strip is never an empty tree the shell cannot tell from an unpublished surface.
pub fn empty_label(locale: Locale) -> &'static str {
    match locale {
        Locale::De => "Keine Seiten",
        Locale::En => "No pages",
    }
}
//#endregion 🖼️Thumbnails
