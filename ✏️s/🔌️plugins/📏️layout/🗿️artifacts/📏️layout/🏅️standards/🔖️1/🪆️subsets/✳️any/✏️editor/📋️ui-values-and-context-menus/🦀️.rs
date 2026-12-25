//! 📋️ UI values and context menus of the layout play app: the boolean, number and list UI value builders, the layout element ids, the preflight issue lookup, the frame kinds, the authoring surface and the context menu items with their internal action. See [`super`].

use super::*;

//#region 🔖️Constants
/// 🔘️ Admits one boolean UI action value.
pub fn ui_value_bool(value: bool) -> semio_plugin::UiValue {
    semio_plugin::UiValue::Bool(value)
}

/// 🔢️ Admits one numeric UI action value.
pub fn ui_value_number(value: impl Into<f64>) -> semio_plugin::UiValue {
    semio_plugin::UiValue::Number(value.into())
}

/// 📚️ Admits one fixed UI list action value without dynamic staging.
pub fn ui_value_list(values: impl IntoIterator<Item = semio_plugin::UiValue>) -> semio_plugin::UiAssemblyResult<semio_plugin::UiValue> {
    let mut builder = semio_plugin::UiListBuilder::try_new().ok_or_else(|| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "fixed UI list admission failed"))?;
    for value in values {
        builder.push(value).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "fixed UI list item admission failed"))?;
    }
    Ok(semio_plugin::UiValue::List(builder.finish()))
}

//#region 🔖️ContextMenu
fn layout_element_ids(surface: Option<&ContextMenuSurfaceTarget>, fallback: &[String]) -> Vec<String> {
    let groups = surface.map_or(&[][..], |target| target.selection.as_slice());
    let mut ids: Vec<String> = groups.iter().filter(|group| group.domain == LAYOUT_GRANULARITY_ELEMENT).flat_map(|group| group.ids.iter().cloned()).collect();
    if ids.is_empty() {
        ids = fallback.to_vec();
    }
    ids
}

fn layout_preflight_issue_for_row(doc: &LayoutSnapshot, labels: &LayoutLabels, row_id: &str) -> Option<PreflightIssue> {
    preflight_rows(run_layout_preflight(doc, labels)).into_iter().find(|(key, _)| key == row_id).map(|(_, issue)| issue)
}

/// 🏷️ The `addFrame` kind that repeats the selected frame.
fn layout_frame_kind(doc: &LayoutSnapshot, frame_id: &str) -> Option<String> {
    doc.pages.iter().flat_map(|page| page.frames.iter()).find(|frame| frame.id() == frame_id).and_then(|frame| match frame {
        Frame::Card { card_kind, .. } => cards::entry(card_kind).map(cards::catalogue_id),
        _ => Some(frame.kind_str().to_string()),
    })
}

fn layout_link_referencing_frame_ids(doc: &LayoutSnapshot, link_id: &str) -> Vec<String> {
    doc.pages
        .iter()
        .flat_map(|page| page.frames.iter())
        .filter(|frame| frame.link_id() == Some(link_id))
        .map(|frame| frame.id().to_string())
        .collect()
}

fn layout_context_menu_item(id: &str, label: &str, icon: &str, action: &str, args: Option<DslValue>, destructive: bool, disabled: bool) -> ContextMenuItemSpec {
    ContextMenuItemSpec {
        id: id.into(),
        label: Some(label.into()),
        icon: Some(icon.into()),
        action: Some(action.into()),
        args,
        destructive: destructive.then_some(true),
        disabled: disabled.then_some(true),
        ..Default::default()
    }
}

pub(super) fn layout_page_target_window(view: &semio_plugin::ViewModel) -> Option<&str> {
    let windows = || view.window_instances.iter().filter(|window| matches!(window.window_kind_id.as_str(), LAYOUT_PLAY_WINDOW_BLUEPRINT | preview::LAYOUT_PLAY_WINDOW_PREVIEW));
    windows().find(|window| Some(window.id.as_str()) == view.focused_window_id.as_deref())
        .or_else(|| windows().find(|window| Some(window.id.as_str()) == view.window_id.as_deref()))
        .or_else(|| windows().find(|window| window.window_kind_id == LAYOUT_PLAY_WINDOW_BLUEPRINT))
        .or_else(|| windows().next())
        .map(|window| window.id.as_str())
}

/// 🆕️ One `addFrame` row for a built-in tool (`rect`, `text`) or a card's catalogue id.
fn layout_add_frame_items<'a>(menu: semio_plugin::Menu<'a>, labels: &'a LayoutLabels, page_id: &str, kind: &str) -> semio_plugin::Menu<'a> {
    let (id, label, icon) = match cards::from_catalogue_id(kind) {
        Some(card) => (format!("add-{kind}"), card_text(card.descriptor.label, labels), card.descriptor.icon),
        None => (format!("add-{kind}-frame"), frame_word(kind, labels), if kind == "text" { "type" } else { "square" }),
    };
    menu.item(layout_context_menu_item(&id, label, icon, "addFrame", Some(semio_framework::dsl_value!({ "kind": kind.to_string(), "pageId": page_id })), false, false))
}

/// 🗂️ Every kind the create group offers, in catalogue order.
fn layout_create_items<'a>(menu: semio_plugin::Menu<'a>, labels: &'a LayoutLabels, page_id: &str) -> semio_plugin::Menu<'a> {
    cards::entries().iter().fold(layout_add_frame_items(layout_add_frame_items(menu, labels, page_id, "rect"), labels, page_id, "text"), |menu, card| layout_add_frame_items(menu, labels, page_id, &cards::catalogue_id(card)))
}

/// 🧺️ Duplicate, the arrange submenu and the lock and visibility rows of a selection.
fn layout_arrange_items<'a>(menu: semio_plugin::Menu<'a>, is_de: bool) -> semio_plugin::Menu<'a> {
    fn pick<'s>(is_de: bool, en: &'s str, de: &'s str) -> &'s str {
        if is_de { de } else { en }
    }
    let row = move |menu: semio_plugin::Menu<'a>, value: &str, label: &str, icon: &str, action: &str, key: &str| menu.item(layout_context_menu_item(&format!("{action}-{value}"), label, icon, action, Some(DslValue::object([(key.to_string(), DslValue::String(value.to_string()))])), false, false));
    let menu = menu.item(layout_context_menu_item("duplicate-selection", pick(is_de, "Duplicate", "Duplizieren"), "copy", "duplicateSelection", None, false, false));
    let menu = [("group-selection", "Group", "Gruppieren", "layers", "groupSelection"), ("ungroup-selection", "Ungroup", "Gruppierung aufheben", "layers", "ungroupSelection"), ("leave-group", "Leave Group", "Gruppe verlassen", "layers", "leaveGroup")]
        .into_iter()
        .fold(menu, |menu, (id, en, de, icon, action)| menu.item(layout_context_menu_item(id, pick(is_de, en, de), icon, action, None, false, false)));
    let menu = menu.submenu("arrange-selection", pick(is_de, "Arrange", "Anordnen"), "layers", |menu| {
        let menu = order_selection::ORDERS.iter().fold(menu, |menu, (value, en, de, _)| row(menu, value, pick(is_de, en, de), "layers", "orderSelection", "to")).separator();
        let menu = align_selection::EDGES.iter().fold(menu, |menu, (value, en, de)| row(menu, value, pick(is_de, en, de), "align-left", "alignSelection", "edge")).separator();
        align_selection::AXES.iter().fold(menu, |menu, (value, en, de)| row(menu, value, pick(is_de, en, de), "columns", "distributeSelection", "axis"))
    });
    flag_selection::FLAGS.iter().fold(menu, |menu, (value, en, de, icon)| row(menu, value, pick(is_de, en, de), icon, "flagSelection", "flag"))
}

/// 🖱️ On-demand layout context menu — canvas, document tree, and preflight surfaces each carry
/// different hit/selection shapes; `organize_context_menu` runs automatically at the host funnel.
pub(super) fn layout_context_menu_items(
    registry: &AppActionRegistry,
    doc: &LayoutSnapshot,
    labels: &LayoutLabels,
    view_state: &semio_plugin::ViewModel,
    active_page_id: &str,
    surface: Option<&ContextMenuSurfaceTarget>,
    fallback_selected: &[String],
) -> Vec<ContextMenuItemSpec> {
    use semio_plugin::{selection_count_phrase, Menu, SelectionKind};
    let is_de = view_state.locale == semio_ui_locale::Locale::De;

    let hits = surface.map_or(&[][..], |target| target.hits.as_slice());
    let preview_canvas = surface.is_some_and(|target| target.surface_id == LAYOUT_PLAY_SURFACE_PREVIEW)
        || (surface.is_none_or(|target| target.kind == "canvas2d")
            && view_state.active_window_kind_id.as_deref() == Some(preview::LAYOUT_PLAY_WINDOW_PREVIEW));
    if preview_canvas {
        return Vec::new();
    }

    if let Some(hit) = hits.first().filter(|hit| hit.id.starts_with("layout-document.page.")) {
        if let Some(page_id) = hit.id.strip_prefix("layout-document.page.") {
            let Some(window_id) = layout_page_target_window(view_state) else { return Vec::new() };
            let menu = Menu::of(registry, view_state).item(layout_context_menu_item("set-active-page", labels.active_page.as_str(), "file", "setActivePage", Some(semio_framework::dsl_value!({ "pageId": page_id, "windowId": window_id })), false, false));
            return arrange_page::PAGE_OPERATIONS.iter().fold(menu, |menu, (value, en, de, icon)| menu.item(layout_context_menu_item(&format!("arrange-page-{value}"), if is_de { de } else { en }, icon, "arrangePage", Some(semio_framework::dsl_value!({ "operation": value.to_string(), "pageId": page_id })), *value == "delete", false))).build();
        }
    }

    if let Some(hit) = hits.first().filter(|hit| hit.id.starts_with("layout-document.link.")) {
        if let Some(link_id) = hit.id.strip_prefix("layout-document.link.") {
            let ids = layout_link_referencing_frame_ids(doc, link_id);
            let disabled = ids.is_empty();
            return Menu::of(registry, view_state)
                .item(layout_context_menu_item(
                    "select-link-frames",
                    if is_de { "Verknüpfte Rahmen auswählen" } else { "Select linked frames" },
                    "image",
                    INTERACTION_SELECT_ACTION_ID,
                    Some(layout_select_action_args(&ids, "replace")),
                    false,
                    disabled,
                ))
                .build();
        }
    }

    if let Some(hit) = hits.first().filter(|hit| hit.id.starts_with("layout-preflight.")) {
        if let (Some(issue), Some(window_id)) = (layout_preflight_issue_for_row(doc, labels, &hit.id), layout_page_target_window(view_state)) {
            let issue_value = semio_framework::dsl_value!({
                "severity": issue.severity,
                "code": issue.code,
                "message": issue.message,
                "objectId": issue.object_id,
                "pageId": issue.page_id,
            });
            return Menu::of(registry, view_state).item(layout_context_menu_item("focus-preflight-issue", labels.preflight.as_str(), "alert-triangle", "focusPreflightIssue", Some(semio_framework::dsl_value!({ "windowId": window_id, "issue": issue_value })), false, false)).build();
        }
    }

    let selected = layout_element_ids(surface, fallback_selected);
    let element_hit = hits.iter().find(|hit| hit.domain == LAYOUT_GRANULARITY_ELEMENT);

    if selected.is_empty() {
        let mut menu = Menu::of(registry, view_state);
        if let Some(hit) = element_hit {
            menu = menu.item(layout_context_menu_item(
                "select-hit",
                if is_de { "Auswählen" } else { "Select" },
                "mouse-pointer",
                INTERACTION_SELECT_ACTION_ID,
                Some(layout_select_action_args(std::slice::from_ref(&hit.id), "replace")),
                false,
                false,
            ));
        }
        menu = menu.group("create", |group| layout_create_items(group, labels, active_page_id));
        menu = flag_selection::FLAGS.iter().filter(|row| matches!(row.0, "unlock" | "show")).fold(menu, |menu, (value, _, _, icon)| menu.item(layout_context_menu_item(&format!("flagSelection-{value}-page"), if *value == "unlock" { if is_de { "Alle entsperren" } else { "Unlock All" } } else if is_de { "Alle einblenden" } else { "Show All" }, icon, "flagSelection", Some(semio_framework::dsl_value!({ "flag": value.to_string() })), false, false)));
        return menu.command("pickImage").command_args("addPage", semio_framework::dsl_value!({ "afterPageId": active_page_id })).action("selectAll").command("paste").destructive("clearSelection").disabled_because(&semio_plugin::nothing_selected()).build();
    }

    let phrase = selection_count_phrase(view_state.locale, &[(selected.len(), SelectionKind::Frame)]).unwrap_or_default();
    let mut menu = Menu::of(registry, view_state);
    if let Some(hit) = element_hit.filter(|hit| !selected.contains(&hit.id)) {
        menu = menu.item(layout_context_menu_item(
            "select-hit",
            if is_de { "Auswählen" } else { "Select" },
            "mouse-pointer",
            INTERACTION_SELECT_ACTION_ID,
            Some(layout_select_action_args(std::slice::from_ref(&hit.id), "replace")),
            false,
            false,
        ));
    }
    if selected.len() == 1 {
        if let Some(kind) = layout_frame_kind(doc, &selected[0]) {
            menu = layout_add_frame_items(menu.group("create", |group| group), labels, active_page_id, &kind);
        }
    }
    if selected.len() == 1 && doc.pages.iter().flat_map(|page| &page.frames).any(|frame| matches!(frame, Frame::Text { id, .. } if *id == selected[0])) {
        menu = menu.command("toggleBold").command("toggleItalic").command("insertPageNumber").command("insertPageCount");
    }
    menu = menu.command("pickImage").command("copy").command("cut").command("paste");
    menu = layout_arrange_items(menu, is_de);
    menu = menu.item(layout_context_menu_item(
        "delete-selection",
        &format!("{} ({phrase})", if is_de { "Löschen" } else { "Delete" }),
        "trash",
        "deleteSelection",
        None,
        true,
        false,
    ));
    menu.destructive("clearSelection").build()
}
//#endregion 🔖️ContextMenu

//#endregion 🔖️Constants
