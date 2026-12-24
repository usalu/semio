//! 📜️ The verification report as DOCX.

use crate::report::{Block, Report};
use crate::ExchangeError;
use semio_s_artifact_stdio_docx_base::standards::v_ecma_376::subsets::base::io::export::serializers::encode_docx;
use semio_s_artifact_stdio_docx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_docx;
use semio_s_artifact_stdio_docx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::{DocxBlock, DocxDocument, DocxParagraph, DocxRun, DocxStyle, DocxTable, DocxTableCell, DocxTableRow};

/// 📤️ `report` as DOCX bytes; every symbol is kept.
pub fn write(report: &Report) -> Result<(Vec<u8>, usize), ExchangeError> {
    encode_docx(&build_minimal_docx(docx(report))).map(|bytes| (bytes, 0)).map_err(|error| ExchangeError::new("docx", error.to_string()))
}

fn paragraph(text: impl Into<String>, style: Option<&str>, bold: bool) -> DocxParagraph {
    DocxParagraph { runs: vec![DocxRun { text: text.into(), bold, ..Default::default() }], style: style.map(str::to_string), extra_paragraph_properties: Vec::new() }
}

fn docx(report: &Report) -> DocxDocument {
    let row = |cells: &[String], bold: bool| DocxTableRow { cells: cells.iter().map(|text| DocxTableCell { blocks: vec![DocxBlock::Paragraph(paragraph(text.as_str(), None, bold))], extra_cell_properties: Vec::new() }).collect(), extra_row_properties: Vec::new() };
    let mut body = vec![DocxBlock::Paragraph(paragraph(report.title.as_str(), Some("Title"), true))];
    for block in &report.blocks {
        match block {
            Block::Heading(level, text) => body.push(DocxBlock::Paragraph(paragraph(text.as_str(), Some(if *level == 1 { "Heading1" } else { "Heading2" }), true))),
            Block::Paragraph(text) => body.push(DocxBlock::Paragraph(paragraph(text.as_str(), None, false))),
            Block::Table { header, rows } => {
                body.push(DocxBlock::Table(DocxTable { rows: std::iter::once(row(header, true)).chain(rows.iter().map(|cells| row(cells, false))).collect(), extra_table_properties: Vec::new() }));
                body.push(DocxBlock::Paragraph(paragraph("", None, false)));
            }
        }
    }
    let style = |id: &str, name: &str| DocxStyle { id: id.into(), name: name.into(), based_on: None };
    DocxDocument { body, styles: vec![style("Title", "Title"), style("Heading1", "heading 1"), style("Heading2", "heading 2")] }
}
