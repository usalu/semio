use semio_tender_gaeb::{decode_x86, encode_order, encode_order_revision, read_order, GaebOrder};
use semio_tendering::Tender;
use serde_json::Value;
use std::fs;
use std::path::Path;

#[test]
fn exchange_order() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let expected: Value = serde_json::from_slice(&fs::read(dir.join("expected.json")).unwrap()).unwrap();
    let file_date = expected["fileDate"].as_str().unwrap();
    let order: GaebOrder = serde_json::from_value(expected["order"].clone()).unwrap();
    let read = |name| fs::read(dir.join(name)).unwrap();
    let write = |name, bytes: Vec<u8>| fs::write(dir.join(name), bytes).unwrap();

    for (name, source, output) in [
        ("single", "browser-single.x86", "native-single.x86"),
        ("mixed", "browser-mixed.x86", "native-mixed.x86"),
    ] {
        let bytes = read(source);
        let document = decode_x86(&bytes).unwrap();
        let wanted: Tender = serde_json::from_value(expected[name].clone()).unwrap();
        assert_eq!(document, wanted, "{name}");
        assert_eq!(read_order(&bytes).unwrap(), order);
        assert_eq!(encode_order_revision(&bytes, &document).unwrap(), bytes);
        write(output, encode_order(&document, &order, file_date).unwrap());
    }

    let mixed = read("browser-mixed.x86");
    let revised: Tender = serde_json::from_value(expected["revised"].clone()).unwrap();
    let revision = encode_order_revision(&mixed, &revised).unwrap();
    assert_eq!(decode_x86(&revision).unwrap(), revised);
    write("native-revised.x86", revision);

    let foreign = read("browser-foreign.x86");
    assert_eq!(read_order(&foreign).unwrap(), order);
    let accepted = decode_x86(&foreign).unwrap();
    let untouched = encode_order_revision(&foreign, &accepted).unwrap();
    assert_eq!(untouched, foreign);
    let mut edited = accepted;
    edited.items[1].description.push_str(" edited");
    assert!(encode_order_revision(&foreign, &edited).is_err());
    write("native-foreign.x86", untouched);
}
