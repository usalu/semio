use semio_s_artifact_stdio_contract::carrier::laws;

const DEMO: &[u8] = include_bytes!("../../🏅️standards/🔖️1.1/🪆️subsets/🧱️base/📚️examples/🎬️demo/🖼️assets/🎨️example.svg");

#[test]
fn a_real_svg_file_travels_through_both_carrier_edges() {
    let written = laws::round_trip::<crate::SvgCarrier>(DEMO, &[0, 1, DEMO.len() / 2, DEMO.len() - 10]);
    let elements = |bytes: &[u8]| {
        let text = std::str::from_utf8(bytes).unwrap();
        let options = roxmltree::ParsingOptions { allow_dtd: true, ..Default::default() };
        let document = roxmltree::Document::parse_with_options(text, options).unwrap();
        document.descendants().filter(|node| node.is_element()).map(|node| (node.tag_name().name().to_owned(), node.attributes().map(|a| (a.name().to_owned(), a.value().to_owned())).collect::<std::collections::BTreeMap<_, _>>())).collect::<Vec<_>>()
    };
    assert_eq!(elements(&written), elements(DEMO));
}
