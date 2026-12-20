use super::native_xml_codec::{xml_document_from_text, xml_document_to_text_checked, xml_escape_attr, xml_escape_text};

fn decode(hex: &str) -> String {
    let bytes: Vec<_> = hex.as_bytes().chunks_exact(2).map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()).collect();
    String::from_utf8(bytes).unwrap()
}

#[test]
fn canonical_escape_matches_multiscript_fixture() {
    for row in include_str!("../🧪️fixtures/🔣️.tsv").lines() {
        let fields: Vec<_> = row.split('\t').collect();
        let input = decode(fields[1]);
        let expected = decode(fields[2]);
        let actual = if fields[0] == "text" { xml_escape_text(&input) } else { xml_escape_attr(&input) };
        assert_eq!(actual, expected);
    }
}

#[test]
fn canonical_writer_preserves_wrapping_and_scripts() {
    let value = "a".repeat(114);
    let source = format!("<x a=\"{value}\"/> ");
    let document = xml_document_from_text(&source).unwrap();
    assert_eq!(xml_document_to_text_checked(&document).unwrap(), format!("<x\n    a=\"{value}\"/>"));
    let source = "<x a=\"&#9;&#10;&#13;🦊 مرحبا\">世界 &amp; مرحبا</x>";
    let document = xml_document_from_text(source).unwrap();
    assert_eq!(xml_document_to_text_checked(&document).unwrap(), source);
}
