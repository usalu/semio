//! 📊 Bounded chart previews from authored numeric caches.

use super::picture_metadata::{children, DRAWING_NS, MAIN_NS, MAX_ANCHORS, REL_NS};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{inferences::workbook::PreparedWorksheet, snapshot::XlsxSnapshot, vocabulary::{attribute_value, column_letter, element_matches, expanded_element_name, namespace_scope, SML_NS, SML_NS_STRICT, XLSX_MAX_COLUMN, XLSX_MAX_ROW}};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use semio_s_artifact_stdio_zip::opc::{resolve_relationship_target, OpcTargetMode};
use semio_ui_locale::Locale;

#[path = "cartesian-geometry.rs"]
mod cartesian_geometry;
#[path = "pie-geometry.rs"]
mod pie_geometry;

const CHART_NS: [&str; 2] = ["http://schemas.openxmlformats.org/drawingml/2006/chart", "http://purl.oclc.org/ooxml/drawingml/chart"];
const CHART_REL: [&str; 2] = ["http://schemas.openxmlformats.org/officeDocument/2006/relationships/chart", "http://purl.oclc.org/ooxml/officeDocument/relationships/chart"];
const SHEET_NS: [&str; 2] = [SML_NS, SML_NS_STRICT];
const DRAWING_REL: [&str; 2] = ["http://schemas.openxmlformats.org/officeDocument/2006/relationships/drawing", "http://purl.oclc.org/ooxml/officeDocument/relationships/drawing"];
const MAX_PARTS: usize = 1024;
const MAX_POINTS: usize = 16;
const MAX_CARTESIAN_SERIES: usize = 4;
const MAX_CHILDREN: usize = 128;

#[derive(Clone, Copy)]
pub enum ChartKind { Columns, Bars, Line, Area, Scatter, Pie, Doughnut(u8) }

/// 🏷️ Complete indexed labels and their admitted cache representation.
#[derive(PartialEq)]
pub struct CategoryCache { pub labels: Vec<String>, pub numeric: bool }

/// 🏷️ An absent, bounded authored, or unavailable chart title.
#[derive(Default, Debug, PartialEq, Eq)]
pub enum ChartTitle { #[default] Absent, Text(String), Unavailable }

#[derive(Clone, Copy)]
enum MarkerShape { Circle, Square, Diamond, Triangle }

/// 🔸 A line-series marker with its authored point size.
#[derive(Clone, Copy)]
pub struct LineMarker { shape: MarkerShape, size: u8 }

/// 📈 A cell anchor and its supported cached series.
pub struct Chart { pub row: u32, pub column: u32, pub title: ChartTitle, pub kind: ChartKind, pub values: Vec<f64>, pub x_values: Option<Vec<f64>>, pub additional_x_values: Vec<Vec<f64>>, pub additional_series: Vec<Vec<f64>>, pub categories: Option<CategoryCache>, pub titles: Vec<Option<String>>, pub line_markers: Vec<Option<LineMarker>>, pub reversed_value_axis: bool, pub value_axis_bounds: Option<(f64, f64)>, pub scatter_lines: bool, pub scatter_markers: bool }

fn checked_scope(parent: &[(String, String)], node: &XmlNode) -> Option<Vec<(String, String)>> {
    if parent.len() > MAX_CHILDREN { return None; }
    if let XmlNode::Element { attrs, .. } = node {
        if attrs.len() > MAX_CHILDREN || attrs.iter().any(|attr| attr.name.len() > 256 || attr.value.len() > 1024) { return None; }
    }
    let scope = namespace_scope(parent, node);
    (scope.len() <= MAX_CHILDREN).then_some(scope)
}

fn attribute<'a>(node: &'a XmlNode, scope: &[(String, String)], name: &str) -> Option<&'a str> { attribute_value(node, scope, &[""], name).ok().flatten() }

fn bounded_child<'a>(node: &'a XmlNode, scope: &[(String, String)], namespaces: &[&str], name: &str) -> Option<(&'a XmlNode, Vec<(String, String)>)> {
    if children(node).len() > MAX_CHILDREN { return None; }
    for child in children(node) {
        let next = checked_scope(scope, child)?;
        if element_matches(child, &next, namespaces, name).ok()? { return Some((child, next)); }
    }
    None
}

fn anchor_number(node: &XmlNode, scope: &[(String, String)], name: &str) -> Option<u32> {
    let (value, _) = bounded_child(node, scope, &DRAWING_NS, name)?;
    if children(value).len() != 1 { return None; }
    match &children(value)[0] {
        XmlNode::Text { text } | XmlNode::CData { text } if text.len() <= 32 => text.trim().parse().ok(),
        _ => None,
    }
}

fn chart_drawing<'a>(document: &'a XlsxSnapshot, sheet: &PreparedWorksheet<'_>) -> Option<(String, &'a XmlNode)> {
    let (path, root) = sheet.source();
    if path.len() > 1024 || document.xml_parts.len() > MAX_PARTS { return None; }
    let scope = checked_scope(&[], root)?;
    let (drawing, scope) = bounded_child(root, &scope, &SHEET_NS, "drawing")?;
    let id = attribute_value(drawing, &scope, &REL_NS, "id").ok().flatten()?;
    let relations = document.opc.relationships_for(path);
    if relations.len() > MAX_CHILDREN { return None; }
    let mut matching = relations.iter().filter(|relation| relation.id == id && DRAWING_REL.contains(&relation.rel_type.as_str()) && relation.target_mode == OpcTargetMode::Internal);
    let relation = matching.next()?;
    if matching.next().is_some() || relation.target.len() > 1024 { return None; }
    let target = resolve_relationship_target(path, &relation.target);
    if target.len() > 1024 { return None; }
    let root = document.xml_part(&target)?.document.root.as_ref()?;
    let scope = checked_scope(&[], root)?;
    element_matches(root, &scope, &DRAWING_NS, "wsDr").ok()?.then_some((target, root))
}

#[derive(Default)]
struct AxisProjection { reversed: bool, bounds: Option<(f64, f64)> }

fn area_axes_supported(plot: &XmlNode, scope: &[(String, String)], allow_bounds: bool) -> Option<AxisProjection> {
    let mut projection = AxisProjection::default();
    for axis in children(plot) {
        let axis_scope = checked_scope(scope, axis)?;
        let value_axis = element_matches(axis, &axis_scope, &CHART_NS, "valAx").ok()?;
        let category_axis = element_matches(axis, &axis_scope, &CHART_NS, "catAx").ok()?;
        if element_matches(axis, &axis_scope, &CHART_NS, "dateAx").ok()? { return None; }
        if !value_axis && !category_axis { continue; }
        if children(axis).len() > MAX_CHILDREN { return None; }
        let mut saw_scaling = false;
        for property in children(axis) {
            let property_scope = checked_scope(&axis_scope, property)?;
            if element_matches(property, &property_scope, &CHART_NS, "crossesAt").ok()? {
                if attribute_value(property, &property_scope, &[""], "val").ok()?.and_then(|value| value.parse::<f64>().ok()) != Some(0.0) { return None; }
            }
            if element_matches(property, &property_scope, &CHART_NS, "crosses").ok()? && !matches!(attribute_value(property, &property_scope, &[""], "val").ok()?, None | Some("autoZero")) { return None; }
            if !element_matches(property, &property_scope, &CHART_NS, "scaling").ok()? { continue; }
            if saw_scaling || children(property).len() > MAX_CHILDREN { return None; }
            saw_scaling = true;
            let mut saw_orientation = false;
            let (mut low, mut high) = (None, None);
            for setting in children(property) {
                let setting_scope = checked_scope(&property_scope, setting)?;
                if element_matches(setting, &setting_scope, &CHART_NS, "logBase").ok()? { return None; }
                for (name, slot) in [("min", &mut low), ("max", &mut high)] {
                    if !element_matches(setting, &setting_scope, &CHART_NS, name).ok()? { continue; }
                    if !allow_bounds || !value_axis { return None; }
                    let number = attribute(setting, &setting_scope, "val")?.parse::<f64>().ok()?;
                    if !number.is_finite() || number.abs() > 1e100 || slot.replace(number).is_some() { return None; }
                }
                if element_matches(setting, &setting_scope, &CHART_NS, "orientation").ok()? {
                    if saw_orientation { return None; }
                    saw_orientation = true;
                    match attribute_value(setting, &setting_scope, &[""], "val").ok()? {
                        None | Some("minMax") => {},
                        Some("maxMin") if allow_bounds && value_axis && !projection.reversed => projection.reversed = true,
                        _ => return None,
                    }
                }
            }
            match (low, high) {
                (None, None) => {},
                (Some(low), Some(high)) if low < 0.0 && high > 0.0 && projection.bounds.is_none() => projection.bounds = Some((low, high)),
                _ => return None,
            }
        }
    }
    Some(projection)
}

fn unique_child<'a>(node: &'a XmlNode, scope: &[(String, String)], name: &str) -> Option<(&'a XmlNode, Vec<(String, String)>)> {
    if children(node).len() > MAX_CHILDREN { return None; }
    let mut found = None;
    for child in children(node) {
        let next = checked_scope(scope, child)?;
        if !element_matches(child, &next, &CHART_NS, name).ok()? { continue; }
        if found.replace((child, next)).is_some() { return None; }
    }
    found
}

fn numeric_cache(series: &XmlNode, scope: &[(String, String)], slot: &str) -> Option<Vec<f64>> {
    let (value, scope) = unique_child(series, scope, slot)?;
    let (reference, scope) = unique_child(value, &scope, "numRef")?;
    let (cache, scope) = unique_child(reference, &scope, "numCache")?;
    if children(cache).len() > MAX_POINTS + 8 { return None; }
    let (count, count_scope) = unique_child(cache, &scope, "ptCount")?;
    let count = attribute(count, &count_scope, "val")?.parse::<usize>().ok()?;
    if count == 0 || count > MAX_POINTS { return None; }
    let mut values = vec![None; count];
    for node in children(cache) {
        let point_scope = checked_scope(&scope, node)?;
        if !element_matches(node, &point_scope, &CHART_NS, "pt").ok()? { continue; }
        let index = attribute(node, &point_scope, "idx")?.parse::<usize>().ok()?;
        let slot = values.get_mut(index)?;
        if slot.is_some() { return None; }
        let (value, _) = unique_child(node, &point_scope, "v")?;
        if children(value).len() > 1 { return None; }
        let value = children(value).iter().find_map(|node| match node { XmlNode::Text { text } | XmlNode::CData { text } if text.len() <= 64 => text.trim().parse::<f64>().ok(), _ => None })?;
        if !value.is_finite() || value.abs() > 1e100 { return None; }
        *slot = Some(value);
    }
    values.into_iter().collect()
}

fn cached_label(node: &XmlNode) -> Option<String> {
    match children(node) {
        [XmlNode::Text { text } | XmlNode::CData { text }] if text.len() <= 64 && text.chars().any(|character| !character.is_whitespace()) && !text.chars().any(|character| character.is_control() || matches!(character, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{fffe}' | '\u{ffff}')) => Some(text.clone()),
        _ => None,
    }
}

fn rich_chart_title(rich: &XmlNode, scope: &[(String, String)]) -> Option<String> {
    if children(rich).len() > MAX_CHILDREN { return None; }
    let mut result = String::new();
    let mut budget = MAX_CHILDREN;
    for paragraph in children(rich) {
        budget = budget.checked_sub(1)?;
        if matches!(paragraph, XmlNode::Text { text } if text.len() <= 256 && text.chars().all(char::is_whitespace)) { continue; }
        let next = checked_scope(scope, paragraph)?;
        if element_matches(paragraph, &next, &MAIN_NS, "bodyPr").ok()? || element_matches(paragraph, &next, &MAIN_NS, "lstStyle").ok()? { continue; }
        if !element_matches(paragraph, &next, &MAIN_NS, "p").ok()? || children(paragraph).len() > MAX_CHILDREN { return None; }
        let mut line = String::new();
        for item in children(paragraph) {
            budget = budget.checked_sub(1)?;
            if matches!(item, XmlNode::Text { text } if text.len() <= 256 && text.chars().all(char::is_whitespace)) { continue; }
            let item_scope = checked_scope(&next, item)?;
            if element_matches(item, &item_scope, &MAIN_NS, "pPr").ok()? || element_matches(item, &item_scope, &MAIN_NS, "endParaRPr").ok()? { continue; }
            if element_matches(item, &item_scope, &MAIN_NS, "br").ok()? { line.push(' '); continue; }
            if !element_matches(item, &item_scope, &MAIN_NS, "r").ok()? || children(item).len() > MAX_CHILDREN { return None; }
            let mut value = None;
            for child in children(item) {
                budget = budget.checked_sub(1)?;
                let child_scope = checked_scope(&item_scope, child)?;
                if element_matches(child, &child_scope, &MAIN_NS, "rPr").ok()? { continue; }
                if !element_matches(child, &child_scope, &MAIN_NS, "t").ok()? || value.is_some() { return None; }
                value = match children(child) { [XmlNode::Text { text }] | [XmlNode::CData { text }] if text.len() <= 64 => Some(text.as_str()), _ => None };
                if value.is_none() { return None; }
            }
            line.push_str(value?);
            if line.len() > 64 { return None; }
        }
        if !line.is_empty() {
            if !result.is_empty() { result.push(' '); }
            result.push_str(&line);
            if result.len() > 64 { return None; }
        }
    }
    if result.chars().any(|c| !c.is_whitespace()) && !result.chars().any(|c| c.is_control() || matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{fffe}' | '\u{ffff}')) { Some(result) } else { None }
}

fn chart_title(root: &XmlNode) -> ChartTitle {
    let read = || -> Option<ChartTitle> {
        let scope = checked_scope(&[], root)?;
        let (chart, scope) = unique_child(root, &scope, "chart")?;
        if bounded_child(chart, &scope, &CHART_NS, "title").is_none() { return Some(ChartTitle::Absent); }
        let (title, title_scope) = unique_child(chart, &scope, "title")?;
        let (tx, tx_scope) = unique_child(title, &title_scope, "tx")?;
        if bounded_child(tx, &tx_scope, &CHART_NS, "rich").is_some() {
            let (rich, rich_scope) = unique_child(tx, &tx_scope, "rich")?;
            if children(tx).iter().filter(|node| matches!(node, XmlNode::Element { .. })).count() != 1 { return None; }
            return rich_chart_title(rich, &rich_scope).map(ChartTitle::Text);
        }
        match series_title(title, &title_scope)? { Some(text) => Some(ChartTitle::Text(text)), None => Some(ChartTitle::Unavailable) }
    };
    read().unwrap_or(ChartTitle::Unavailable)
}

fn titled_kind(kind: &str, title: &ChartTitle, locale: Locale) -> String {
    match title {
        ChartTitle::Absent => kind.to_owned(),
        ChartTitle::Text(text) => format!("{kind} “{text}”"),
        ChartTitle::Unavailable => format!("{kind} ({})", if locale == Locale::De { "Titel nicht verfügbar" } else { "title unavailable" }),
    }
}

fn series_title(series: &XmlNode, scope: &[(String, String)]) -> Option<Option<String>> {
    let mut title = None;
    for node in children(series) {
        let next = checked_scope(scope, node)?;
        if !element_matches(node, &next, &CHART_NS, "tx").ok()? { continue; }
        if title.replace((node, next)).is_some() { return None; }
    }
    let Some((title, scope)) = title else { return Some(None) };
    if children(title).len() > MAX_CHILDREN { return None; }
    let mut content = None;
    for node in children(title) {
        if matches!(node, XmlNode::Text { text } if text.len() <= 256 && text.chars().all(char::is_whitespace)) { continue; }
        let next = checked_scope(&scope, node)?;
        if content.replace((node, next)).is_some() { return None; }
    }
    let (node, scope) = content?;
    if element_matches(node, &scope, &CHART_NS, "v").ok()? { return Some(Some(cached_label(node)?)); }
    if !element_matches(node, &scope, &CHART_NS, "strRef").ok()? || children(node).len() > MAX_CHILDREN { return None; }
    let mut cache = None;
    let mut formula = false;
    for child in children(node) {
        if matches!(child, XmlNode::Text { text } if text.len() <= 256 && text.chars().all(char::is_whitespace)) { continue; }
        let next = checked_scope(&scope, child)?;
        if element_matches(child, &next, &CHART_NS, "strCache").ok()? {
            if cache.replace((child, next)).is_some() { return None; }
        } else if element_matches(child, &next, &CHART_NS, "f").ok()? {
            if formula || !matches!(children(child), [XmlNode::Text { text } | XmlNode::CData { text }] if !text.is_empty() && text.len() <= 1024) { return None; }
            formula = true;
        } else { return None; }
    }
    if !formula { return None; }
    let Some((cache, scope)) = cache else { return Some(None) };
    if children(cache).len() > MAX_CHILDREN { return None; }
    for child in children(cache) {
        if matches!(child, XmlNode::Text { text } if text.len() <= 256 && text.chars().all(char::is_whitespace)) { continue; }
        let next = checked_scope(&scope, child)?;
        if !element_matches(child, &next, &CHART_NS, "ptCount").ok()? && !element_matches(child, &next, &CHART_NS, "pt").ok()? { return None; }
    }
    let (count, count_scope) = unique_child(cache, &scope, "ptCount")?;
    if attribute(count, &count_scope, "val") != Some("1") { return None; }
    let (point, point_scope) = unique_child(cache, &scope, "pt")?;
    if attribute(point, &point_scope, "idx") != Some("0") || children(point).len() > MAX_CHILDREN { return None; }
    for child in children(point) {
        if matches!(child, XmlNode::Text { text } if text.len() <= 256 && text.chars().all(char::is_whitespace)) { continue; }
        let next = checked_scope(&point_scope, child)?;
        if !element_matches(child, &next, &CHART_NS, "v").ok()? { return None; }
    }
    let (value, _) = unique_child(point, &point_scope, "v")?;
    Some(Some(cached_label(value)?))
}

fn category_cache(series: &XmlNode, scope: &[(String, String)]) -> Option<Option<CategoryCache>> {
    let mut category = None;
    for node in children(series) {
        let next = checked_scope(scope, node)?;
        if !element_matches(node, &next, &CHART_NS, "cat").ok()? { continue; }
        if category.replace((node, next)).is_some() { return None; }
    }
    let Some((category, scope)) = category else { return Some(None) };
    if children(category).len() > MAX_CHILDREN { return None; }
    let mut reference = None;
    for node in children(category) {
        if matches!(node, XmlNode::Text { text } if text.len() <= 256 && text.chars().all(char::is_whitespace)) { continue; }
        let next = checked_scope(&scope, node)?;
        let numeric = if element_matches(node, &next, &CHART_NS, "numRef").ok()? { true }
            else if element_matches(node, &next, &CHART_NS, "strRef").ok()? { false } else { return None };
        if reference.replace((node, next, numeric)).is_some() { return None; }
    }
    let (reference, scope, numeric) = reference?;
    let (cache, scope) = unique_child(reference, &scope, if numeric { "numCache" } else { "strCache" })?;
    if children(cache).len() > MAX_POINTS + 8 { return None; }
    let mut format_seen = false;
    for node in children(cache) {
        if matches!(node, XmlNode::Text { text } if text.len() <= 256 && text.chars().all(char::is_whitespace)) { continue; }
        let next = checked_scope(&scope, node)?;
        if element_matches(node, &next, &CHART_NS, "formatCode").ok()? {
            if !numeric || format_seen || !matches!(children(node), [XmlNode::Text { text }] if text == "General") { return None; }
            format_seen = true;
        } else if !element_matches(node, &next, &CHART_NS, "ptCount").ok()? && !element_matches(node, &next, &CHART_NS, "pt").ok()? {
            return None;
        }
    }
    if numeric && !format_seen { return None; }
    let (count, count_scope) = unique_child(cache, &scope, "ptCount")?;
    let count = attribute(count, &count_scope, "val")?.parse::<usize>().ok()?;
    if count == 0 || count > MAX_POINTS { return None; }
    let mut values = vec![None; count];
    for node in children(cache) {
        let next = checked_scope(&scope, node)?;
        if !element_matches(node, &next, &CHART_NS, "pt").ok()? { continue; }
        let index = attribute(node, &next, "idx")?.parse::<usize>().ok()?;
        let slot = values.get_mut(index)?;
        if slot.is_some() { return None; }
        let (value, _) = unique_child(node, &next, "v")?;
        let text = cached_label(value)?;
        let label = if numeric {
            let number = text.parse::<f64>().ok()?;
            if !number.is_finite() || number.abs() > 1e100 { return None; }
            number.to_string()
        } else { text };
        *slot = Some(label);
    }
    Some(Some(CategoryCache { labels: values.into_iter().collect::<Option<Vec<_>>>()?, numeric }))
}

fn scatter_axes_supported(plot_area: &XmlNode, area_scope: &[(String, String)], scatter: &XmlNode, scatter_scope: &[(String, String)]) -> Option<()> {
    if children(scatter).len() > MAX_CHILDREN { return None; }
    area_axes_supported(plot_area, area_scope, false)?;
    let mut chart_ids = Vec::new();
    for node in children(scatter) {
        let next = checked_scope(scatter_scope, node)?;
        if element_matches(node, &next, &CHART_NS, "axId").ok()? {
            if chart_ids.len() == 2 { return None; }
            chart_ids.push(attribute(node, &next, "val")?.parse::<u32>().ok()?);
        }
    }
    if chart_ids.len() != 2 || chart_ids[0] == chart_ids[1] { return None; }
    let mut found = [false; 2];
    for node in children(plot_area) {
        let next = checked_scope(area_scope, node)?;
        if element_matches(node, &next, &CHART_NS, "catAx").ok()? { return None; }
        if !element_matches(node, &next, &CHART_NS, "valAx").ok()? { continue; }
        let (id, id_scope) = unique_child(node, &next, "axId")?;
        let (cross, cross_scope) = unique_child(node, &next, "crossAx")?;
        let id = attribute(id, &id_scope, "val")?.parse::<u32>().ok()?;
        let cross = attribute(cross, &cross_scope, "val")?.parse::<u32>().ok()?;
        let slot = chart_ids.iter().position(|candidate| *candidate == id)?;
        if found[slot] || cross != chart_ids[1 - slot] { return None; }
        found[slot] = true;
    }
    found.into_iter().all(|seen| seen).then_some(())
}

fn cartesian_axes_supported(area: &XmlNode, area_scope: &[(String, String)], plot: &XmlNode, plot_scope: &[(String, String)]) -> Option<()> {
    let mut ids = Vec::new();
    for node in children(plot) {
        let next = checked_scope(plot_scope, node)?;
        if element_matches(node, &next, &CHART_NS, "axId").ok()? {
            if ids.len() == 2 { return None; }
            ids.push(attribute(node, &next, "val")?.parse::<u32>().ok()?);
        }
    }
    if ids.len() != 2 || ids[0] == ids[1] { return None; }
    let mut found = [false; 2];
    let mut used = [false; 2];
    for node in children(area) {
        let next = checked_scope(area_scope, node)?;
        let kind = if element_matches(node, &next, &CHART_NS, "catAx").ok()? { 0 } else if element_matches(node, &next, &CHART_NS, "valAx").ok()? { 1 } else { continue };
        if found[kind] { return None; }
        let (id, id_scope) = unique_child(node, &next, "axId")?;
        let (cross, cross_scope) = unique_child(node, &next, "crossAx")?;
        let id = attribute(id, &id_scope, "val")?.parse::<u32>().ok()?;
        let cross = attribute(cross, &cross_scope, "val")?.parse::<u32>().ok()?;
        let slot = ids.iter().position(|candidate| *candidate == id)?;
        if used[slot] || cross != ids[1 - slot] { return None; }
        used[slot] = true;
        found[kind] = true;
    }
    found.into_iter().all(|value| value).then_some(())
}

fn scatter_series_supported(plot: &XmlNode, scope: &[(String, String)], series: &XmlNode, series_scope: &[(String, String)]) -> Option<(bool, bool)> {
    let (style, style_scope) = unique_child(plot, scope, "scatterStyle")?;
    let (lines, markers) = match attribute(style, &style_scope, "val")? { "marker" => (false, true), "lineMarker" => (true, true), "line" => (true, false), _ => return None };
    let mut saw_vary = false;
    for node in children(plot) {
        let next = checked_scope(scope, node)?;
        if !element_matches(node, &next, &CHART_NS, "varyColors").ok()? { continue; }
        if saw_vary || !matches!(attribute_value(node, &next, &[""], "val").ok()?, Some("0" | "false")) { return None; }
        saw_vary = true;
    }
    for name in ["dLbls", "extLst"] { if bounded_child(plot, scope, &CHART_NS, name).is_some() { return None; } }
    for name in ["dPt", "dLbls", "errBars", "trendline", "smooth", "extLst"] {
        if bounded_child(series, series_scope, &CHART_NS, name).is_some() { return None; }
    }
    let (marker, marker_scope) = unique_child(series, series_scope, "marker")?;
    let (symbol, symbol_scope) = unique_child(marker, &marker_scope, "symbol")?;
    if attribute(symbol, &symbol_scope, "val") != Some(if markers { "circle" } else { "none" }) || bounded_child(marker, &marker_scope, &CHART_NS, "size").is_some() { return None; }
    default_shape(series, series_scope)?;
    default_shape(marker, &marker_scope)?;
    Some((lines, markers))
}

fn default_shape(owner: &XmlNode, owner_scope: &[(String, String)]) -> Option<()> {
        if let Some((properties, properties_scope)) = bounded_child(owner, owner_scope, &CHART_NS, "spPr") {
            if children(properties).len() > MAX_CHILDREN { return None; }
            for name in ["solidFill", "gradFill", "pattFill", "blipFill", "noFill", "effectLst", "effectDag"] {
                if bounded_child(properties, &properties_scope, &MAIN_NS, name).is_some() { return None; }
            }
            if let Some((line, line_scope)) = bounded_child(properties, &properties_scope, &MAIN_NS, "ln") {
                if children(line).len() > MAX_CHILDREN || attribute_value(line, &line_scope, &[""], "w").ok()?.is_some() { return None; }
                for name in ["solidFill", "gradFill", "pattFill", "noFill"] {
                    if bounded_child(line, &line_scope, &MAIN_NS, name).is_some() { return None; }
                }
                if let Some((dash, dash_scope)) = bounded_child(line, &line_scope, &MAIN_NS, "prstDash") {
                    if attribute(dash, &dash_scope, "val") != Some("solid") { return None; }
                }
            }
        }
    Some(())
}

fn line_marker(series: &XmlNode, scope: &[(String, String)]) -> Option<Option<LineMarker>> {
    let (marker, marker_scope) = unique_child(series, scope, "marker")?;
    let (symbol, symbol_scope) = unique_child(marker, &marker_scope, "symbol")?;
    let mut shape = false;
    let mut size = None;
    for child in children(marker) {
        let scope = checked_scope(&marker_scope, child)?;
        if element_matches(child, &scope, &CHART_NS, "symbol").ok()? { continue; }
        if !shape && element_matches(child, &scope, &CHART_NS, "spPr").ok()? {
            shape = true;
            continue;
        }
        if size.is_none() && element_matches(child, &scope, &CHART_NS, "size").ok()? {
            if !children(child).is_empty() { return None; }
            let value = attribute_value(child, &scope, &[""], "val").ok()?;
            size = Some(match value {
                Some(text) => text.trim().parse::<u8>().ok().filter(|size| (2..=72).contains(size))?,
                None => 5,
            });
            continue;
        }
        return None;
    }
    default_shape(marker, &marker_scope)?;
    let shape = match attribute(symbol, &symbol_scope, "val")? {
        "none" => return Some(None),
        "circle" => MarkerShape::Circle,
        "square" => MarkerShape::Square,
        "diamond" => MarkerShape::Diamond,
        "triangle" => MarkerShape::Triangle,
        _ => return None,
    };
    Some(Some(LineMarker { shape, size: size.unwrap_or(5) }))
}

fn cached_values(root: &XmlNode) -> Option<(ChartKind, Vec<f64>, Option<Vec<f64>>, Vec<Vec<f64>>, Option<CategoryCache>, Vec<Option<String>>, Vec<Option<LineMarker>>, AxisProjection, bool, bool, Vec<Vec<f64>>)> {
    let root_scope = checked_scope(&[], root)?;
    if !element_matches(root, &root_scope, &CHART_NS, "chartSpace").ok()? { return None; }
    let (chart, scope) = bounded_child(root, &root_scope, &CHART_NS, "chart")?;
    let (plot, scope) = bounded_child(chart, &scope, &CHART_NS, "plotArea")?;
    if children(plot).len() > MAX_CHILDREN { return None; }
    let mut supported = None;
    for node in children(plot) {
        let next = checked_scope(&scope, node)?;
        if let XmlNode::Element { name, .. } = node {
            let (namespace, local) = expanded_element_name(name, &next).ok()?;
            if CHART_NS.contains(&namespace.as_str()) && local.ends_with("Chart") {
                let kind = match local.as_str() { "barChart" => ChartKind::Columns, "lineChart" => ChartKind::Line, "areaChart" => ChartKind::Area, "scatterChart" => ChartKind::Scatter, "pieChart" => ChartKind::Pie, "doughnutChart" => ChartKind::Doughnut(10), _ => return None };
                if supported.replace((kind, node, next)).is_some() { return None; }
            }
        }
    }
    let axis_projection = match supported.as_ref().map(|(kind, _, _)| kind) {
        Some(ChartKind::Area | ChartKind::Line) => area_axes_supported(plot, &scope, false)?,
        Some(ChartKind::Columns) => area_axes_supported(plot, &scope, true)?,
        _ => AxisProjection::default(),
    };
    if let Some((ChartKind::Scatter, scatter, scatter_scope)) = supported.as_ref() { scatter_axes_supported(plot, &scope, scatter, scatter_scope)?; }
    let area = plot;
    let area_scope = scope.clone();
    let (mut kind, plot, scope) = supported?;
    if children(plot).len() > MAX_CHILDREN { return None; }
    if matches!(kind, ChartKind::Columns) {
        let (direction, direction_scope) = bounded_child(plot, &scope, &CHART_NS, "barDir")?;
        kind = match attribute(direction, &direction_scope, "val")? { "col" => ChartKind::Columns, "bar" => ChartKind::Bars, _ => return None };
    }
    if matches!(kind, ChartKind::Area) {
        let mut grouping = false;
        for node in children(plot) {
            let next = checked_scope(&scope, node)?;
            if !element_matches(node, &next, &CHART_NS, "grouping").ok()? { continue; }
            if grouping || !matches!(attribute_value(node, &next, &[""], "val").ok()?, None | Some("standard")) { return None; }
            grouping = true;
        }
    } else if let Some((grouping, grouping_scope)) = bounded_child(plot, &scope, &CHART_NS, "grouping") {
        let expected = match kind { ChartKind::Columns | ChartKind::Bars => "clustered", ChartKind::Line => "standard", ChartKind::Area | ChartKind::Scatter | ChartKind::Pie | ChartKind::Doughnut(_) => return None };
        if attribute(grouping, &grouping_scope, "val") != Some(expected) { return None; }
    }
    if matches!(kind, ChartKind::Columns | ChartKind::Bars) {
        for (name, expected) in [("gapWidth", "150"), ("overlap", "0")] {
            let mut seen = false;
            for setting in children(plot) {
                let setting_scope = checked_scope(&scope, setting)?;
                if !element_matches(setting, &setting_scope, &CHART_NS, name).ok()? { continue; }
                if seen || attribute(setting, &setting_scope, "val") != Some(expected) { return None; }
                seen = true;
            }
        }
        for name in ["serLines", "gapDepth", "shape"] {
            if bounded_child(plot, &scope, &CHART_NS, name).is_some() { return None; }
        }
    }
    if matches!(kind, ChartKind::Pie | ChartKind::Doughnut(_)) {
        if let Some((angle, angle_scope)) = bounded_child(plot, &scope, &CHART_NS, "firstSliceAng") {
            if !matches!(attribute(angle, &angle_scope, "val"), Some("0" | "360")) { return None; }
        }
    }
    if matches!(kind, ChartKind::Doughnut(_)) {
        let mut hole = None;
        for node in children(plot) {
            let next = checked_scope(&scope, node)?;
            if !element_matches(node, &next, &CHART_NS, "holeSize").ok()? { continue; }
            let size = pie_geometry::hole_size(attribute_value(node, &next, &[""], "val").ok()?)?;
            if hole.replace(size).is_some() { return None; }
        }
        kind = ChartKind::Doughnut(hole.unwrap_or(10));
    }
    let mut series = Vec::new();
    for node in children(plot) {
        let next = checked_scope(&scope, node)?;
        if !element_matches(node, &next, &CHART_NS, "ser").ok()? { continue; }
        if series.len() == if matches!(kind, ChartKind::Line | ChartKind::Columns | ChartKind::Bars | ChartKind::Scatter) { MAX_CARTESIAN_SERIES } else { 1 } { return None; }
        series.push((node, next));
    }
    let (series_node, series_scope) = series.first()?;
    let (scatter_lines, scatter_markers) = if matches!(kind, ChartKind::Scatter) { scatter_series_supported(plot, &scope, series_node, &series_scope)? } else { (false, false) };
    if matches!(kind, ChartKind::Area) {
        if let Some((properties, properties_scope)) = bounded_child(series_node, &series_scope, &CHART_NS, "spPr") {
            if children(properties).len() > MAX_CHILDREN || bounded_child(properties, &properties_scope, &MAIN_NS, "noFill").is_some() { return None; }
        }
    }
    if matches!(kind, ChartKind::Pie | ChartKind::Doughnut(_)) && (bounded_child(series_node, &series_scope, &CHART_NS, "explosion").is_some() || bounded_child(series_node, &series_scope, &CHART_NS, "dPt").is_some()) { return None; }
    let values = numeric_cache(series_node, &series_scope, if matches!(kind, ChartKind::Scatter) { "yVal" } else { "val" })?;
    let x_values = if matches!(kind, ChartKind::Scatter) {
        let x = numeric_cache(series_node, &series_scope, "xVal")?;
        if x.len() != values.len() { return None; }
        Some(x)
    } else { None };
    if (matches!(kind, ChartKind::Area) || scatter_lines) && values.len() < 2 { return None; }
    if matches!(kind, ChartKind::Bars) && values.len() > 12 { return None; }
    if matches!(kind, ChartKind::Pie | ChartKind::Doughnut(_)) && (values.iter().any(|value| *value < 0.0) || !values.iter().any(|value| *value > 0.0)) { return None; }
    let categories = if matches!(kind, ChartKind::Columns | ChartKind::Bars | ChartKind::Line) {
        let first = category_cache(series_node, series_scope)?;
        if first.as_ref().is_some_and(|categories| categories.labels.len() != values.len()) { return None; }
        for (node, node_scope) in series.iter().skip(1) {
            if category_cache(node, node_scope)? != first { return None; }
        }
        first
    } else { None };
    if axis_projection.reversed || axis_projection.bounds.is_some() {
        if categories.is_some() && !matches!(kind, ChartKind::Bars) { return None; }
        if let Some((low, high)) = axis_projection.bounds { if values.iter().any(|value| *value < low || *value > high) { return None; } }
        cartesian_axes_supported(area, &area_scope, plot, &scope)?;
    }
    let mut additional_series = Vec::new();
    let mut additional_x_values = Vec::new();
    if matches!(kind, ChartKind::Scatter) {
        for (index, (node, node_scope)) in series.iter().enumerate() {
            if let Some((order, order_scope)) = bounded_child(node, node_scope, &CHART_NS, "order") {
                if attribute(order, &order_scope, "val")?.parse::<usize>().ok()? != index { return None; }
            }
            if index == 0 { continue; }
            if scatter_series_supported(plot, &scope, node, node_scope)? != (scatter_lines, scatter_markers) { return None; }
            let x = numeric_cache(node, node_scope, "xVal")?;
            let y = numeric_cache(node, node_scope, "yVal")?;
            if x.len() != y.len() || (scatter_lines && x.len() < 2) { return None; }
            additional_x_values.push(x);
            additional_series.push(y);
        }
    } else if series.len() > 1 || categories.is_some() || matches!(kind, ChartKind::Bars) {
        if matches!(kind, ChartKind::Line) && values.len() < 2 { return None; }
        cartesian_axes_supported(area, &area_scope, plot, &scope)?;
        if categories.is_some() {
            for axis in children(area) {
                let axis_scope = checked_scope(&area_scope, axis)?;
                if (element_matches(axis, &axis_scope, &CHART_NS, "catAx").ok()? || element_matches(axis, &axis_scope, &CHART_NS, "valAx").ok()?) && bounded_child(axis, &axis_scope, &CHART_NS, "numFmt").is_some() { return None; }
            }
        }
        if matches!(kind, ChartKind::Columns | ChartKind::Bars) {
            let (grouping, grouping_scope) = unique_child(plot, &scope, "grouping")?;
            if attribute(grouping, &grouping_scope, "val") != Some("clustered") { return None; }
        }
        for name in ["dLbls", "varyColors", "smooth", "marker", "dropLines", "hiLowLines", "upDownBars", "extLst"] {
            if bounded_child(plot, &scope, &CHART_NS, name).is_some() { return None; }
        }
        for (index, (node, node_scope)) in series.iter().enumerate() {
            if let Some((order, order_scope)) = bounded_child(node, node_scope, &CHART_NS, "order") {
                if attribute(order, &order_scope, "val")?.parse::<usize>().ok()? != index { return None; }
            }
            for name in ["dPt", "dLbls", "errBars", "trendline", "smooth", "extLst"] {
                if bounded_child(node, node_scope, &CHART_NS, name).is_some() { return None; }
            }
            default_shape(node, node_scope)?;
            if !matches!(kind, ChartKind::Line) {
                for name in ["marker", "invertIfNegative", "pictureOptions", "shape"] {
                    if bounded_child(node, node_scope, &CHART_NS, name).is_some() { return None; }
                }
            }
        }
        for (node, node_scope) in series.iter().skip(1) {
            let next = numeric_cache(node, node_scope, "val")?;
            if next.len() != values.len() { return None; }
            additional_series.push(next);
        }
    }
    if let Some((low, high)) = axis_projection.bounds {
        if additional_series.iter().flatten().any(|value| *value < low || *value > high) { return None; }
    }
    let line_markers = if matches!(kind, ChartKind::Line) {
        if bounded_child(plot, &scope, &CHART_NS, "marker").is_some() { return None; }
        let markers = series.iter().map(|(node, scope)| line_marker(node, scope)).collect::<Option<Vec<_>>>()?;
        if values.len() < 2 && markers[0].is_none() { return None; }
        markers
    } else { Vec::new() };
    let titles = if series.len() > 1 { series.iter().map(|(node, scope)| series_title(node, scope)).collect::<Option<Vec<_>>>()? } else { vec![series_title(series[0].0, &series[0].1).unwrap_or(None)] };
    Some((kind, values, x_values, additional_series, categories, titles, line_markers, axis_projection, scatter_lines, scatter_markers, additional_x_values))
}

fn anchored_source<'a>(document: &'a XlsxSnapshot, drawing_path: &str, anchor: &XmlNode, scope: &[(String, String)]) -> Option<(u32, u32, &'a XmlNode)> {
    let (from, from_scope) = bounded_child(anchor, scope, &DRAWING_NS, "from")?;
    if children(from).len() > MAX_CHILDREN { return None; }
    let column = anchor_number(from, &from_scope, "col")?;
    let row = anchor_number(from, &from_scope, "row")?.checked_add(1)?;
    if column > XLSX_MAX_COLUMN || row > XLSX_MAX_ROW { return None; }
    let (frame, scope) = bounded_child(anchor, scope, &DRAWING_NS, "graphicFrame")?;
    let (graphic, scope) = bounded_child(frame, &scope, &MAIN_NS, "graphic")?;
    let (data, scope) = bounded_child(graphic, &scope, &MAIN_NS, "graphicData")?;
    let (chart, scope) = bounded_child(data, &scope, &CHART_NS, "chart")?;
    let id = attribute_value(chart, &scope, &REL_NS, "id").ok().flatten()?;
    let all_relations = document.opc.relationships_for(drawing_path);
    if all_relations.len() > MAX_CHILDREN { return None; }
    let mut relations = all_relations.iter().filter(|relation| relation.id == id && CHART_REL.contains(&relation.rel_type.as_str()) && relation.target_mode == OpcTargetMode::Internal);
    let relation = relations.next()?;
    if relations.next().is_some() || relation.target.len() > 1024 { return None; }
    let target = resolve_relationship_target(drawing_path, &relation.target);
    if target.len() > 1024 { return None; }
    let root = document.xml_part(&target)?.document.root.as_ref()?;
    Some((row, column, root))
}

fn chart_from_source(row: u32, column: u32, root: &XmlNode) -> Option<Chart> {
    let (kind, values, x_values, additional_series, categories, titles, line_markers, axis_projection, scatter_lines, scatter_markers, additional_x_values) = cached_values(root)?;
    let chart = Chart { row, column, title: chart_title(root), kind, values, x_values, additional_x_values, additional_series, categories, titles, line_markers, reversed_value_axis: axis_projection.reversed, value_axis_bounds: axis_projection.bounds, scatter_lines, scatter_markers };
    if (!matches!(chart.title, ChartTitle::Absent) || chart.categories.is_some() || chart.titles.iter().any(Option::is_some) || chart.scatter_lines || (matches!(chart.kind, ChartKind::Scatter) && !chart.additional_series.is_empty()) || matches!(chart.kind, ChartKind::Bars)) && [Locale::En, Locale::De].into_iter().any(|locale| [true, false].into_iter().any(|displayed| super::UiText::try_from_str(&caption(&chart, locale, displayed)).is_none())) { return None; }
    Some(chart)
}

/// 🧭 Finds the first supported chart in a bounded drawing scan.
pub fn chart(document: &XlsxSnapshot, sheet: &PreparedWorksheet<'_>) -> Option<Chart> {
    if children(sheet.source().1).len() > MAX_CHILDREN { return None; }
    let (path, root) = chart_drawing(document, sheet)?;
    let root_scope = checked_scope(&[], root)?;
    children(root).iter().take(MAX_ANCHORS).find_map(|anchor| {
        let scope = checked_scope(&root_scope, anchor)?;
        if !["oneCellAnchor", "twoCellAnchor"].iter().any(|name| element_matches(anchor, &scope, &DRAWING_NS, name).unwrap_or(false)) { return None; }
        let (row, column, root) = anchored_source(document, &path, anchor, &scope)?;
        chart_from_source(row, column, root)
    })
}

/// 📍 An authored chart anchor and its available title.
pub struct ChartAnchor { pub row: u32, pub column: u32, pub title: ChartTitle }

fn incomplete_points(cache: &XmlNode, scope: &[(String, String)]) -> Option<bool> {
    if children(cache).len() > MAX_POINTS + 8 { return None; }
    let (count, count_scope) = unique_child(cache, scope, "ptCount")?;
    let count = attribute(count, &count_scope, "val")?.parse::<usize>().ok()?;
    if count > MAX_POINTS { return None; }
    let mut seen = [false; MAX_POINTS];
    let mut incomplete = count == 0;
    for node in children(cache) {
        let next = checked_scope(scope, node)?;
        if !element_matches(node, &next, &CHART_NS, "pt").ok()? { continue; }
        let index = attribute(node, &next, "idx")?.parse::<usize>().ok()?;
        if index >= count || seen[index] { return None; }
        seen[index] = true;
        if children(node).len() > MAX_CHILDREN { return None; }
        if bounded_child(node, &next, &CHART_NS, "v").is_none() { incomplete = true; continue; }
        let (value, _) = unique_child(node, &next, "v")?;
        match children(value) {
            [] => incomplete = true,
            [XmlNode::Text { text }] | [XmlNode::CData { text }] if text.trim().is_empty() => incomplete = true,
            [XmlNode::Text { text }] | [XmlNode::CData { text }] if text.len() <= 1024 => {},
            _ => return None,
        }
    }
    Some(incomplete || seen[..count].iter().any(|seen| !seen))
}

fn reference_missing_cache(value: &XmlNode, scope: &[(String, String)], name: &str, cache_name: &str) -> Option<bool> {
    let (reference, scope) = unique_child(value, scope, name)?;
    if bounded_child(reference, &scope, &CHART_NS, cache_name).is_some() {
        let (cache, cache_scope) = unique_child(reference, &scope, cache_name)?;
        return incomplete_points(cache, &cache_scope);
    }
    let (formula, _) = unique_child(reference, &scope, "f")?;
    match children(formula) {
        [XmlNode::Text { text }] | [XmlNode::CData { text }] if !text.trim().is_empty() && text.len() <= 1024 => Some(true),
        _ => None,
    }
}

fn incomplete_chart_cache(root: &XmlNode) -> Option<bool> {
    let scope = checked_scope(&[], root)?;
    if !element_matches(root, &scope, &CHART_NS, "chartSpace").ok()? { return None; }
    let (chart, scope) = unique_child(root, &scope, "chart")?;
    let (area, scope) = unique_child(chart, &scope, "plotArea")?;
    if children(area).len() > MAX_CHILDREN { return None; }
    let mut group = None;
    for node in children(area) {
        let next = checked_scope(&scope, node)?;
        let XmlNode::Element { name, .. } = node else { continue };
        let (namespace, local) = expanded_element_name(name, &next).ok()?;
        if !CHART_NS.contains(&namespace.as_str()) || !local.ends_with("Chart") { continue; }
        if !matches!(local.as_str(), "barChart" | "lineChart" | "areaChart" | "scatterChart" | "pieChart" | "doughnutChart") || group.replace((node, next, local)).is_some() { return None; }
    }
    let (group, scope, kind) = group?;
    if children(group).len() > MAX_CHILDREN { return None; }
    let mut count = 0;
    let mut missing = false;
    for series in children(group) {
        let next = checked_scope(&scope, series)?;
        if !element_matches(series, &next, &CHART_NS, "ser").ok()? { continue; }
        count += 1;
        if count > MAX_CARTESIAN_SERIES { return None; }
        let slots: &[&str] = if kind == "scatterChart" { &["xVal", "yVal"] } else { &["val"] };
        for slot in slots {
            let (value, value_scope) = unique_child(series, &next, slot)?;
            missing |= reference_missing_cache(value, &value_scope, "numRef", "numCache")?;
        }
        if bounded_child(series, &next, &CHART_NS, "cat").is_some() {
            let (category, category_scope) = unique_child(series, &next, "cat")?;
            let strings = bounded_child(category, &category_scope, &CHART_NS, "strRef").is_some();
            let numbers = bounded_child(category, &category_scope, &CHART_NS, "numRef").is_some();
            if strings == numbers { return None; }
            missing |= if strings { reference_missing_cache(category, &category_scope, "strRef", "strCache")? } else { reference_missing_cache(category, &category_scope, "numRef", "numCache")? };
        }
    }
    (count > 0).then_some(missing)
}

/// 🔎️ Finds a bounded internal chart reference with missing cached data.
pub fn uncached_chart(document: &XlsxSnapshot, sheet: &PreparedWorksheet<'_>) -> Option<ChartAnchor> {
    if children(sheet.source().1).len() > MAX_CHILDREN { return None; }
    let (path, root) = chart_drawing(document, sheet)?;
    let root_scope = checked_scope(&[], root)?;
    children(root).iter().take(MAX_ANCHORS).find_map(|anchor| {
        let scope = checked_scope(&root_scope, anchor)?;
        if !["oneCellAnchor", "twoCellAnchor"].iter().any(|name| element_matches(anchor, &scope, &DRAWING_NS, name).unwrap_or(false)) { return None; }
        let (row, column, root) = anchored_source(document, &path, anchor, &scope)?;
        incomplete_chart_cache(root)?.then_some(ChartAnchor { row, column, title: chart_title(root) })
    })
}

/// 🖼️ A cached chart or an authored anchor whose preview is unavailable.
pub enum ChartPreview { Cached(Chart), Uncached(ChartAnchor), Unsupported(ChartAnchor) }

/// 📦️ A bounded chart sequence and an indication of further recognized charts.
#[derive(Default)]
pub struct ChartPreviews { pub items: Vec<ChartPreview>, pub more: bool, pub scan_truncated: bool }

/// 🧭️ Collects at most four recognizable chart previews in drawing order.
pub fn previews(document: &XlsxSnapshot, sheet: &PreparedWorksheet<'_>) -> ChartPreviews {
    if children(sheet.source().1).len() > MAX_CHILDREN { return ChartPreviews::default(); }
    let Some((path, root)) = chart_drawing(document, sheet) else { return ChartPreviews::default() };
    let Some(root_scope) = checked_scope(&[], root) else { return ChartPreviews::default() };
    let mut candidates = children(root).iter().take(MAX_ANCHORS).filter_map(|anchor| {
        let scope = checked_scope(&root_scope, anchor)?;
        if !["oneCellAnchor", "twoCellAnchor"].iter().any(|name| element_matches(anchor, &scope, &DRAWING_NS, name).unwrap_or(false)) { return None; }
        let (row, column, root) = anchored_source(document, &path, anchor, &scope)?;
        if let Some(chart) = chart_from_source(row, column, root) { return Some(ChartPreview::Cached(chart)); }
        let scope = checked_scope(&[], root)?;
        if element_matches(root, &scope, &CHART_NS, "chartSpace") != Ok(true) { return None; }
        let anchor = ChartAnchor { row, column, title: chart_title(root) };
        Some(if incomplete_chart_cache(root) == Some(true) { ChartPreview::Uncached(anchor) } else { ChartPreview::Unsupported(anchor) })
    });
    let items = candidates.by_ref().take(4).collect();
    let more = candidates.next().is_some();
    ChartPreviews { items, more, scan_truncated: children(root).len() > MAX_ANCHORS }
}

/// 🗣 Reports that cached chart data is incomplete without evaluating references.
pub fn uncached_caption(chart: &ChartAnchor, locale: Locale) -> String {
    let address = format!("{}{}", column_letter(chart.column), chart.row);
    let kind = titled_kind(if locale == Locale::De { "Diagramm" } else { "Chart" }, &chart.title, locale);
    match locale {
        Locale::En => format!("{kind} at {address} — cached data incomplete; preview unavailable"),
        Locale::De => format!("{kind} bei {address} — gespeicherte Daten unvollständig; Vorschau nicht verfügbar"),
    }
}

/// 🗣 Reports the authored chart location when the layout cannot be previewed.
pub fn unsupported_caption(chart: &ChartAnchor, locale: Locale) -> String {
    let address = format!("{}{}", column_letter(chart.column), chart.row);
    let kind = titled_kind(if locale == Locale::De { "Diagramm" } else { "Chart" }, &chart.title, locale);
    match locale {
        Locale::En => format!("{kind} at {address} — preview unavailable"),
        Locale::De => format!("{kind} bei {address} — Vorschau nicht verfügbar"),
    }
}

/// 🖼 Draws admitted geometry and escaped, clipped category labels.
pub fn svg(chart: &Chart, locale: Locale) -> String {
    if matches!(chart.kind, ChartKind::Scatter) {
        let mut result = String::from("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"320\" height=\"160\" viewBox=\"0 0 320 160\"><rect width=\"320\" height=\"160\" fill=\"white\"/>");
        let mut pairs = vec![(chart.x_values.as_deref().unwrap_or(&[]), chart.values.as_slice())];
        pairs.extend(chart.additional_x_values.iter().zip(&chart.additional_series).map(|(x, y)| (x.as_slice(), y.as_slice())));
        cartesian_geometry::scatter(&mut result, &pairs, chart.scatter_lines, chart.scatter_markers);
        if pairs.len() > 1 { cartesian_geometry::scatter_legend(&mut result, &legend_labels(chart, locale), chart.scatter_lines, chart.scatter_markers); }
        result.push_str("</svg>");
        return result;
    }
    if matches!(chart.kind, ChartKind::Pie | ChartKind::Doughnut(_)) {
        let mut result = String::from("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"320\" height=\"160\" viewBox=\"0 0 320 160\"><rect width=\"320\" height=\"160\" fill=\"white\"/>");
        match chart.kind {
            ChartKind::Doughnut(hole) => pie_geometry::render_doughnut(&mut result, &chart.values, hole),
            _ => pie_geometry::render(&mut result, &chart.values),
        }
        result.push_str("</svg>");
        return result;
    }
    let all_values: Vec<_> = chart.values.iter().chain(chart.additional_series.iter().flatten()).copied().collect();
    let scale = match chart.value_axis_bounds { Some((low, high)) => cartesian_geometry::Scale::bounds(low, high), None => cartesian_geometry::Scale::new(&all_values) };
    if matches!(chart.kind, ChartKind::Bars) {
        let x = |value: f64| if chart.reversed_value_axis { 400.0 - scale.x(value) } else { scale.x(value) };
        let baseline = x(0.0);
        let mut result = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"320\" height=\"160\" viewBox=\"0 0 320 160\"><rect width=\"320\" height=\"160\" fill=\"white\"/><path d=\"M{baseline:.3} 20V140\" stroke=\"#333\"/>");
        let step = 120.0 / chart.values.len() as f64;
        let count = chart.additional_series.len() + 1;
        let group = step * count as f64 / (count as f64 + 1.5);
        let height = group / count as f64;
        for (series, values) in std::iter::once(&chart.values).chain(&chart.additional_series).enumerate() {
            for (index, value) in values.iter().enumerate() {
                let y = 140.0 - step * (index + 1) as f64 + (step - group) / 2.0 + height * (count - series - 1) as f64;
                let left = x(*value).min(baseline);
                let width = (x(*value) - baseline).abs();
                let color = cartesian_geometry::SERIES_COLORS[series];
                result.push_str(&format!("<rect x=\"{left:.3}\" y=\"{y:.3}\" width=\"{width:.3}\" height=\"{height:.3}\" fill=\"{color}\"/>"));
            }
        }
        if count > 1 { cartesian_geometry::series_legend(&mut result, &legend_labels(chart, locale), false); }
        if let Some(categories) = &chart.categories {
            let labels = categories.labels.iter().map(|label| localized_category(categories.numeric, label, locale)).collect::<Vec<_>>();
            cartesian_geometry::bar_category_labels(&mut result, &labels);
        }
        result.push_str("</svg>");
        return result;
    }
    let largest_marker = chart.line_markers.iter().flatten().map(|marker| marker.size).max().unwrap_or(5) as f64;
    let marker_scale = 0.6_f64.min(18.0 / largest_marker);
    let largest_radius = largest_marker * marker_scale;
    let top = 20.0_f64.max(16.0 + largest_radius);
    let bottom = 140.0_f64.min(149.0 - largest_radius);
    let y = |value: f64| {
        let authored = scale.y(value);
        let y = if chart.reversed_value_axis { 160.0 - authored } else { authored };
        top + (y - 20.0) / 120.0 * (bottom - top)
    };
    let baseline = y(0.0);
    let mut result = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"320\" height=\"160\" viewBox=\"0 0 320 160\"><rect width=\"320\" height=\"160\" fill=\"white\"/><path d=\"M20 {baseline:.3}H300\" stroke=\"#333\"/>");
    match chart.kind {
        ChartKind::Columns => {
            let count = chart.additional_series.len() + 1;
            for (index, values) in std::iter::once(&chart.values).chain(&chart.additional_series).enumerate() {
                column_geometry(&mut result, values, baseline, y, index, count);
            }
        },
        ChartKind::Line => {
            for (index, values) in std::iter::once(&chart.values).chain(&chart.additional_series).enumerate() {
                let marker = chart.line_markers.get(index).copied().flatten()
                    .map(|marker| (marker.shape, marker.size as f64 * marker_scale));
                line_geometry(&mut result, values, y, cartesian_geometry::SERIES_COLORS[index], cartesian_geometry::SERIES_DASHES[index], marker);
            }
        },
        ChartKind::Area => cartesian_geometry::area(&mut result, &chart.values, scale),
        ChartKind::Bars | ChartKind::Scatter | ChartKind::Pie | ChartKind::Doughnut(_) => unreachable!(),
    }
    if !chart.additional_series.is_empty() {
        cartesian_geometry::series_legend(&mut result, &legend_labels(chart, locale), matches!(chart.kind, ChartKind::Line));
    }
    if let Some(categories) = &chart.categories {
        let labels = categories.labels.iter().map(|label| localized_category(categories.numeric, label, locale)).collect::<Vec<_>>();
        cartesian_geometry::category_labels(&mut result, &labels, matches!(chart.kind, ChartKind::Columns));
    }
    result.push_str("</svg>");
    result
}

fn legend_labels(chart: &Chart, locale: Locale) -> Vec<String> {
    (0..chart.additional_series.len() + 1).map(|index| match chart.titles.get(index).and_then(Option::as_deref) {
        Some(title) => format!("{}: {title}", index + 1),
        None => format!("{} {}", if locale == Locale::De { "Reihe" } else { "Series" }, index + 1),
    }).collect()
}

fn column_geometry(result: &mut String, values: &[f64], baseline: f64, y: impl Fn(f64) -> f64, series: usize, series_count: usize) {
    let step = 280.0 / values.len() as f64;
    for (index, value) in values.iter().enumerate() {
        let top = y(*value).min(baseline);
        let height = (y(*value) - baseline).abs();
        let group = step * series_count as f64 / (series_count as f64 + 1.5);
        let width = group / series_count as f64;
        let x = 20.0 + step * index as f64 + (step - group) / 2.0 + width * series as f64;
        let color = cartesian_geometry::SERIES_COLORS[series];
        result.push_str(&format!("<rect x=\"{x:.3}\" y=\"{top:.3}\" width=\"{width:.3}\" height=\"{height:.3}\" fill=\"{color}\"/>"));
    }
}

fn line_geometry(result: &mut String, values: &[f64], y: impl Fn(f64) -> f64, color: &str, dash: &str, marker: Option<(MarkerShape, f64)>) {
    use std::fmt::Write;
    let last = values.len().saturating_sub(1);
    let coordinates = |(index, value): (usize, &f64)| {
        let x = cartesian_geometry::x(index, values.len());
        (x, y(*value))
    };
    if last > 0 {
        result.push_str("<polyline points=\"");
        for (x, y) in values.iter().enumerate().map(coordinates) {
            write!(result, "{x:.3},{y:.3} ").expect("writing to a String succeeds");
        }
        write!(result, "\" fill=\"none\" stroke=\"{color}\" stroke-width=\"2\"").expect("writing to a String succeeds");
        if !dash.is_empty() { write!(result, " stroke-dasharray=\"{dash}\"").expect("writing to a String succeeds"); }
        result.push_str("/>");
    }
    let Some((shape, radius)) = marker else { return; };
    for (x, y) in values.iter().enumerate().map(coordinates) {
        let (left, right, top, bottom) = (x - radius, x + radius, y - radius, y + radius);
        match shape {
            MarkerShape::Circle => write!(result, "<circle cx=\"{x:.3}\" cy=\"{y:.3}\" r=\"{radius}\" fill=\"{color}\"/>"),
            MarkerShape::Square => write!(result, "<rect x=\"{left:.3}\" y=\"{top:.3}\" width=\"{:.3}\" height=\"{:.3}\" fill=\"{color}\"/>", 2.0 * radius, 2.0 * radius),
            MarkerShape::Diamond => write!(result, "<polygon points=\"{x:.3},{top:.3} {right:.3},{y:.3} {x:.3},{bottom:.3} {left:.3},{y:.3}\" fill=\"{color}\"/>"),
            MarkerShape::Triangle => write!(result, "<polygon points=\"{x:.3},{top:.3} {right:.3},{bottom:.3} {left:.3},{bottom:.3}\" fill=\"{color}\"/>"),
        }.expect("writing to a String succeeds");
    }
}

fn localized_category(numeric: bool, label: &str, locale: Locale) -> String {
    if numeric && locale == Locale::De { label.replace('.', ",") } else { label.to_owned() }
}

/// 🗣 Identifies the chart and its possibly stale cached values without authored markup.
pub fn caption(chart: &Chart, locale: Locale, displayed: bool) -> String {
    let format_value = |value: &f64| {
        let text = if *value != 0.0 && (value.abs() >= 1e12 || value.abs() < 1e-6) { format!("{value:e}") } else { value.to_string() };
        if locale == Locale::De { text.replace('.', ",") } else { text }
    };
    let format_series = |values: &[f64]| values.iter().enumerate().map(|(index, value)| {
        if let Some(categories) = chart.categories.as_ref() {
            let category = categories.labels.get(index).map(String::as_str).unwrap_or("");
            let localized = localized_category(categories.numeric, category, locale);
            format!("{localized:?} = {}", format_value(value))
        } else { format_value(value) }
    }).collect::<Vec<_>>().join("; ");
    let values = if matches!(chart.kind, ChartKind::Scatter) {
        chart.x_values.as_deref().unwrap_or(&[]).iter().zip(&chart.values).map(|(x, y)| format!("({}; {})", format_value(x), format_value(y))).collect::<Vec<_>>().join("; ")
    } else { format_series(&chart.values) };
    let address = format!("{}{}", column_letter(chart.column), chart.row);
    let kind = match (chart.kind, locale) {
        (ChartKind::Bars, Locale::En) if chart.reversed_value_axis => "Bar chart (reversed value axis)",
        (ChartKind::Bars, Locale::De) if chart.reversed_value_axis => "Balkendiagramm (umgekehrte Wertachse)",
        (ChartKind::Bars, Locale::En) => "Bar chart",
        (ChartKind::Bars, Locale::De) => "Balkendiagramm",
        (ChartKind::Columns, Locale::En) => "Column chart",
        (ChartKind::Columns, Locale::De) => "Säulendiagramm",
        (ChartKind::Line, Locale::En) => "Line chart",
        (ChartKind::Line, Locale::De) => "Liniendiagramm",
        (ChartKind::Area, Locale::En) => "Area chart",
        (ChartKind::Area, Locale::De) => "Flächendiagramm",
        (ChartKind::Scatter, Locale::En) if chart.scatter_lines => "Scatter chart with connecting lines",
        (ChartKind::Scatter, Locale::De) if chart.scatter_lines => "Punktdiagramm mit Verbindungslinien",
        (ChartKind::Scatter, Locale::En) => "Scatter chart",
        (ChartKind::Scatter, Locale::De) => "Punktdiagramm",
        (ChartKind::Pie, Locale::En) => "Pie chart",
        (ChartKind::Pie, Locale::De) => "Kreisdiagramm",
        (ChartKind::Doughnut(_), Locale::En) => "Doughnut chart",
        (ChartKind::Doughnut(_), Locale::De) => "Ringdiagramm",
    };
    let mut kind = titled_kind(kind, &chart.title, locale);
    if chart.additional_series.is_empty() {
        if let Some(title) = chart.titles.first().and_then(Option::as_deref) {
            kind.push_str(&format!(" — {} “{title}”", if locale == Locale::De { "Reihe" } else { "series" }));
        }
    }
    if matches!(chart.kind, ChartKind::Scatter) && !chart.additional_series.is_empty() {
        let xs = chart.x_values.iter().chain(&chart.additional_x_values);
        let ys = std::iter::once(&chart.values).chain(&chart.additional_series);
        let pairs = xs.zip(ys).enumerate().map(|(index, (x, y))| {
            let label = if locale == Locale::De { "Reihe" } else { "Series" };
            let appearance = match (locale, chart.scatter_lines) {
                (Locale::En, true) => ["blue, solid", "red, dashed", "green, dotted", "purple, dash-dot"][index],
                (Locale::De, true) => ["blau, durchgezogen", "rot, gestrichelt", "grün, gepunktet", "violett, strichpunktiert"][index],
                (Locale::En, false) => ["blue", "red", "green", "purple"][index],
                (Locale::De, false) => ["blau", "rot", "grün", "violett"][index],
            };
            let name = chart.titles.get(index).and_then(Option::as_deref).map_or_else(String::new, |title| format!(" {title:?}"));
            let points = x.iter().zip(y).map(|(x, y)| format!("({}; {})", format_value(x), format_value(y))).collect::<Vec<_>>().join("; ");
            format!("{label} {}{name} ({appearance}): {points}", index + 1)
        }).collect::<Vec<_>>().join(" | ");
        return match (locale, displayed) {
            (Locale::En, true) => format!("{kind} at {address} — cached pairs: {pairs} (may be outdated)"),
            (Locale::En, false) => format!("{kind} at {address} — cached pairs: {pairs} (preview unavailable; may be outdated)"),
            (Locale::De, true) => format!("{kind} bei {address} — gespeicherte Paare: {pairs} (möglicherweise veraltet)"),
            (Locale::De, false) => format!("{kind} bei {address} — gespeicherte Paare: {pairs} (Vorschau nicht verfügbar; möglicherweise veraltet)"),
        };
    }
    if matches!(chart.kind, ChartKind::Scatter) {
        return match (locale, displayed) {
            (Locale::En, true) => format!("{kind} at {address} — cached pairs: {values} (may be outdated)"),
            (Locale::En, false) => format!("{kind} at {address} — cached pairs: {values} (preview unavailable; may be outdated)"),
            (Locale::De, true) => format!("{kind} bei {address} — gespeicherte Paare: {values} (möglicherweise veraltet)"),
            (Locale::De, false) => format!("{kind} bei {address} — gespeicherte Paare: {values} (Vorschau nicht verfügbar; möglicherweise veraltet)"),
        };
    }
    if !chart.additional_series.is_empty() {
        let series = std::iter::once(&chart.values).chain(&chart.additional_series).enumerate().map(|(index, values)| {
            let label = if locale == Locale::De { "Reihe" } else { "Series" };
            let appearance = match (chart.kind, locale) {
                (ChartKind::Columns | ChartKind::Bars, Locale::En) => ["blue", "red", "green", "purple"][index],
                (ChartKind::Columns | ChartKind::Bars, Locale::De) => ["blau", "rot", "grün", "violett"][index],
                (_, Locale::En) => ["blue, solid", "red, dashed", "green, dotted", "purple, dash-dot"][index],
                (_, Locale::De) => ["blau, durchgezogen", "rot, gestrichelt", "grün, gepunktet", "violett, strichpunktiert"][index],
            };
            let name = chart.titles.get(index).and_then(Option::as_deref).map_or_else(String::new, |title| format!(" {title:?}"));
            format!("{label} {}{name} ({appearance}): {}", index + 1, format_series(values))
        }).collect::<Vec<_>>().join(" | ");
        return match (locale, displayed) {
            (Locale::En, true) => format!("{kind} at {address} — cached values: {series} (may be outdated)"),
            (Locale::En, false) => format!("{kind} at {address} — cached values: {series} (preview unavailable; may be outdated)"),
            (Locale::De, true) => format!("{kind} bei {address} — gespeicherte Werte: {series} (möglicherweise veraltet)"),
            (Locale::De, false) => format!("{kind} bei {address} — gespeicherte Werte: {series} (Vorschau nicht verfügbar; möglicherweise veraltet)"),
        };
    }
    match (locale, displayed) {
        (Locale::En, true) => format!("{kind} at {address} — cached values: {values} (may be outdated)"),
        (Locale::En, false) => format!("{kind} at {address} — cached values: {values} (preview unavailable; may be outdated)"),
        (Locale::De, true) => format!("{kind} bei {address} — gespeicherte Werte: {values} (möglicherweise veraltet)"),
        (Locale::De, false) => format!("{kind} bei {address} — gespeicherte Werte: {values} (Vorschau nicht verfügbar; möglicherweise veraltet)"),
    }
}
