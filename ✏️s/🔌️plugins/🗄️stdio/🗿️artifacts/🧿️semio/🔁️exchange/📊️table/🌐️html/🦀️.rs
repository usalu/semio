//! 🌐️ Tables as an HTML page with one `<table>` each; the first row of a table is its header.

use crate::{Cell, ExchangeError, LossKind, Losses, Table};
use semio_s_artifact_stdio_html_snapshot::standards::v5::subsets::any::io::text::snapshot::{parse_html_document, write_html_document};
use semio_s_artifact_stdio_html_snapshot::standards::v5::subsets::any::schema::snapshot::{HtmlAttr, HtmlNode, HtmlSnapshot, STDIO_HTML_DOCUMENT_SCHEMA};

fn element(name: &str, attributes: Vec<HtmlAttr>, children: Vec<HtmlNode>) -> HtmlNode {
    HtmlNode::Element { name: name.to_string(), attributes, children }
}

fn lines(text: &str) -> Vec<HtmlNode> {
    let mut nodes = Vec::new();
    for (index, line) in text.replace("\r\n", "\n").split('\n').enumerate() {
        if index > 0 {
            nodes.push(element("br", Vec::new(), Vec::new()));
        }
        if !line.is_empty() {
            nodes.push(HtmlNode::Text { text: line.to_string() });
        }
    }
    nodes
}

pub(crate) fn write(tables: &[Table], losses: &mut Losses) -> Vec<u8> {
    write_html_document(&page(tables, losses)).into_bytes()
}

/// 📄️ The page snapshot of the tables.
pub fn page(tables: &[Table], losses: &mut Losses) -> HtmlSnapshot {
    let title = tables.first().map(|table| table.name.clone()).unwrap_or_default();
    let body = tables.iter().map(|table| {
        let mut children = Vec::new();
        if !table.name.is_empty() {
            children.push(element("caption", Vec::new(), lines(&table.name)));
        }
        let header = table.columns.iter().map(|column| element("th", vec![HtmlAttr::new("scope", "col")], lines(column))).collect();
        children.push(element("thead", Vec::new(), vec![element("tr", Vec::new(), header)]));
        let rows = table.rows.iter().map(|row| element("tr", Vec::new(), row.iter().map(|cell| {
            if matches!(cell, Cell::Formula { cached: Some(_), .. }) {
                losses.add(LossKind::FormulaFlattened, &table.name);
            }
            element("td", Vec::new(), lines(&cell.text()))
        }).collect())).collect();
        children.push(element("tbody", Vec::new(), rows));
        element("table", Vec::new(), children)
    }).collect();
    let head = element("head", Vec::new(), vec![element("meta", vec![HtmlAttr::new("charset", "utf-8")], Vec::new()), element("title", Vec::new(), lines(&title))]);
    let root = element("html", Vec::new(), vec![head, element("body", Vec::new(), body)]);
    HtmlSnapshot { schema: STDIO_HTML_DOCUMENT_SCHEMA.into(), doctype: Some("DOCTYPE html".into()), root }
}

fn tag(node: &HtmlNode) -> Option<String> {
    match node {
        HtmlNode::Element { name, .. } => Some(name.to_ascii_lowercase()),
        _ => None,
    }
}

fn children(node: &HtmlNode) -> &[HtmlNode] {
    match node {
        HtmlNode::Element { children, .. } => children,
        _ => &[],
    }
}

fn span(node: &HtmlNode, attribute: &str) -> usize {
    let HtmlNode::Element { attributes, .. } = node else { return 1 };
    attributes.iter().find(|candidate| candidate.name.eq_ignore_ascii_case(attribute)).and_then(|found| found.value.as_deref()?.trim().parse::<usize>().ok()).unwrap_or(1).clamp(1, 1000)
}

fn push_text(node: &HtmlNode, out: &mut String) {
    match node {
        HtmlNode::Text { text } => out.push_str(text),
        HtmlNode::Element { name, .. } if name.eq_ignore_ascii_case("br") => out.push('\n'),
        HtmlNode::Element { children, .. } => children.iter().for_each(|child| push_text(child, out)),
        _ => {}
    }
}

fn text_of(node: &HtmlNode) -> String {
    let mut out = String::new();
    push_text(node, &mut out);
    let indented = |text: &str| text.contains('\n') && text.chars().all(char::is_whitespace);
    let start = out.len() - out.trim_start().len();
    let end = out.trim_end().len().max(start);
    let from = if indented(&out[..start]) { start } else { 0 };
    let to = if indented(&out[end..]) { end } else { out.len() };
    out[from..to].to_string()
}

fn rows_of<'a>(table: &'a HtmlNode, rows: &mut Vec<&'a HtmlNode>) {
    for child in children(table) {
        match tag(child).as_deref() {
            Some("tr") => rows.push(child),
            Some("thead" | "tbody" | "tfoot") => rows_of(child, rows),
            _ => {}
        }
    }
}

fn read_table(node: &HtmlNode, losses: &mut Losses) -> Table {
    let name = children(node).iter().find(|child| tag(child).as_deref() == Some("caption")).map(|caption| text_of(caption)).unwrap_or_default();
    let mut rows = Vec::new();
    rows_of(node, &mut rows);
    let mut grid: Vec<Vec<Option<String>>> = vec![Vec::new(); rows.len()];
    for (row_index, row) in rows.iter().enumerate() {
        let mut column = 0;
        for cell in children(row).iter().filter(|cell| matches!(tag(cell).as_deref(), Some("td" | "th"))) {
            while grid[row_index].get(column).is_some_and(Option::is_some) {
                column += 1;
            }
            let (across, down) = (span(cell, "colspan"), span(cell, "rowspan").min(rows.len() - row_index));
            if across > 1 || down > 1 {
                losses.add(LossKind::MergedCellsSplit, &name);
            }
            for below in 0..down {
                let target = &mut grid[row_index + below];
                if target.len() < column + across {
                    target.resize(column + across, None);
                }
                for right in 0..across {
                    target[column + right] = Some(if below == 0 && right == 0 { text_of(cell) } else { String::new() });
                }
            }
            column += across;
        }
    }
    let mut records = grid.into_iter().map(|row| row.into_iter().map(Option::unwrap_or_default).collect::<Vec<_>>());
    let columns = records.next().unwrap_or_default();
    let rows = records.map(|record| record.into_iter().map(|field| if field.is_empty() { Cell::Empty } else { Cell::Text(field) }).collect()).collect();
    crate::align(&Table { name, columns, rows }, losses)
}

fn walk(node: &HtmlNode, tables: &mut Vec<Table>, losses: &mut Losses) {
    match tag(node).as_deref() {
        Some("table") => tables.push(read_table(node, losses)),
        Some("head" | "script" | "style") => {}
        Some(_) => children(node).iter().for_each(|child| walk(child, tables, losses)),
        None => {
            if matches!(node, HtmlNode::Text { text } if !text.trim().is_empty()) {
                losses.add(LossKind::ContentOutsideTables, "");
            }
        }
    }
}

pub(crate) fn read(text: &str, losses: &mut Losses) -> Result<Vec<Table>, ExchangeError> {
    let snapshot = parse_html_document(text).map_err(|error| ExchangeError::new(format!("not readable HTML: {error:?}")))?;
    Ok(tables(&snapshot, losses))
}

/// 🔎️ The tables of a page snapshot.
pub fn tables(snapshot: &HtmlSnapshot, losses: &mut Losses) -> Vec<Table> {
    let mut tables = Vec::new();
    walk(&snapshot.root, &mut tables, losses);
    tables
}
