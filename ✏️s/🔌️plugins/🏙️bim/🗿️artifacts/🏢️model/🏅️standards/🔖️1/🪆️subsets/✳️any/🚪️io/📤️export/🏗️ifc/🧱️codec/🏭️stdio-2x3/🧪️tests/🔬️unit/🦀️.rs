use semio_s_artifact_bim_model_ifc_2x3_stdio::compose;
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::io::export::ifc::codec::{decode_document, decode_ifc4, encode_document, encode_ifc4};
use semio_s_artifact_stdio_contract::part21::{Part21Document, Part21Header, Part21Instance, Part21Value};

fn document(schema: &str, ids: &[u64]) -> Part21Document {
    let mut header = Part21Header::iso_10303_21_minimum();
    header.file_schema = vec![Part21Value::List(vec![Part21Value::Str(schema.into())])];
    Part21Document { header, instances: ids.iter().map(|id| Part21Instance { id: *id, entities: vec![("IFCPROJECT".to_string(), vec![Part21Value::Str("p".into())])] }).collect() }
}

#[test]
fn an_ifc2x3_document_round_trips_through_the_composed_provider() {
    compose();
    compose();
    let original = document("IFC2X3", &[1, 2]);
    let bytes = encode_document(original.clone()).expect("the 2x3 codec encodes");
    assert!(bytes.starts_with(b"ISO-10303-21"));
    assert_eq!(decode_document(&bytes).expect("the bytes decode").instances, original.instances);
}

#[test]
fn ifc2x3_and_ifc4_files_refuse_each_other() {
    compose();
    let ifc2x3 = encode_document(document("IFC2X3", &[1])).expect("the 2x3 codec encodes");
    assert!(decode_ifc4(&ifc2x3).is_err(), "an IFC2X3 file is no IFC4 file");
    let ifc4 = encode_ifc4(&document("IFC4", &[1])).expect("encodes");
    assert!(decode_document(&ifc4).is_err(), "and an IFC4 file is no IFC2X3 file");
}
