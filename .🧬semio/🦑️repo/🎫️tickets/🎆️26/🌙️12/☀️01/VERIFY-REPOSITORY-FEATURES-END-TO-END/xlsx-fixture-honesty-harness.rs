use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::{XlsxSnapshot,XlsxWorkbook,XlsxCellValue};
use semio_s_artifact_stdio_xlsx_base::standards::v_ecma_376::subsets::base::io::{export::serializers::encode_xlsx,import::deserializers::decode_xlsx};
use standards::v_ecma_376::subsets::base::schema::{construction::build_minimal_xlsx,vocabulary::column_letter};
mod standards { pub mod v_ecma_376 { pub mod subsets { pub mod base { pub mod schema {
 pub use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot;
 pub mod vocabulary { pub use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::*;
pub fn preserve_cell_text_space(text: &str, attrs: &mut Vec<semio_s_artifact_stdio_xml::schema::snapshot::XmlAttr>) {
    const XML_SPACE: [char; 4] = [' ', '\t', '\r', '\n'];
    if !text.starts_with(XML_SPACE) && !text.ends_with(XML_SPACE) {
        return;
    }
    if let Some(space) = attrs.iter_mut().find(|attribute| attribute.name == "xml:space") {
        "preserve".clone_into(&mut space.value);
    } else {
        attrs.push(attr("xml:space", "preserve"));
    }
}

/// 📋️ Supplies the whitespace attribute for a new SpreadsheetML text element when needed.
pub fn cell_text_attributes(text: &str) -> Vec<semio_s_artifact_stdio_xml::schema::snapshot::XmlAttr> {
    let mut attrs = Vec::new();
    preserve_cell_text_space(text, &mut attrs);
    attrs
}



}
 #[path = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🏗️construction/🦀️.rs"] pub mod construction;
 } } } } }
pub fn demo_xlsx_snapshot() -> XlsxSnapshot {
    use crate::standards::v_ecma_376::subsets::base::schema::snapshot::{XlsxCell, XlsxCellValue, XlsxSheet};
    use crate::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_xlsx;
    use semio_s_artifact_stdio_xml::schema::snapshot::{XmlDocument, XmlNode};
    const STYLES_PART: &str = "xl/styles.xml";
    const STYLES_CONTENT_TYPE: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml";
    let workbook = XlsxWorkbook {
        sheets: vec![
            XlsxSheet {
                name: "Sheet1".into(),
                cells: vec![
                    XlsxCell { row: 1, col: 0, value: XlsxCellValue::SharedString(0) },
                    XlsxCell { row: 1, col: 1, value: XlsxCellValue::SharedString(1) },
                    XlsxCell { row: 2, col: 0, value: XlsxCellValue::SharedString(2) },
                    XlsxCell { row: 2, col: 1, value: XlsxCellValue::Number(95.5) },
                    XlsxCell { row: 3, col: 0, value: XlsxCellValue::Boolean(true) },
                    XlsxCell { row: 3, col: 1, value: XlsxCellValue::Formula { expr: "SUM(B2:B2)".into(), cached: Some(Box::new(XlsxCellValue::Number(95.5))) } },
                ],
            },
            XlsxSheet { name: "Totals".into(), cells: vec![XlsxCell { row: 1, col: 0, value: XlsxCellValue::InlineString("Total Score".into()) }] },
        ],
        shared_strings: vec!["Name".into(), "Score".into(), "Alice".into()],
    };
    let mut snap = build_minimal_xlsx(workbook);
    snap.opc.content_types.set_override(STYLES_PART, STYLES_CONTENT_TYPE);
    snap.xml_parts.push(semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxXmlPart {
        path: STYLES_PART.into(),
        content_type: STYLES_CONTENT_TYPE.into(),
        document: XmlDocument { root: Some(XmlNode::Element { name: "styleSheet".into(), attrs: vec![crate::standards::v_ecma_376::subsets::base::schema::vocabulary::attr("xmlns", crate::standards::v_ecma_376::subsets::base::schema::vocabulary::SML_NS)], children: Vec::new() }), ..XmlDocument::default() },
    });
    snap.xml_parts.sort_by(|left, right| left.path.cmp(&right.path));
    snap
}
fn main() {
 let demo=demo_xlsx_snapshot();
 let dsl=std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
 let bytes=std::fs::read(std::env::args().nth(2).unwrap()).unwrap();
 assert_eq!(<XlsxSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(&dsl).unwrap(),demo);
 assert_eq!(pack::snapshot::ArtifactDsl::print_dsl(&demo),dsl);
 assert_eq!(<XlsxSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&bytes).unwrap(),demo);
 assert_eq!(pack::snapshot::ArtifactPack::encode_pack(&demo),bytes);
 println!("fixture honesty: all four assertions passed");
}
