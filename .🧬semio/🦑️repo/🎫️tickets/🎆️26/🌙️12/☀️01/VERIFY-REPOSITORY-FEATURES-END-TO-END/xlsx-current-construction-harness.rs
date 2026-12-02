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
fn main() {
    use calamine::{Data, Reader};
    const FIXTURE: &str = include_str!("/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🏗️logical-construction/🔣️.json");
    let workbook: XlsxWorkbook = semio_framework_pack_json::from_json_str(FIXTURE, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let snapshot = build_minimal_xlsx(workbook.clone());
    snapshot.validate_authority().unwrap();
    assert!(snapshot.opc.parts.is_empty());
    assert_eq!(snapshot.project_workbook().unwrap(), workbook);
    let bytes = encode_xlsx(&snapshot).unwrap();
    assert_eq!(decode_xlsx(&bytes).unwrap(), snapshot);
    let mut reference: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(bytes)).unwrap();
    assert_eq!(reference.sheet_names(), workbook.sheets.iter().map(|sheet| sheet.name.clone()).collect::<Vec<_>>());
    for sheet in &workbook.sheets {
        let values = reference.worksheet_range(&sheet.name).unwrap();
        let formulas = reference.worksheet_formula(&sheet.name).unwrap();
        for cell in &sheet.cells {
            let expected = match &cell.value {
                XlsxCellValue::SharedString(index) => Data::String(workbook.shared_strings[*index].clone()),
                XlsxCellValue::InlineString(text) => Data::String(text.clone()),
                XlsxCellValue::Number(number) => Data::Float(*number),
                XlsxCellValue::Boolean(value) => Data::Bool(*value),
                XlsxCellValue::Formula { expr, cached: Some(value) } => {
                    assert_eq!(formulas.get_value((cell.row - 1, cell.col)), Some(expr));
                    let XlsxCellValue::Number(number) = value.as_ref() else { panic!("fixture cache is numeric") };
                    Data::Float(*number)
                }
                _ => panic!("unexpected fixture value"),
            };
            let actual = values.get_value((cell.row - 1, cell.col)).unwrap_or(&Data::Empty);
            assert_eq!(actual.to_string(), expected.to_string(), "{} {}{}", sheet.name, column_letter(cell.col), cell.row);
        }
    }
    let text = <XlsxSnapshot as pack::snapshot::ArtifactDsl>::print_dsl(&snapshot);
    assert_eq!(<XlsxSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(&text).unwrap(), snapshot);
    assert_eq!(<XlsxSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&pack::snapshot::ArtifactPack::encode_pack(&snapshot)).unwrap(), snapshot);
}

