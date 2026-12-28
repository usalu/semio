use super::frozen_row_clip::scrolling_span;

#[test]
fn scrolling_span_excludes_the_fixed_band() {
    for line in include_str!("frozen-row-clip.tsv").lines() {
        let fields: Vec<_> = line.split('\t').collect();
        let [id, top, bottom, band_top, band_bottom, reversed, expected_top, expected_bottom] = fields.as_slice() else { panic!("clip fixture") };
        let n = |value: &str| value.parse::<f32>().unwrap();
        assert_eq!(scrolling_span(n(top), n(bottom), n(band_top), n(band_bottom), *reversed == "true"), (n(expected_top), n(expected_bottom)), "{id}");
    }
}
