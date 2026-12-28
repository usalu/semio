//! 📊️ Sparse, windowed, read-only worksheet grids for the XLSX viewer.

use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::array_groups::{covered_merge_anchor, worksheet_merge_ranges};
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::worksheet_pane::WorksheetPaneCursor;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::{column_letter, XLSX_MAX_COLUMN, XLSX_MAX_ROW};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::{project_worksheet_catalogue, PreparedWorksheet, WorksheetAxisBands, WorksheetCatalogue, WorksheetVisibility, worksheet_visibility};
use crate::viewer::xlsx::standards::v_ecma_376::subsets::base::render_xlsx_cell_value;
use crate::viewer::xlsx::standards::v_ecma_376::subsets::base::xlsx_viewer_labels;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_number_format as number_format;
use semio_plugin::app::{editable_table_window_row_picking_indexed, TableWindowKit, WindowKit, WindowedEditableTableCell, TABLE_COLUMN_WINDOW_MAX, TABLE_FROZEN_BAND_MAX};
use semio_plugin::plugin_app_close_prelude as ui;
use semio_plugin::plugin_app_close_prelude::HasBase;
use semio_plugin::{Buildable, BuiltNode, HasChildren, PluginAssemblyError, TreeWindows, UiLabel, UiText, WindowKindDefinition};
use semio_ui_locale::{Locale, LocalizedLabel};
use std::collections::BTreeMap;

use number_format::inherited_style;
#[path = "picture-metadata.rs"]
mod picture_metadata;
#[path = "chart-cache.rs"]
mod chart_cache;
#[path = "link-preview.rs"]
mod link_preview;
use link_preview::LinkActionOrigin;
#[path = "note-preview.rs"]
mod note_preview;
#[path = "thread-preview.rs"]
mod thread_preview;

pub const WINDOW_KIND_ID: &str = TableWindowKit::KIND_ID;
pub const BODY_KEY: &str = TableWindowKit::KIND_ID;
const VIEWER_CONTROLLER_ID: &str = "s.stdio.xlsx@ecma-376/*#viewer";

pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition { label: LocalizedLabel::native("Worksheet", "Arbeitsblatt"), icon_id: "table-2".into(), ..TableWindowKit::window_kind() }
}

fn render_sheet_grid(document: &XlsxSnapshot, sheet: &PreparedWorksheet<'_>, sheet_id: &str, sheet_name: &str, locale: Locale, windows: &TreeWindows<'_>, origin: Option<&LinkActionOrigin<'_>>) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let merges = worksheet_merge_ranges(sheet.source().1).map_err(|error| PluginAssemblyError::new("xlsx.merges", error))?;
    let (row_total, column_total) = merges.iter().fold(sheet.extent(), |(rows, columns), &(_, _, bottom, right)| {
        (rows.max(bottom as usize), columns.max(right as usize + 1))
    });
    let frozen = WorksheetPaneCursor::bounded_frozen_viewport(sheet.source().1, [0; 32], 0, 4096).ok().flatten()
        .filter(|view| view.grid.rows <= TABLE_FROZEN_BAND_MAX && view.grid.columns <= TABLE_FROZEN_BAND_MAX && view.grid.columns < TABLE_COLUMN_WINDOW_MAX);
    let (frozen_rows, frozen_columns, initial) = frozen.map_or((0, 0, (0, 0)), |view| (view.grid.rows, view.grid.columns, (view.row, view.column)));
    let row_total = row_total.max((frozen_rows + usize::from(frozen_rows > 0)).max(initial.0 + 1).min(XLSX_MAX_ROW as usize));
    let column_total = column_total.max((frozen_columns + usize::from(frozen_columns > 0)).max(initial.1 + 1).min(XLSX_MAX_COLUMN as usize + 1));
    let (visible_rows, visible_columns) = worksheet_visibility(sheet.source().1, row_total as u32, column_total as u32)
        .map_err(|detail| PluginAssemblyError::new("xlsx.visibility", detail))?;
    let compact = visible_rows.visible_count() as usize != row_total || visible_columns.visible_count() as usize != column_total;
    let frozen_rows = visible_rows.visible_before(frozen_rows as u32) as usize;
    let frozen_columns = visible_columns.visible_before(frozen_columns as u32) as usize;
    let initial = (visible_rows.visible_before(initial.0 as u32) as usize, visible_columns.visible_before(initial.1 as u32) as usize);
    let row_total = visible_rows.visible_count() as usize;
    let column_total = visible_columns.visible_count() as usize;
    let physical = |axis: &WorksheetVisibility, ordinal: usize| axis.physical_at(ordinal as u32)
        .map(|index| index as usize).ok_or_else(|| PluginAssemblyError::new("xlsx.visibility", "visible worksheet coordinate is missing"));
    let table_id = crate::worksheet_pin::windows::viewer_grid_key(sheet_id);
    let labels = xlsx_viewer_labels(locale);
    let picture_previews = picture_metadata::previews(document, sheet);
    let pictures = &picture_previews.items;
    let previews = chart_cache::previews(document, sheet);
    let charts = &previews.items;
    let scan_truncated = picture_previews.scan_truncated || previews.scan_truncated;
    let links = link_preview::previews(document, sheet, &visible_rows, &visible_columns);
    let notes = note_preview::previews(document, sheet, &visible_rows, &visible_columns);
    let threads = thread_preview::previews(document, sheet, &visible_rows, &visible_columns);
    let link_actions = origin.map_or(0, |_| links.actions(sheet_id, sheet_name).count());
    let extra_count = link_actions + pictures.len() + charts.len() + links.len() + usize::from(links.incomplete) + notes.len() + usize::from(notes.incomplete) + threads.len() + usize::from(threads.incomplete) + usize::from(previews.more) + usize::from(picture_previews.more) + usize::from(scan_truncated);
    let show_extras = extra_count > 0 && windows.try_debit_unreserved(extra_count + 2);
    let mut chart_images = Vec::with_capacity(charts.len());
    if show_extras {
        for (index, chart) in charts.iter().enumerate() {
            let image = if windows.nodes_remaining().saturating_sub(windows.nodes_reserved()) >= 32 {
                if let chart_cache::ChartPreview::Cached(chart) = chart {
                    let svg = chart_cache::svg(chart, locale);
                    let source = format!("data:image/svg+xml;base64,{}", semio_s_artifact_stdio_contract::base64_standard(svg.as_bytes()));
                    let alt = UiLabel(UiText::clipped(&chart_cache::caption(chart, locale, true)));
                    let key = if index == 0 { "xlsx-chart-image".to_owned() } else { format!("xlsx-chart-image-{index}") };
                    windows.within("xlsx-viewer-sheet-body", || windows.retained_image(&key, &source, alt)).ok().flatten()
                } else { None }
            } else { None };
            chart_images.push(image);
        }
    }
    let render_grid = || TableWindowKit::render_frozen_matrix_picking_prepared_initial_with_id(
        windows,
        &table_id,
        &sheet.name,
        labels.row.as_str(),
        labels.column.as_str(),
        column_total,
        |column| UiLabel::try_from(column_letter(physical(&visible_columns, column)? as u32)).map_err(|_| PluginAssemblyError::new("xlsx.column-label", "column label exceeds the UI label bound")),
        None,
        row_total,
        frozen_rows,
        frozen_columns,
        initial,
        |rows, columns| {
            let projected_columns = columns.indices().map(|column| physical(&visible_columns, column)).collect::<semio_plugin::UiAssemblyResult<Vec<_>>>()?;
            let mut cells = BTreeMap::new();
            let root = sheet.source().1;
            let inherited_columns = inherited_style::selected_columns(root, &projected_columns);
            let visit = |cell: semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxCell, path| {
                if covered_merge_anchor(&merges, cell.row, cell.col).is_some() { return; }
                let style = inherited_style::cell(root, path, cell.col, &inherited_columns).ok();
                cells.insert((cell.row, cell.col), (cell, style));
            };
            let capacity = rows.len().saturating_mul(columns.len());
            let result = if compact {
                let projected_rows = rows.indices().map(|row| physical(&visible_rows, row)).collect::<semio_plugin::UiAssemblyResult<Vec<_>>>()?;
                sheet.visit_coordinates(&projected_rows, &projected_columns, capacity, visit)
            } else {
                let axis = |axis: &semio_plugin::app::FrozenAxis| WorksheetAxisBands { fixed_end: axis.fixed.end, scroll_start: axis.scroll.start, scroll_end: axis.scroll.end };
                sheet.visit_bands(axis(rows), axis(columns), capacity, visit)
            };
            result.map_err(|error| PluginAssemblyError::new("xlsx.projection", error.to_string()))?;
            let formats = (!cells.is_empty()).then(|| number_format::prepare_number_formats_for(document, cells.values().filter_map(|(_, style)| *style)).ok()).flatten();
            Ok((cells, formats, projected_columns))
        },
        |row_ordinal, columns, (cells, formats, projected_columns)| {
            let row = physical(&visible_rows, row_ordinal)? as u32 + 1;
            let projected = projected_columns.iter().map(|&column| {
                let column = column as u32;
                let label = format!("{}{}", column_letter(column), row);
                if let Some(anchor) = covered_merge_anchor(&merges, row, column) {
                    let label = crate::worksheet_pin::windows::covered_cell_label(&label, anchor, locale);
                    return WindowedEditableTableCell::read_only(String::new(), label);
                }
                let value = cells.get(&(row, column)).map_or_else(String::new, |(cell, style_index)| {
                    let format = formats.as_ref().zip(*style_index).and_then(|(formats, index)| formats.get(index).ok());
                    render_xlsx_cell_value(&cell.value, &sheet.shared_strings, format, locale)
                });
                let value = if value.len() > UiText::default().capacity() { UiText::clipped(&value).as_str().to_owned() } else { value };
                WindowedEditableTableCell::read_only(value, label)
            });
            let built = editable_table_window_row_picking_indexed(&format!("{table_id}-row-{row}"), VIEWER_CONTROLLER_ID, locale, columns, projected, Vec::new(), None, &[])?;
            TableWindowKit::with_row_header(built, &row.to_string())
        },
        None,
    );
    let grid = if show_extras { windows.within("xlsx-viewer-sheet-body", render_grid)? } else { render_grid()? };
    let grid = TableWindowKit::with_row_headers(grid)?;
    if !show_extras { return Ok(grid); }
    let mut body = ui::column().try_id("xlsx-viewer-sheet-body").map_err(|_| PluginAssemblyError::new("xlsx.picture-body", "picture body id exceeds the UI bound"))?
        .try_child(grid).map_err(|_| PluginAssemblyError::new("xlsx.picture-body", "picture body capacity"))?;
    for (index, picture) in pictures.iter().enumerate() {
        let image = picture_metadata::raster_source(document, picture).and_then(|source| {
            let alt = UiLabel(UiText::clipped(&picture_metadata::caption(picture, locale, true)));
            windows.within("xlsx-viewer-sheet-body", || windows.retained_image(&format!("xlsx-picture-image-{index}"), &source, alt)).ok().flatten()
        });
        let label = picture_metadata::caption(picture, locale, image.is_some());
        let label = UiLabel(UiText::clipped(&label));
        let notice = ui::text(label).try_id(format!("xlsx-picture-{index}")).map_err(|_| PluginAssemblyError::new("xlsx.picture-label", "picture label id exceeds the UI bound"))?
            .try_build().map_err(|_| PluginAssemblyError::new("xlsx.picture-label", "picture label could not be built"))?;
        body = body.try_child(notice).map_err(|_| PluginAssemblyError::new("xlsx.picture-body", "picture body capacity"))?;
        if let Some(image) = image { body = body.try_child(image).map_err(|_| PluginAssemblyError::new("xlsx.picture-body", "picture image capacity"))?; }
    }
    for (index, (chart, image)) in charts.iter().zip(chart_images).enumerate() {
        let caption = match chart {
            chart_cache::ChartPreview::Cached(chart) => chart_cache::caption(chart, locale, image.is_some()),
            chart_cache::ChartPreview::Uncached(chart) => chart_cache::uncached_caption(chart, locale),
            chart_cache::ChartPreview::Unsupported(chart) => chart_cache::unsupported_caption(chart, locale),
        };
        let label = UiLabel(UiText::clipped(&caption));
        let key = if index == 0 { "xlsx-chart-caption".to_owned() } else { format!("xlsx-chart-caption-{index}") };
        let notice = ui::text(label).try_id(key).map_err(|_| PluginAssemblyError::new("xlsx.chart-label", "chart label id exceeds the UI bound"))?
            .try_build().map_err(|_| PluginAssemblyError::new("xlsx.chart-label", "chart label could not be built"))?;
        body = body.try_child(notice).map_err(|_| PluginAssemblyError::new("xlsx.picture-body", "chart body capacity"))?;
        if let Some(image) = image { body = body.try_child(image).map_err(|_| PluginAssemblyError::new("xlsx.picture-body", "chart image capacity"))?; }
    }
    if let Some(origin) = origin {
        for (index, area, source) in links.actions(sheet_id, sheet_name) {
            let button = link_preview::open_control(origin, index, area, source, sheet_id, sheet_name, locale)?;
            body = body.try_child(button).map_err(|_| PluginAssemblyError::new("xlsx.link-control", "worksheet link control capacity"))?;
        }
    }
    let overflow = match locale { Locale::En => "Some worksheet links could not be shown", Locale::De => "Einige Arbeitsblattlinks können nicht angezeigt werden" };
    for (index, label) in links.captions(locale).chain(links.incomplete.then(|| overflow.to_owned())).enumerate() {
        let notice = ui::text(UiLabel(UiText::clipped(&label))).try_id(format!("xlsx-link-caption-{index}"))
            .map_err(|_| PluginAssemblyError::new("xlsx.link-label", "link label id exceeds the UI bound"))?
            .try_build().map_err(|_| PluginAssemblyError::new("xlsx.link-label", "link label could not be built"))?;
        body = body.try_child(notice).map_err(|_| PluginAssemblyError::new("xlsx.link-label", "link label capacity"))?;
    }
    let (note_overflow, threaded) = match locale {
        Locale::En => ("Some worksheet notes could not be shown", "Some threaded comments could not be shown"),
        Locale::De => ("Einige Arbeitsblattnotizen können nicht angezeigt werden", "Einige Kommentarthreads können nicht angezeigt werden"),
    };
    let captions = notes.captions(locale)
        .chain(notes.incomplete.then(|| note_overflow.to_owned()))
        .chain(threads.captions(locale))
        .chain(threads.incomplete.then(|| threaded.to_owned()));
    for (index, label) in captions.enumerate() {
        let notice = ui::text(UiLabel(UiText::clipped(&label))).try_id(format!("xlsx-note-caption-{index}"))
            .map_err(|_| PluginAssemblyError::new("xlsx.note-label", "note label id exceeds the UI bound"))?
            .try_build().map_err(|_| PluginAssemblyError::new("xlsx.note-label", "note label could not be built"))?;
        body = body.try_child(notice).map_err(|_| PluginAssemblyError::new("xlsx.note-label", "note label capacity"))?;
    }
    if picture_previews.more {
        let label = if locale == Locale::De { "Weitere Bilder werden nicht angezeigt" } else { "Additional pictures are not shown" };
        let notice = ui::text(UiLabel(UiText::clipped(label))).try_id("xlsx-picture-overflow").map_err(|_| PluginAssemblyError::new("xlsx.picture-label", "picture overflow id exceeds the UI bound"))?
            .try_build().map_err(|_| PluginAssemblyError::new("xlsx.picture-label", "picture overflow notice could not be built"))?;
        body = body.try_child(notice).map_err(|_| PluginAssemblyError::new("xlsx.picture-body", "picture body capacity"))?;
    }
    if scan_truncated {
        let label = if locale == Locale::De { "Einige Zeichnungselemente werden möglicherweise nicht angezeigt" } else { "Some drawing items may not be shown" };
        let notice = ui::text(UiLabel(UiText::clipped(label))).try_id("xlsx-drawing-scan-incomplete").map_err(|_| PluginAssemblyError::new("xlsx.picture-label", "drawing scan notice id exceeds the UI bound"))?
            .try_build().map_err(|_| PluginAssemblyError::new("xlsx.picture-label", "drawing scan notice could not be built"))?;
        body = body.try_child(notice).map_err(|_| PluginAssemblyError::new("xlsx.picture-body", "drawing scan notice capacity"))?;
    }
    if previews.more {
        let label = if locale == Locale::De { "Weitere Diagramme werden nicht angezeigt" } else { "Additional charts are not shown" };
        let notice = ui::text(UiLabel(UiText::clipped(label))).try_id("xlsx-chart-overflow").map_err(|_| PluginAssemblyError::new("xlsx.chart-label", "chart overflow id exceeds the UI bound"))?
            .try_build().map_err(|_| PluginAssemblyError::new("xlsx.chart-label", "chart overflow notice could not be built"))?;
        body = body.try_child(notice).map_err(|_| PluginAssemblyError::new("xlsx.picture-body", "chart body capacity"))?;
    }
    body.try_build().map_err(|_| PluginAssemblyError::new("xlsx.picture-body", "picture body could not be built"))
}

pub fn render_indexed(document: &XlsxSnapshot, locale: Locale, windows: &TreeWindows<'_>, index: &[(String, String)], selected: Option<usize>) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    render_indexed_with_origin(document, locale, windows, index, selected, None)
}

fn render_indexed_with_origin(document: &XlsxSnapshot, locale: Locale, windows: &TreeWindows<'_>, index: &[(String, String)], selected: Option<usize>, origin: Option<&LinkActionOrigin<'_>>) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let catalogue = catalogue(document)?;
    if catalogue.visible.len() != index.len() { return Err(PluginAssemblyError::new("xlsx.projection", "worksheet visibility does not match the workbook index")); }
    let ordinal = crate::worksheet_pin::viewer_visible::resolve(index, &catalogue.visible, None, selected.and_then(|ordinal| index.get(ordinal)).map(|(id, _)| id.as_str()), catalogue.initial);
    render_catalogue_sheet(document, &catalogue, locale, windows, ordinal.and_then(|ordinal| index.get(ordinal)), origin)
}

/// 🪪️ Renders the active committed worksheet and qualifies its link controls with the originating revision.
pub fn render_committed<C>(
    doc: &semio_plugin::ArtifactView<'_, XlsxSnapshot>, config: &semio_plugin::ConfigView<'_, C>, view: &semio_plugin::ViewModel,
    interaction: &semio_plugin::app::InteractionView<'_>, controller: &str,
) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let catalogue = catalogue(doc.snapshot)?;
    let selected = crate::worksheet_pin::viewer_displayed_index(&catalogue, crate::worksheet_pin::config::current(config), interaction);
    let origin = LinkActionOrigin::from_render(controller, view.window_id.as_deref(), doc.committed_render_operation());
    let windows = TreeWindows::for_body(view, BODY_KEY);
    render_catalogue_sheet(doc.snapshot, &catalogue, view.locale, &windows, selected.and_then(|ordinal| catalogue.sheets.get(ordinal)), origin.as_ref())
}

fn catalogue(document: &XlsxSnapshot) -> semio_plugin::UiAssemblyResult<WorksheetCatalogue<'_>> {
    project_worksheet_catalogue(document).map_err(|error| PluginAssemblyError::new("xlsx.projection", error.to_string()))
}

fn render_catalogue_sheet(document: &XlsxSnapshot, catalogue: &WorksheetCatalogue<'_>, locale: Locale, windows: &TreeWindows<'_>, selected: Option<&(String, String)>, origin: Option<&LinkActionOrigin<'_>>) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    match selected {
        Some((id, name)) => {
            let sheet = catalogue.prepare(id).map_err(|error| PluginAssemblyError::new("xlsx.projection", error.to_string()))?;
            render_sheet_grid(document, &sheet, id, name, locale, windows, origin)
        }
        None => semio_plugin::built_text_node(semio_ui_locale::Label::data(xlsx_viewer_labels(locale).sheets.as_str())).map_err(|_| PluginAssemblyError::new("xlsx.empty", "empty worksheet label exceeds the UI bound")),
    }
}

pub fn render_selected(document: &XlsxSnapshot, locale: Locale, windows: &TreeWindows<'_>, selected: Option<&str>) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let catalogue = catalogue(document)?;
    let relationship = selected.and_then(|name| catalogue.sheets.iter().find(|(_, sheet_name)| sheet_name == name)).map(|(id, _)| id.as_str());
    let ordinal = crate::worksheet_pin::viewer_visible::resolve(&catalogue.sheets, &catalogue.visible, None, relationship, catalogue.initial);
    render_catalogue_sheet(document, &catalogue, locale, windows, ordinal.and_then(|ordinal| catalogue.sheets.get(ordinal)), None)
}

pub fn render(document: &XlsxSnapshot, locale: Locale, windows: &TreeWindows<'_>) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    render_selected(document, locale, windows, None)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
