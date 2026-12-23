//! 📄️ The readable document of an equation: the expression as a LaTeX code block, then the graph and the points as
//! tables. The only equation-specific part of the md, docx, html, pdf and txt conversions.

use crate::exchange::{expression::Term, latex, Loss};
use semio_s_artifact_mathematical_equation_snapshot::standards::v1::subsets::any::schema::snapshot::{EquationCarrierSnapshot, EquationExprSnapshot};
use semio_s_artifact_mathematical_equation_snapshot::{EquationEdge, EquationGeometry, EquationGraph, EquationNode, EquationPoint};
use semio_s_artifact_stdio_exchange_document::{DocBlock, DocRun, DocTableCell, DocTableRow, SemioDocumentSnapshot};

const NODE_HEADER: [&str; 4] = ["Node", "Label", "X", "Y"];
const EDGE_HEADER: [&str; 3] = ["Edge", "Source", "Target"];
const POINT_HEADER: [&str; 2] = ["X", "Y"];
const HEADINGS: [&str; 4] = ["Equation", "Expression", "Graph", "Points"];

/// 📥️ What a source held of an equation; `None` means the source does not speak of it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Held {
    pub graph: Option<EquationGraph>,
    pub geometry: Option<EquationGeometry>,
    pub expression: Option<EquationExprSnapshot>,
    pub losses: Vec<Loss>,
}

fn heading(level: u8, text: &str) -> DocBlock {
    DocBlock::Heading { level, style_id: None, runs: vec![DocRun::plain(text)] }
}

fn table(header: &[&str], rows: impl Iterator<Item = Vec<String>>) -> DocBlock {
    let row = |cells: Vec<String>| DocTableRow { cells: cells.into_iter().map(|text| DocTableCell { blocks: vec![DocBlock::paragraph(text)] }).collect() };
    DocBlock::Table { rows: std::iter::once(row(header.iter().map(ToString::to_string).collect())).chain(rows.map(row)).collect() }
}

/// 📤️ The document of `carrier`, and what the document cannot hold of it.
pub fn to_document(carrier: &EquationCarrierSnapshot) -> (SemioDocumentSnapshot, Vec<Loss>) {
    let mut losses = Vec::new();
    let mut blocks = vec![heading(1, HEADINGS[0]), heading(2, HEADINGS[1])];
    match Term::from_node(&carrier.equation.expr).and_then(|term| latex::write(&term).map(|written| (term, written))) {
        Ok((term, written)) => {
            losses.extend(Loss::expression_drift(&term, latex::read(&written).map(|parsed| parsed.term)));
            losses.extend(Loss::relabelled(&carrier.equation));
            blocks.push(DocBlock::Code { language: Some("latex".into()), text: written });
        }
        Err(error) => losses.push(Loss::expression_omitted(&error)),
    }
    let graph = &carrier.graph;
    blocks.push(heading(2, HEADINGS[2]));
    blocks.push(DocBlock::paragraph(format!("Directed: {}", if graph.directed { "yes" } else { "no" })));
    blocks.push(DocBlock::paragraph(format!("Algorithm: {}", graph.algorithm)));
    if let Some(seed) = &graph.algorithm_seed {
        blocks.push(DocBlock::paragraph(format!("Seed: {seed}")));
    }
    blocks.push(table(&NODE_HEADER, graph.nodes.iter().map(|node| vec![node.id.clone(), node.label.clone(), node.x.to_string(), node.y.to_string()])));
    blocks.push(table(&EDGE_HEADER, graph.edges.iter().map(|edge| vec![edge.id.clone(), edge.source.clone(), edge.target.clone()])));
    blocks.push(heading(2, HEADINGS[3]));
    blocks.push(table(&POINT_HEADER, carrier.geometry.points.iter().map(|point| vec![point.x.to_string(), point.y.to_string()])));
    (SemioDocumentSnapshot { blocks, ..SemioDocumentSnapshot::default() }, losses)
}

/// 🔤️ The plain text of a block tree, one line per paragraph.
fn text_of(blocks: &[DocBlock]) -> String {
    blocks.iter().map(|block| match block {
        DocBlock::Paragraph { runs, .. } | DocBlock::Heading { runs, .. } => runs.iter().map(|run| run.text.as_str()).collect(),
        DocBlock::Code { text, .. } => text.clone(),
        DocBlock::Quote { blocks } => text_of(blocks),
        DocBlock::List { items, .. } => items.iter().map(|item| text_of(&item.blocks)).collect::<Vec<_>>().join("\n"),
        DocBlock::Table { rows } => rows.iter().map(|row| row.cells.iter().map(|cell| text_of(&cell.blocks)).collect::<Vec<_>>().join("\t")).collect::<Vec<_>>().join("\n"),
        DocBlock::Image { .. } | DocBlock::PageBreak => String::new(),
    }).collect::<Vec<_>>().join("\n")
}

fn finite(text: &str) -> Option<f64> {
    text.trim().parse::<f64>().ok().filter(|value| value.is_finite())
}

fn flatten<'a>(blocks: &'a [DocBlock], out: &mut Vec<&'a DocBlock>) {
    for block in blocks {
        match block {
            DocBlock::Quote { blocks } => flatten(blocks, out),
            DocBlock::List { items, .. } => items.iter().for_each(|item| flatten(&item.blocks, out)),
            other => out.push(other),
        }
    }
}

/// 🧱️ Plain text keeps a table as tab-separated lines and a heading as a bare line; both are restored here.
fn restored(blocks: &[&DocBlock]) -> Vec<DocBlock> {
    let mut out: Vec<DocBlock> = Vec::new();
    let mut open = false;
    for block in blocks {
        let line = matches!(block, DocBlock::Paragraph { .. }).then(|| text_of(std::slice::from_ref(*block)));
        match line {
            Some(line) if line.contains('\t') => {
                let row = DocTableRow { cells: line.split('\t').map(|text| DocTableCell { blocks: vec![DocBlock::paragraph(text)] }).collect() };
                match out.last_mut() {
                    Some(DocBlock::Table { rows }) if open => rows.push(row),
                    _ => out.push(DocBlock::Table { rows: vec![row] }),
                }
                open = true;
                continue;
            }
            Some(line) if HEADINGS.contains(&line.trim()) => out.push(heading(2, line.trim())),
            _ => out.push((*block).clone()),
        }
        open = false;
    }
    out
}

/// 📥️ Reads back what [`to_document`] writes; other content is counted as ignored, never guessed at.
pub fn from_document(document: &SemioDocumentSnapshot) -> Held {
    let mut blocks = Vec::new();
    flatten(&document.blocks, &mut blocks);
    let blocks = restored(&blocks);
    let mut held = Held::default();
    let (mut directed, mut algorithm, mut seed, mut nodes, mut edges) = (true, String::from("topo"), None, None, None);
    let (mut ignored, mut invalid_rows, mut after_expression) = (0, 0, false);
    for block in &blocks {
        match block {
            DocBlock::Heading { .. } => {
                let title = text_of(std::slice::from_ref(block));
                after_expression = title.trim() == HEADINGS[1];
                ignored += usize::from(!HEADINGS.contains(&title.trim()));
            }
            DocBlock::Code { language, text } if held.expression.is_none() && language.as_deref().is_none_or(|language| matches!(language, "latex" | "tex" | "math")) => {
                read_expression(text, &mut held);
                after_expression = false;
            }
            DocBlock::Table { rows } => {
                let cells: Vec<Vec<String>> = rows.iter().map(|row| row.cells.iter().map(|cell| text_of(&cell.blocks).trim().to_string()).collect()).collect();
                let header: Vec<&str> = cells.first().map(|row| row.iter().map(String::as_str).collect()).unwrap_or_default();
                let body = cells.iter().skip(1);
                let is = |expected: &[&str]| header.len() == expected.len() && header.iter().zip(expected).all(|(found, expected)| found.eq_ignore_ascii_case(expected));
                if is(&NODE_HEADER) {
                    nodes = Some(body.filter_map(|row| match (row.as_slice(), row.get(2).and_then(|x| finite(x)), row.get(3).and_then(|y| finite(y))) {
                        ([id, label, _, _], Some(x), Some(y)) if !id.is_empty() => Some(EquationNode { id: id.clone(), label: label.clone(), x, y }),
                        _ => { invalid_rows += 1; None }
                    }).collect::<Vec<_>>());
                } else if is(&EDGE_HEADER) {
                    edges = Some(body.filter_map(|row| match row.as_slice() {
                        [id, source, target] if !id.is_empty() => Some(EquationEdge { id: id.clone(), source: source.clone(), target: target.clone() }),
                        _ => { invalid_rows += 1; None }
                    }).collect::<Vec<_>>());
                } else if is(&POINT_HEADER) {
                    held.geometry = Some(EquationGeometry { points: body.filter_map(|row| match (row.first().and_then(|x| finite(x)), row.get(1).and_then(|y| finite(y))) {
                        (Some(x), Some(y)) => Some(EquationPoint { x, y }),
                        _ => { invalid_rows += 1; None }
                    }).collect() });
                } else {
                    ignored += 1;
                }
            }
            DocBlock::Paragraph { .. } => {
                let text = text_of(std::slice::from_ref(block));
                for line in text.lines().map(str::trim).filter(|line| !line.is_empty()) {
                    if let Some(value) = line.strip_prefix("Directed:") {
                        directed = !value.trim().eq_ignore_ascii_case("no");
                    } else if let Some(value) = line.strip_prefix("Algorithm:") {
                        algorithm = value.trim().to_string();
                    } else if let Some(value) = line.strip_prefix("Seed:") {
                        seed = Some(value.trim().to_string());
                    } else if after_expression && held.expression.is_none() {
                        read_expression(line, &mut held);
                        after_expression = false;
                    } else {
                        ignored += 1;
                    }
                }
            }
            DocBlock::PageBreak => {}
            _ => ignored += 1,
        }
    }
    if nodes.is_some() || edges.is_some() {
        let nodes: Vec<EquationNode> = nodes.unwrap_or_default();
        let mut edges: Vec<EquationEdge> = edges.unwrap_or_default();
        let before = edges.len();
        edges.retain(|edge| [&edge.source, &edge.target].iter().all(|end| nodes.iter().any(|node| &node.id == *end)));
        invalid_rows += before - edges.len();
        held.graph = Some(EquationGraph { directed, nodes, edges, algorithm, algorithm_seed: seed });
    }
    if ignored > 0 {
        held.losses.push(Loss::content_ignored(ignored));
    }
    if invalid_rows > 0 {
        held.losses.push(Loss::rows_skipped(invalid_rows));
    }
    held
}

fn read_expression(text: &str, held: &mut Held) {
    match latex::read(text) {
        Ok(parsed) => {
            if parsed.dropped_equals_zero {
                held.losses.push(Loss::relation_dropped());
            }
            held.expression = Some(parsed.term.to_snapshot());
        }
        Err(error) => held.losses.push(Loss::expression_unreadable(&error)),
    }
}
