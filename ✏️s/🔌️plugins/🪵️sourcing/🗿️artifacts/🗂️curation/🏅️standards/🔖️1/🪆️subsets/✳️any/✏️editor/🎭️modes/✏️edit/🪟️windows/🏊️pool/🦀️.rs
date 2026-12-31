//! 🏊️ Sourcing curation app — the pool window: the full stock catalogue with filter chrome + drag source.

use crate::schema::{available_modules, catalog_kind_name, catalog_module_label, catalog_typology_label, catalog_typology_path, curated_count, filtered_stock, filtered_stock_in, typology_flatten};
use crate::{CurationSnapshot, ObjectKind, SortDirection};
use crate::editor::sourcing::config::SourcingCurationConfig;
use crate::editor::sourcing::terminology::SourcingLabels;
use crate::editor::sourcing::editor_vocabulary::{sourcing_action, STOCK_FROM_CATALOGUE_DESCRIPTION, sourcing_row_menu, sourcing_table, sourcing_table_action, sourcing_table_row, ui_value_bool, ui_value_map, ui_value_text};
use semio_plugin::plugin_app_close_prelude as ui;
use semio_plugin::plugin_app_close_prelude::InputKind;
use semio_plugin::Buildable;
use semio_plugin::BuiltNode;
use semio_plugin::HasBase;
use semio_plugin::HasChildren;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PluginAssemblyError;
use semio_plugin::SurfaceKind;
use semio_plugin::TableCell;
use semio_plugin::Trigger;
use semio_plugin::UiAssemblyResult;
use semio_plugin::UiFixedList;
use semio_plugin::UiText;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowOptions;

//#region 🔖️Constants
pub const SOURCING_CURATION_WINDOW_POOL: &str = "sourcing-pool";
pub const SOURCING_CURATION_BODY_POOL: &str = "sourcing.pool";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: SOURCING_CURATION_WINDOW_POOL.into(),
        label: LocalizedLabel::native("Pool", "Pool"),
        body_key: SOURCING_CURATION_BODY_POOL.into(),
        surface_kind: SurfaceKind::Table,
        icon_id: "library".into(),
        options: WindowOptions::default(),
        actions: Vec::new(),
        interactions: Vec::new(),
        utilities: Vec::new(),
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
const SOURCING_CURATION_SURFACE_POOL: &str = "sourcing.pool.table";

/// ↕️ The pool's own sortable columns. A `TableSort` naming a column this table does not have (the
/// curated table's `count`) leaves the pool in document order instead of silently falling back to name.
pub const SOURCING_CURATION_POOL_SORT_COLUMNS: [&str; 3] = ["name", "module", "availability"];

pub fn pool_kinds(document: &CurationSnapshot, cfg: &SourcingCurationConfig) -> Vec<ObjectKind> {
    sorted_pool_kinds(filtered_stock(document, &cfg.filters), cfg)
}

/// 🗣️ [`pool_kinds`] whose query also matches the display names of `locale`.
pub fn pool_kinds_in(document: &CurationSnapshot, cfg: &SourcingCurationConfig, locale: semio_plugin::Locale) -> Vec<ObjectKind> {
    sorted_pool_kinds(filtered_stock_in(document, &cfg.filters, locale), cfg)
}

fn sorted_pool_kinds(mut filtered: Vec<ObjectKind>, cfg: &SourcingCurationConfig) -> Vec<ObjectKind> {
    let Some(sort) = cfg.filters.sort.as_ref().filter(|sort| SOURCING_CURATION_POOL_SORT_COLUMNS.contains(&sort.column_id.as_str())) else { return filtered };
    filtered.sort_by(|a, b| {
        let ordering = match sort.column_id.as_str() {
            "availability" => a.availability.cmp(&b.availability),
            "module" => a.module_id.cmp(&b.module_id),
            _ => a.name.cmp(&b.name),
        };
        if sort.direction == SortDirection::Desc { ordering.reverse() } else { ordering }
    });
    filtered
}

/// 🧺️ One pool row: catalogue fields, a single curated-count stepper (`curationSetCount`) and the row's "More" menu. Row
/// buttons were removed — they duplicated the stepper's +/- and stacked extra plus icons beside it.
pub fn pool_row(document: &CurationSnapshot, kind: &ObjectKind, labels: &SourcingLabels, locale: semio_plugin::Locale) -> semio_framework_value::DslValue {
    sourcing_table_row(
        &kind.id,
        vec![
            ("name", TableCell::Text { value: catalog_kind_name(kind, locale) }),
            ("module", TableCell::Text { value: catalog_module_label(&kind.module_id, &kind.module_id, locale) }),
            ("typology", TableCell::Text { value: catalog_typology_path(kind, locale) }),
            ("availability", TableCell::Number { value: kind.availability as f64 }),
            ("curated", TableCell::Stepper { value: curated_count(document, &kind.id) as f64, min: 0.0, max: kind.availability as f64, step: 1.0, action: sourcing_table_action("curationSetCount", Some(&kind.id)) }),
            ("menu", sourcing_row_menu(kind, curated_count(document, &kind.id), labels)),
        ],
    )
}

fn filter_error(stage: &'static str) -> PluginAssemblyError {
    PluginAssemblyError::new("ui.fixed-capacity", format!("sourcing pool filter admission failed at {stage}"))
}

fn ui_text(value: impl AsRef<str>) -> UiAssemblyResult<UiText> {
    UiText::try_from_str(value.as_ref()).ok_or_else(|| filter_error("text"))
}

fn ui_label(value: impl AsRef<str>) -> UiAssemblyResult<semio_plugin::UiLabel> {
    semio_plugin::UiLabel::try_from(value.as_ref().to_string()).map_err(|_| filter_error("label"))
}

/// 🔍️ The pool's filter chrome: free-text query, one toggle per module, the typology path, and the
/// minimum availability — each bound to its session-only config command.
pub fn filter_bar(cfg: &SourcingCurationConfig, labels: &SourcingLabels, locale: semio_plugin::Locale) -> UiAssemblyResult<BuiltNode> {
    let filters = &cfg.filters;
    let mut children = UiFixedList::<BuiltNode>::default();
    let (query_action, _) = sourcing_action("setFilterQuery", None)?;
    let query = ui::input(InputKind::Text).value(ui_text(&filters.query)?).placeholder(ui_label(labels.search_placeholder.as_str())?);
    children.try_push(query.try_label(labels.search.as_str()).map_err(|_| filter_error("query-label"))?.try_id("sourcing-filter-query").map_err(|_| filter_error("query-id"))?.try_on(Trigger::Change, query_action).map_err(|_| filter_error("query-binding"))?.try_build().map_err(|_| filter_error("query-build"))?).map_err(|_| filter_error("children"))?;
    let modules = available_modules(crate::standards::v1::subsets::any::io::text::snapshot::sourcing_modules(&cfg.contributions_json));
    for module in &modules {
        let pressed = filters.module_ids.iter().any(|id| id == &module.module_id);
        let (action, args) = sourcing_action("setFilterModule", Some(ui_value_map([("moduleId", ui_value_text(&module.module_id)?), ("enabled", ui_value_bool(!pressed))])?))?;
        let toggle = ui::toggle(pressed).icon(ui_text("layers")?).text(ui_label(catalog_module_label(&module.module_id, &module.label, locale))?).try_id(format!("sourcing-filter-module-{}", module.module_id)).map_err(|_| filter_error("module-id"))?;
        let toggle = match args {
            Some(args) => toggle.try_on_with(Trigger::Change, action, args),
            None => toggle.try_on(Trigger::Change, action),
        }
        .map_err(|_| filter_error("module-binding"))?;
        children.try_push(toggle.try_build().map_err(|_| filter_error("module-build"))?).map_err(|_| filter_error("children"))?;
    }
    let (typology_action, _) = sourcing_action("setFilterTypology", None)?;
    let mut typology = ui::select(ui_text(filters.typology_path.join("/"))?).try_item(ui_text("")?, ui_label(labels.all_typologies.as_str())?).map_err(|_| filter_error("typology-all"))?;
    for module in &modules {
        for (path, label) in typology_flatten(&module.typology) {
            typology = typology.try_item(ui_text(path.join("/"))?, ui_label(path.last().map_or(label.clone(), |segment| catalog_typology_label(segment, &label, locale)))?).map_err(|_| filter_error("typology-item"))?;
        }
    }
    children.try_push(typology.try_label(labels.col_typology.as_str()).map_err(|_| filter_error("typology-label"))?.try_id("sourcing-filter-typology").map_err(|_| filter_error("typology-id"))?.try_on(Trigger::Change, typology_action).map_err(|_| filter_error("typology-binding"))?.try_build().map_err(|_| filter_error("typology-build"))?).map_err(|_| filter_error("children"))?;
    let (availability_action, _) = sourcing_action("setFilterMinAvailability", None)?;
    let availability = ui::input(InputKind::Number).value(ui_text(filters.min_availability.to_string())?);
    children.try_push(availability.try_label(labels.minimum_availability.as_str()).map_err(|_| filter_error("availability-label"))?.try_id("sourcing-filter-min-availability").map_err(|_| filter_error("availability-id"))?.try_on(Trigger::Change, availability_action).map_err(|_| filter_error("availability-binding"))?.try_build().map_err(|_| filter_error("availability-build"))?).map_err(|_| filter_error("children"))?;
    let (restock_action, _) = sourcing_action("stockFromCatalogue", None)?;
    let restock = ui::button(ui_label(labels.restock.as_str())?).icon(ui_text("refresh-cw")?);
    let restock = restock.try_describe(semio_plugin::surface_name(locale, STOCK_FROM_CATALOGUE_DESCRIPTION.0, STOCK_FROM_CATALOGUE_DESCRIPTION.1)).map_err(|_| filter_error("restock-description"))?;
    children.try_push(restock.try_id("sourcing-pool-restock").map_err(|_| filter_error("restock-id"))?.try_on(Trigger::Activate, restock_action).map_err(|_| filter_error("restock-binding"))?.try_build().map_err(|_| filter_error("restock-build"))?).map_err(|_| filter_error("children"))?;
    ui::row().wrap(true).try_id("sourcing-pool-filters").map_err(|_| filter_error("row-id"))?.try_children(children).map_err(|_| filter_error("row-children"))?.try_build().map_err(|_| filter_error("row-build"))
}

pub fn render(document: &CurationSnapshot, cfg: &SourcingCurationConfig, labels: &SourcingLabels, selected_ids: &[String], locale: semio_plugin::Locale) -> UiAssemblyResult<BuiltNode> {
    let columns = [
        ("name", labels.col_name.as_str(), true),
        ("module", labels.col_module.as_str(), true),
        ("typology", labels.col_typology.as_str(), false),
        ("availability", labels.col_availability.as_str(), true),
        ("curated", labels.col_curated.as_str(), false),
    ];
    let mut kinds = pool_kinds_in(document, cfg, locale);
    if let Some(sort) = cfg.filters.sort.as_ref().filter(|sort| matches!(sort.column_id.as_str(), "name" | "module")) {
        let key = |kind: &ObjectKind| if sort.column_id == "module" { catalog_module_label(&kind.module_id, &kind.module_id, locale) } else { catalog_kind_name(kind, locale) };
        kinds.sort_by(|a, b| { let ordering = key(a).cmp(&key(b)); if sort.direction == SortDirection::Desc { ordering.reverse() } else { ordering } });
    }
    let rows = kinds.iter().map(|kind| pool_row(document, kind, labels, locale)).collect();
    let table = sourcing_table(SOURCING_CURATION_SURFACE_POOL, &columns, rows, "dropOnPool", cfg.filters.sort.as_ref(), selected_ids, semio_plugin::surface_name(locale, "Pool table", "Pool-Tabelle"))?;
    let mut children = UiFixedList::<BuiltNode>::default();
    children.try_push(filter_bar(cfg, labels, locale)?).map_err(|_| filter_error("children"))?;
    children.try_push(table).map_err(|_| filter_error("children"))?;
    ui::column().try_id("sourcing-pool").map_err(|_| filter_error("column-id"))?.try_children(children).map_err(|_| filter_error("column-children"))?.try_build().map_err(|_| filter_error("column-build"))
}
//#endregion 🔖️Render

//#region 🧪️Tests
//#endregion 🧪️Tests
