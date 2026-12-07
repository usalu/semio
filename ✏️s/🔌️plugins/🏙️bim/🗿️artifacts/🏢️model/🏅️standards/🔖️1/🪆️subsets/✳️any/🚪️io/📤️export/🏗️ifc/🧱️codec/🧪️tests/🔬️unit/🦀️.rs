use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::io::export::ifc::codec::{decode_document, decode_ifc4, encode_document, encode_ifc4};
use semio_s_artifact_stdio_contract::part21::{Part21Document, Part21Header, Part21Instance, Part21Value};

fn header(schema: &str) -> Part21Header {
    let mut header = Part21Header::iso_10303_21_minimum();
    header.file_schema = vec![Part21Value::List(vec![Part21Value::Str(schema.into())])];
    header
}

fn document(schema: &str, ids: &[u64]) -> Part21Document {
    Part21Document { header: header(schema), instances: ids.iter().map(|id| Part21Instance { id: *id, entities: vec![("IFCPROJECT".to_string(), vec![Part21Value::Str("p".into())])] }).collect() }
}

#[test]
fn an_ifc4_document_round_trips_through_its_bytes() {
    let original = document("IFC4", &[1, 2]);
    let bytes = encode_ifc4(&original).expect("the document encodes");
    assert!(bytes.starts_with(b"ISO-10303-21"));
    assert_eq!(decode_ifc4(&bytes).expect("the bytes decode").instances, original.instances);
}

#[test]
fn the_ifc4_codec_refuses_another_schema_and_a_repeated_instance() {
    assert!(encode_ifc4(&document("IFC2X3", &[1])).is_err());
    assert!(encode_ifc4(&document("IFC4", &[1, 1])).unwrap_err().contains("#1"));
    assert!(decode_ifc4(&[0xff, 0xfe]).is_err());
}

#[test]
fn ifc2x3_bytes_need_a_composed_provider_while_ifc4_needs_none() {
    assert!(encode_ifc4(&document("IFC4", &[1])).is_ok());
    assert!(encode_document(document("IFC2X3", &[1])).unwrap_err().contains("no IFC2X3 provider"));
    assert!(decode_document(b"ISO-10303-21;").unwrap_err().contains("no IFC2X3 provider"));
}
