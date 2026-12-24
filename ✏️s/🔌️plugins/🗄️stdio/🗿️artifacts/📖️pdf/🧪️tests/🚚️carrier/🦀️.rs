use semio_s_artifact_stdio_contract::carrier::laws;

const PDF14: &[u8] = include_bytes!("../../🏅️standards/4️⃣1.4/🪆️subsets/🧱️base/📚️examples/🎬️demo/🖼️assets/🎬️demo.pdf");
const PDF17: &[u8] = include_bytes!("../../🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/📚️examples/🎬️demo/🖼️assets/🎬️demo.pdf");

/// 🔮️ lopdf as the independent reader of the written page tree.
fn pages(bytes: &[u8]) -> usize {
    lopdf::Document::load_mem(bytes).unwrap().get_pages().len()
}

#[test]
fn a_real_pdf_1_4_file_travels_through_both_carrier_edges() {
    let written = laws::round_trip::<crate::Pdf14Carrier>(PDF14, &[0, 8, PDF14.len() / 2, PDF14.len() - 8]);
    assert_eq!(pages(&written), pages(PDF14));
}

#[test]
fn a_real_pdf_1_7_file_travels_through_both_carrier_edges() {
    let written = laws::round_trip::<crate::Pdf17Carrier>(PDF17, &[0, 8, PDF17.len() / 2, PDF17.len() - 8]);
    assert_eq!(pages(&written), pages(PDF17));
}
