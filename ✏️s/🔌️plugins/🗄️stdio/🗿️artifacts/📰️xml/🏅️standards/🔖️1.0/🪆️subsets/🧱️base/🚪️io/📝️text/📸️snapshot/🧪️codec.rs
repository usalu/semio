use super::snapshot_codec::{xml_escape_attr, xml_escape_text, xml_wrap_attribute};

#[test]
fn xml_text_codec_matches_neutral_vectors() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("🧪️codec.json")).expect("codec vectors");
    let schema: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).expect("codec schema");
    assert_eq!(schema["$defs"]["Format"]["const"]["attributeLineWidth"], 120);
    for row in rows["escapes"].as_array().expect("escape vectors") {
        let input = row["input"].as_str().expect("input");
        let actual = if row["mode"] == "attribute" { xml_escape_attr(input) } else { xml_escape_text(input) };
        assert_eq!(actual, row["encoded"].as_str().expect("encoded"));
    }
    for row in rows["wraps"].as_array().expect("wrap vectors") {
        let number = |name: &str| row[name].as_u64().expect("number") as usize;
        assert_eq!(xml_wrap_attribute(number("column"), number("rendered"), number("closing")), row["wrap"].as_bool().expect("wrap"));
    }
}
