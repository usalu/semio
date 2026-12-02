//! 🖼️ PDF page thumbnail strip: one row per page that selects the page, drags onto another row to reorder through the existing `move-page` action, and offers move earlier or later as child rows.
//! [PDF page tree](https://www.iso.org/standard/51502.html)

use super::*;
use semio_plugin::plugin_app_close_prelude as ui;
use semio_plugin::{tree_window_indexed_item, tree_window_indexed_section, ActionId, Buildable, HasBase, HasChildren, PluginAssemblyError, SurfaceKind, TreeWindows, UiAssemblyResult, UiMapBuilder, UiText, UiValue, WindowKindDefinition, WindowOptions};
use semio_ui_locale::{Locale, LocalizedLabel};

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
        actions: Vec::new(),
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

fn numbers(entries: &[(&str, f64)]) -> UiAssemblyResult<UiValue> {
    let mut map = UiMapBuilder::try_new().ok_or_else(|| error("pdf.thumbnails.args"))?;
    for (key, value) in entries {
        map.try_insert((*key).to_owned(), UiValue::Number(*value)).map_err(|_| error("pdf.thumbnails.args"))?;
    }
    Ok(UiValue::Map(map.finish()))
}

/// 🖼️ The strip body: one tree section of page rows, because a tree renders only its sections. `object_domain` is the page editor's object selection domain; activating a row selects that page in it. Rows activate through their [`semio_plugin::activation_target`], never a record `Activate` binding, which the retained UI contract refuses (`invalidRowTarget`).
pub fn render_thumbnail_strip(snapshot: &PdfSnapshot, windows: &TreeWindows<'_>, controller_id: &str, object_domain: &str, locale: Locale) -> UiAssemblyResult<semio_ui_contract::BuiltNode> {
    render_thumbnail_strip_marked(snapshot, windows, controller_id, object_domain, locale, &|_| Vec::new())
}

/// 👥️ [`render_thumbnail_strip`] with the captions of the collaborators on each page appended to its row text, so the row says who is there in words and not only in colour.
pub fn render_thumbnail_strip_marked(snapshot: &PdfSnapshot, windows: &TreeWindows<'_>, controller_id: &str, object_domain: &str, locale: Locale, peers: &dyn Fn(usize) -> Vec<String>) -> UiAssemblyResult<semio_ui_contract::BuiltNode> {
    let action = |name: &str| ActionId::try_v1(controller_id, name).ok_or_else(|| error("pdf.thumbnails.action"));
    let count = snapshot.pages.len();
    let title = ui::Label(UiText::clipped(&label(locale, "Pages", "Seiten")));
    let section = if count == 0 {
        let empty = semio_ui_contract::tree_item(ui::Label(UiText::clipped(empty_label(locale)))).try_id("pdf-thumbnails-empty").map_err(|_| error("pdf.thumbnails.empty-id"))?.try_build().map_err(|_| error("pdf.thumbnails.empty"))?;
        semio_ui_contract::tree_section(title).try_id("pdf-thumbnails-pages").map_err(|_| error("pdf.thumbnails.section-id"))?.default_open(true).try_child(empty).map_err(|_| error("pdf.thumbnails.child"))?.try_build().map_err(|_| error("pdf.thumbnails.section"))?
    } else { tree_window_indexed_section(windows, "pdf-thumbnails-pages", title, true, count, |page| {
        let thumbnail = thumbnail_range(snapshot, THUMBNAIL_EDGE, page..page + 1).into_iter().next().ok_or_else(|| error("pdf.thumbnails.page"))?;
        let mut text = format!("{} {} / {count} ({}x{})", label(locale, "Page", "Seite"), page_number(page), thumbnail.width, thumbnail.height);
        let here = peers(page);
        if !here.is_empty() {
            text.push_str(&format!(" - {}: {}", label(locale, "here", "hier"), here.join(", ")));
        }
        let targets = json!([{ "granularity": "object", "id": thumbnail.target }]).to_string();
        let mut selection = UiMapBuilder::try_new().ok_or_else(|| error("pdf.thumbnails.selection"))?;
        for (key, value) in [("domainId", object_domain), ("targets", targets.as_str()), ("merge", "replace"), ("method", "pick")] {
            selection.try_insert(key.to_owned(), UiValue::Text(UiText::clipped(value))).map_err(|_| error("pdf.thumbnails.selection"))?;
        }
        let mut drag = semio_ui_contract::UiFixedMap::default();
        drag.try_push(UiText::clipped(THUMBNAIL_DRAG_KEY), UiText::clipped(&page_number(page).to_string())).map_err(|_| error("pdf.thumbnails.drag"))?;
        let row_id = format!("pdf-thumbnail-{page}");
        let row = semio_ui_contract::tree_item(ui::Label(UiText::clipped(&text))).try_id(&row_id).map_err(|_| error("pdf.thumbnails.entry-id"))?
            .default_open(false).draggable(true).drag_data(drag)
            .target(semio_plugin::activation_target((action(semio_plugin::INTERACTION_SELECT_ACTION_ID)?, Some(UiValue::Map(selection.finish()))))?)
            .try_on_with(ui::Trigger::Drop, action("move-page")?, numbers(&[("x", page_number(page) as f64)])?).map_err(|_| error("pdf.thumbnails.drop"))?;
        let earlier = page > 0;
        let later = page + 1 < count;
        tree_window_indexed_item(windows, row, &row_id, false, usize::from(earlier) + usize::from(later), |index| {
            let later = !earlier || index > 0;
            let id = if later { "later" } else { "earlier" };
            let (from, to) = (page, if later { page + 1 } else { page - 1 });
            let text = move_label(locale, page, later);
            let item = semio_ui_contract::tree_item(ui::Label(UiText::clipped(&text))).try_id(format!("pdf-thumbnail-{page}-{id}")).map_err(|_| error("pdf.thumbnails.move-id"))?
                .target(semio_plugin::activation_target((action("move-page")?, Some(numbers(&[("page", page_number(from) as f64), ("x", page_number(to) as f64)])?)))?)
                .try_build().map_err(|_| error("pdf.thumbnails.move"))?;
            Ok(item)
        })
    })? };
    semio_ui_contract::tree().try_id("pdf-thumbnails").map_err(|_| error("pdf.thumbnails.root-id"))?.try_child(section).map_err(|_| error("pdf.thumbnails.section"))?.try_build().map_err(|_| error("pdf.thumbnails.root"))
}

/// 🫙 The row a document without pages shows, so the strip is never an empty tree the shell cannot tell from an unpublished surface.
pub fn empty_label(locale: Locale) -> &'static str {
    match locale {
        Locale::De => "Keine Seiten",
        Locale::En => "No pages",
    }
}
//#endregion 🖼️Thumbnails
