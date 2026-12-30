//! ♿️ PDF page editor text layer: the accessible, localized reading-order view of the page canvas.
//! The logical model carries no typed structure tree, so reading order is the content-stream order of the page objects;
//! the document language, the tagged-PDF flag and the title come from the catalog and info dictionary.
//! [PDF/UA](https://www.iso.org/standard/64599.html)

use super::*;

//#region ♿️TextLayer
pub const TEXT_LAYER_WINDOW_KIND_ID: &str = "pdf.text-layer";
pub const TEXT_LAYER_BODY_KEY: &str = "pdf.text-layer";

/// 🎯️ Refreshes the local object hover on the text layer.
pub fn object_hover_scope(verb: semio_plugin::InteractionVerb, domains: &[&str]) -> Option<semio_plugin::kernel::UiDirtyScope> {
    (verb == semio_plugin::InteractionVerb::Hover && domains == [OBJECT_DOMAIN]).then(|| semio_plugin::kernel::UiDirtyScope::Partial {
        window_bodies: vec![TEXT_LAYER_BODY_KEY.into()], panel_bodies: Vec::new(),
        utilities: false, tools: false, engagements: false, measures: false, labels: false,
    })
}

/// 🪟 Document facts and keyboard-selectable objects in page order.
pub fn text_layer_window_definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: TEXT_LAYER_WINDOW_KIND_ID.into(),
        label: LocalizedLabel::native("Text layer", "Textebene"),
        body_key: TEXT_LAYER_BODY_KEY.into(),
        surface_kind: SurfaceKind::BlockList,
        icon_id: "file-text".into(),
        options: WindowOptions::default(),
        actions: view_action_definitions_of(&["go-to-target"]),
        utilities: Vec::new(),
        interactions: Vec::new(),
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
    }
}

pub fn pick_label(locale: Locale, en: &'static str, de: &'static str) -> &'static str {
    match locale {
        Locale::De => de,
        Locale::En => en,
    }
}

pub fn pick(locale: Locale, en: &str, de: &str) -> String {
    match locale {
        Locale::De => de.to_string(),
        Locale::En => en.to_string(),
    }
}

/// 📝 One localized line per document fact, per object of the current page in reading order and per link to follow, bounded by the window body budget.
pub fn text_layer_lines(snapshot: &PdfSnapshot, locale: Locale, current: usize) -> Vec<(String, String)> {
    text_layer_rows(snapshot, locale, current, "", false).into_iter().map(|row| (row.id, row.label)).collect()
}

/// 📄️ One row of the text layer: a fact, a selectable `target`, or the control that follows the link `follow`.
struct TextRow {
    id: String,
    label: String,
    target: Option<String>,
    follow: Option<String>,
}

impl TextRow {
    fn new(id: impl Into<String>, label: String, target: Option<String>) -> Self {
        Self { id: id.into(), label, target, follow: None }
    }
}

fn text_layer_rows(snapshot: &PdfSnapshot, locale: Locale, current: usize, toggled: &str, announced: bool) -> Vec<TextRow> {
    let mut lines = Vec::new();
    let labels = pdf_editor_labels(locale);
    let title = snapshot.info.title.as_deref().filter(|title| !title.is_empty()).unwrap_or(labels.untitled.as_str());
    let title = UiText::clipped_parts(&[pick_label(locale, "Title", "Titel"), ": ", title]);
    lines.push(TextRow::new("title", title.as_str().to_owned(), None));
    let language = snapshot.language.as_deref().filter(|language| !language.is_empty()).unwrap_or(pick_label(locale, "not declared", "nicht angegeben"));
    let language = UiText::clipped_parts(&[pick_label(locale, "Language", "Sprache"), ": ", language]);
    lines.push(TextRow::new("language", language.as_str().to_owned(), None));
    let tagged = snapshot.mark_info.as_ref().is_some_and(|info| info.marked);
    lines.push(TextRow::new("tagged", format!("{}: {}", pick(locale, "Tagged PDF", "Getaggtes PDF"), if tagged { pick(locale, "yes", "ja") } else { pick(locale, "no", "nein") }), None));
    let index = current.min(snapshot.pages.len().saturating_sub(1));
    let Some(page) = snapshot.pages.get(index) else { return lines };
    lines.push(TextRow::new(format!("page-{index}"), format!("{} {} / {}", pick(locale, "Page", "Seite"), page_number(index), snapshot.pages.len()), Some(format!("p{index}:paper"))));
    let capacity = semio_ui_contract::TREE_WINDOW_BODY_NODE_BUDGET - 1 - usize::from(announced);
    let layers = Layers::new(snapshot, toggled);
    let concealed = layers.hidden_operators(&page.content);
    let found: Vec<_> = page_objects(snapshot, index, page, &mut FontMeasurements::new(snapshot)).into_iter().filter(|object| !layers.hides(snapshot, page, object, &concealed)).collect();
    let mut hidden = found.len();
    for object in found {
        let link = link_annotation(snapshot, &object.id).is_some() && follow_target(snapshot, &object.id).is_some();
        let required = 1 + usize::from(link) + usize::from(hidden > 1);
        if required > capacity.saturating_sub(lines.len()) { break; }
        let kind = match (object.kind, locale) {
            (ObjectKind::Text, Locale::En) => "Text",
            (ObjectKind::Text, Locale::De) => "Text",
            (ObjectKind::Vector, Locale::En) => "Vector graphic",
            (ObjectKind::Vector, Locale::De) => "Vektorgrafik",
            (ObjectKind::Image, Locale::En) => "Image",
            (ObjectKind::Image, Locale::De) => "Bild",
            (ObjectKind::Form, Locale::En) => "Form",
            (ObjectKind::Form, Locale::De) => "Formular",
            (ObjectKind::Shading, Locale::En) => "Shading",
            (ObjectKind::Shading, Locale::De) => "Verlauf",
            (ObjectKind::Annotation, Locale::En) => "Annotation",
            (ObjectKind::Annotation, Locale::De) => "Anmerkung",
        };
        let label = if let Some(widget) = form_widget(snapshot, &object.id) {
            UiText::clipped_parts(&[pick_label(locale, "Form field", "Formularfeld"), ": ", &widget.label]).as_str().to_owned()
        } else if object.text.is_empty() || !matches!(object.kind, ObjectKind::Text | ObjectKind::Annotation) {
            kind.to_owned()
        } else {
            UiText::clipped_parts(&[kind, ": ", &object.text]).as_str().to_owned()
        };
        let id = object.id.replace(':', "-");
        let follow = link.then(|| TextRow { id: format!("{id}-follow"), label: pick_label(locale, "Follow link", "Link folgen").to_string(), target: None, follow: Some(object.id.clone()) });
        lines.push(TextRow::new(id, label, Some(object.id)));
        lines.extend(follow);
        hidden -= 1;
    }
    if hidden > 0 {
        lines.push(TextRow::new("more", format!("{} {hidden} {}", pick(locale, "Not listed:", "Nicht aufgeführt:"), pick(locale, "more objects on this page", "weitere Objekte auf dieser Seite")), None));
    }
    lines
}

/// ♿️ The accessible text layer window body: document facts and the objects of the `current` page only, so a large document stays within the window node budget.
pub fn render_text_layer(snapshot: &PdfSnapshot, controller_id: &str, current: usize, hovered: Option<&str>, toggled: &str, locale: Locale) -> UiAssemblyResult<semio_ui_contract::BuiltNode> {
    render_text_layer_reporting(snapshot, controller_id, current, hovered, toggled, locale, None)
}

/// 🗣️ [`render_text_layer`] announcing the character selection `report` above the rows.
pub fn render_text_layer_reporting(snapshot: &PdfSnapshot, controller_id: &str, current: usize, hovered: Option<&str>, toggled: &str, locale: Locale, report: Option<String>) -> UiAssemblyResult<semio_ui_contract::BuiltNode> {
    let error = |code: &'static str| PluginAssemblyError::new(code, "pdf text layer admission failed");
    let mut column = ui::column().try_id("pdf-text-layer").map_err(|_| error("pdf.text-layer.root-id"))?;
    let announced = report.is_some();
    if let Some(report) = report {
        let node = ui::text(ui::Label(UiText::clipped(&report))).live(ui::Liveness::Polite).try_id("pdf-text-layer-selection").map_err(|_| error("pdf.text-layer.line-id"))?.try_build().map_err(|_| error("pdf.text-layer.line"))?;
        column = column.try_child(node).map_err(|_| error("pdf.text-layer.child"))?;
    }
    for TextRow { id, label: line, target, follow } in text_layer_rows(snapshot, locale, current, toggled, announced) {
        let label = ui::Label(UiText::clipped(&line));
        let row_id = format!("pdf-text-layer-{id}");
        let node = if let Some(link) = follow {
            let mut arguments = UiMapBuilder::try_new().ok_or_else(|| error("pdf.text-layer.follow"))?;
            arguments.try_insert("object".to_owned(), UiValue::Text(UiText::clipped(&link))).map_err(|_| error("pdf.text-layer.follow"))?;
            ui::button(label).try_id(row_id).map_err(|_| error("pdf.text-layer.line-id"))?
                .try_on_with(ui::Trigger::Activate, inspector_action(controller_id, "go-to-target")?, UiValue::Map(arguments.finish())).map_err(|_| error("pdf.text-layer.follow"))?
                .try_build()
        } else if let Some(target) = target {
            let highlighted = hovered == Some(target.as_str());
            let targets = json!([{ "granularity": "object", "id": target }]).to_string();
            let mut arguments = UiMapBuilder::try_new().ok_or_else(|| error("pdf.text-layer.selection"))?;
            for (key, value) in [("domainId", OBJECT_DOMAIN), ("targets", targets.as_str()), ("merge", "replace"), ("method", "pick")] {
                arguments.try_insert(key.to_owned(), UiValue::Text(UiText::clipped(value))).map_err(|_| error("pdf.text-layer.selection"))?;
            }
            let mut hover = UiMapBuilder::try_new().ok_or_else(|| error("pdf.text-layer.hover"))?;
            for (key, value) in [("domainId", OBJECT_DOMAIN), ("channel", "pointer"), ("targets", targets.as_str())] {
                hover.try_insert(key.to_owned(), UiValue::Text(UiText::clipped(value))).map_err(|_| error("pdf.text-layer.hover"))?;
            }
            ui::button(label).highlighted(highlighted).try_id(row_id).map_err(|_| error("pdf.text-layer.line-id"))?
                .try_on_with(ui::Trigger::Activate, inspector_action(controller_id, semio_plugin::INTERACTION_SELECT_ACTION_ID)?, UiValue::Map(arguments.finish()))
                .map_err(|_| error("pdf.text-layer.selection"))?
                .try_on_with(ui::Trigger::HoverPreview, inspector_action(controller_id, semio_plugin::INTERACTION_HOVER_ACTION_ID)?, UiValue::Map(hover.finish()))
                .map_err(|_| error("pdf.text-layer.hover"))?.try_build()
        } else {
            ui::text(label).try_id(row_id).map_err(|_| error("pdf.text-layer.line-id"))?.try_build()
        }.map_err(|_| error("pdf.text-layer.line"))?;
        column = column.try_child(node).map_err(|_| error("pdf.text-layer.child"))?;
    }
    column.try_build().map_err(|_| error("pdf.text-layer.root"))
}

/// 🎯️ The controller-scoped id of one inspector or window action.
pub fn inspector_action(controller_id: &str, name: &str) -> UiAssemblyResult<ActionId> {
    ActionId::try_v1(controller_id, name).ok_or_else(|| inspector_error("pdf.object.action"))
}

/// 🧯️ The assembly refusal of one window node.
pub fn inspector_error(code: &'static str) -> PluginAssemblyError {
    PluginAssemblyError::new(code, "pdf object inspector admission failed")
}

//#endregion ♿️TextLayer
