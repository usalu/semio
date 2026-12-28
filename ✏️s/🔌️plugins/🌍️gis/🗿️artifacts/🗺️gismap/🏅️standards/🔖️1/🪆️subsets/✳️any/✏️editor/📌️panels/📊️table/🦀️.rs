//! 📊️ GIS 2D play app panel — the feature table: one row per feature with name, kind and attributes, filtered, sorted
//! and paged. Clicking a cell selects the feature; activating the row or its focus action frames it.

use crate::editor::gis2d::commands::attributes::table::{page, TableView, TABLE_PAGE_ROWS};
use crate::editor::gis2d::commands::attributes::classify::Attribute;
use crate::editor::gis2d::modes::edit::windows::map::config::MapWindowConfig;
use crate::editor::gis2d::terminology::Gis2dPlayLabels;
use crate::editor::gis2d::{gis2d_action, ui_label, ui_value_map, ui_value_text, GIS2D_FEATURE_GRANULARITY, GIS2D_INTERACTION_DOMAIN, GIS2D_PLAY_APP_ID};
use crate::tile_coordinates::gis_policy::gis_map_attribute_names;
use crate::GisMapSnapshot;
use semio_ui_contract::HasStackLayout;
use semio_plugin::plugin_app_close_prelude::{InputKind, RowActionPlacement, Trigger};
use semio_plugin::{row_action, row_target, Buildable, BuiltNode, HasBase, HasChildren, UiAssemblyResult, UiFixedList, UiText, UiValue};
use semio_plugin::{PanelGroup, PanelTabDefinition, PanelTabKind, INTERACTION_SELECT_ACTION_ID};
use semio_ui_locale::LocalizedLabel;

//#region 🔖️Constants
pub const GIS2D_PLAY_TAB_TABLE: &str = "gis2d-table";
pub const GIS2D_PLAY_BODY_TABLE: &str = "gis2d.play.table";
const ROOT: &str = "gis2d-play-table";
/// 🗂️ The most sort choices a select lists.
const SORT_CHOICES: usize = 24;
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(GIS2D_PLAY_TAB_TABLE.into()),
        label: LocalizedLabel::native("Table", "Tabelle"),
        group: PanelGroup::Workbench,
        body_key: Some(GIS2D_PLAY_BODY_TABLE.into()),
        children: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
fn admission() -> semio_plugin::PluginAssemblyError {
    semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "gis table admission failed")
}

/// ✂️ `value` cut to what one text field or cell holds.
fn text(value: &str) -> UiText {
    UiText::try_from_str(value).unwrap_or_else(|| semio_ui_contract::UiText::clipped(value))
}

/// 🎛️ The `setTableView` binding of one view field, with its `value` when the control carries none of its own.
fn view_action(field: &str, value: Option<&str>) -> UiAssemblyResult<(semio_plugin::ActionId, UiValue)> {
    let mut entries = vec![("field", ui_value_text(field)?)];
    if let Some(value) = value {
        entries.push(("value", ui_value_text(value)?));
    }
    let (action, args) = gis2d_action("setTableView", Some(ui_value_map(entries)?))?;
    Ok((action, args.ok_or_else(admission)?))
}

fn button(id: &str, label: &str, field: &str, value: &str, enabled: bool) -> UiAssemblyResult<BuiltNode> {
    let (action, args) = view_action(field, Some(value))?;
    let mut node = semio_ui_contract::button(ui_label(label)?)
        .try_id(format!("{ROOT}.{id}"))
        .map_err(|_| admission())?
        .try_on_with(Trigger::Activate, action, args)
        .map_err(|_| admission())?
        .try_build()
        .map_err(|_| admission())?;
    node.disabled = !enabled;
    Ok(node)
}

fn line(id: &str, content: &str) -> UiAssemblyResult<BuiltNode> {
    let mut node = semio_plugin::built_text_node(semio_ui_locale::Label::data(content.to_string())).map_err(|_| admission())?;
    node.key = text(&format!("{ROOT}.{id}"));
    Ok(node)
}

fn filter_input(view: &TableView, labels: &Gis2dPlayLabels) -> UiAssemblyResult<BuiltNode> {
    let (action, args) = view_action("filter", None)?;
    semio_ui_contract::input(InputKind::Text)
        .value(text(&view.filter))
        .placeholder(ui_label(labels.table_filter.as_str())?)
        .commit(text("blur"))
        .try_label(labels.table_filter.as_str())
        .map_err(|_| admission())?
        .try_id(format!("{ROOT}.filter"))
        .map_err(|_| admission())?
        .try_on_with(Trigger::Commit, action, args)
        .map_err(|_| admission())?
        .try_build()
        .map_err(|_| admission())
}

fn sort_select(view: &TableView, names: &[&str], labels: &Gis2dPlayLabels) -> UiAssemblyResult<BuiltNode> {
    let mut select = semio_ui_contract::select(text(&view.sort)).try_id(format!("{ROOT}.sort")).map_err(|_| admission())?.try_label(labels.table_sort.as_str()).map_err(|_| admission())?;
    for (value, name) in [("name", labels.table_name.as_str()), ("geometry", labels.table_geometry.as_str())] {
        select = select.try_item(text(value), ui_label(name)?).map_err(|_| admission())?;
    }
    for name in names.iter().filter(|name| UiText::try_from_str(&format!("a:{name}")).is_some()).take(SORT_CHOICES) {
        select = select.try_item(text(&format!("a:{name}")), ui_label(name)?).map_err(|_| admission())?;
    }
    let (action, args) = view_action("sort", None)?;
    select.try_on_with(Trigger::Change, action, args).map_err(|_| admission())?.try_build().map_err(|_| admission())
}

/// 🧰️ A wrapping row of controls above the rows, so none of them can end below the panel's lower edge.
fn bar<const N: usize>(id: &str, controls: [BuiltNode; N]) -> UiAssemblyResult<BuiltNode> {
    semio_ui_contract::row().gap(semio_ui_contract::SpaceToken::Sm).wrap(true).try_id(format!("{ROOT}.{id}")).map_err(|_| admission())?.try_children(controls).map_err(|_| admission())?.try_build().map_err(|_| admission())
}

/// 🔤️ One cell: yes/no in words, numbers with the reader's decimal separator, nothing for an absent value.
fn shown(value: Option<&Attribute>, labels: &Gis2dPlayLabels) -> String {
    match value {
        None => String::new(),
        Some(Attribute::Flag(flag)) => if *flag { labels.yes.as_str() } else { labels.no.as_str() }.to_string(),
        Some(Attribute::Number(number)) => number.to_string().replace('.', labels.decimal_separator.as_str()),
        Some(Attribute::Text(written)) => written.clone(),
    }
}

/// 📊️ The controls, the page of rows as a table picking into the `features` selection, and the pager.
pub fn render(document: &GisMapSnapshot, cfg: &MapWindowConfig, labels: &Gis2dPlayLabels) -> UiAssemblyResult<BuiltNode> {
    let view = TableView::parse(&cfg.table_view);
    let shown_page = page(document, &view);
    let mut columns = UiFixedList::default();
    for column in [labels.table_name.as_str(), labels.table_geometry.as_str()].into_iter().chain(shown_page.columns.iter().map(String::as_str)) {
        columns.try_push(ui_label(column)?).map_err(|_| admission())?;
    }
    let width = 2 + shown_page.columns.len();
    let (select, args) = gis2d_action(INTERACTION_SELECT_ACTION_ID, Some(ui_value_map([("domainId", ui_value_text(GIS2D_INTERACTION_DOMAIN)?)])?))?;
    let mut table = semio_ui_contract::table(ui_label(labels.table.as_str())?, columns)
        .actions_label(ui_label(labels.table_focus.as_str())?)
        .interaction_domain(text(GIS2D_INTERACTION_DOMAIN), text(GIS2D_FEATURE_GRANULARITY))
        .try_id(format!("{ROOT}.rows"))
        .map_err(|_| admission())?
        .try_on_with(Trigger::Activate, select, args.ok_or_else(admission)?)
        .map_err(|_| admission())?;
    for row in &shown_page.rows {
        let kind = match row.collection {
            "positions" => ("position", labels.kind_position.as_str()),
            "routes" => ("route", labels.kind_route.as_str()),
            _ => ("region", labels.kind_region.as_str()),
        };
        let mut cells = UiFixedList::default();
        for cell in [row.name.to_string(), kind.1.to_string()].into_iter().chain(row.values.iter().map(|value| shown(value.as_ref(), labels))) {
            cells.try_push(text(&cell)).map_err(|_| admission())?;
        }
        let mut ids = UiFixedList::default();
        for _ in 0..width {
            ids.try_push(text(row.id)).map_err(|_| admission())?;
        }
        let target = ui_value_map([("featureId", ui_value_text(row.id)?), ("featureKind", ui_value_text(kind.0)?)])?;
        let built = semio_ui_contract::table_row(cells)
            .cell_ids(ids)
            .target(row_target(GIS2D_PLAY_APP_ID, Some(target), Some("focusFeature"))?)
            .try_row_action(row_action("target", labels.table_focus.as_str(), "focusFeature", RowActionPlacement::Row)?)
            .map_err(|_| admission())?
            .try_id(format!("{ROOT}.row.{}", row.id))
            .map_err(|_| admission())?
            .try_build()
            .map_err(|_| admission())?;
        table = table.try_child(built).map_err(|_| admission())?;
    }
    let first = shown_page.page * TABLE_PAGE_ROWS;
    let range = format!("{}–{} / {}", if shown_page.matching == 0 { 0 } else { first + 1 }, first + shown_page.rows.len(), shown_page.matching);
    let names = gis_map_attribute_names(document);
    let sorting = [sort_select(&view, &names, labels)?, button("direction", if view.descending { labels.table_descending.as_str() } else { labels.table_ascending.as_str() }, "direction", "toggle", true)?];
    let paging = [
        button("previous", labels.table_previous.as_str(), "page", &shown_page.page.saturating_sub(1).to_string(), shown_page.page > 0)?,
        line("range", &range)?,
        button("next", labels.table_next.as_str(), "page", &(shown_page.page + 1).to_string(), first + shown_page.rows.len() < shown_page.matching)?,
    ];
    let children = [filter_input(&view, labels)?, bar("sorting", sorting)?, bar("paging", paging)?, table.try_build().map_err(|_| admission())?];
    semio_ui_contract::column().try_id(ROOT).map_err(|_| admission())?.try_children(children).map_err(|_| admission())?.try_build().map_err(|_| admission())
}
//#endregion 🔖️Render
