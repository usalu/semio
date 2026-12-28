use super::frozen_row_clip::scrolling_span;

#[test]
fn fixed_rows_clip_only_the_scrolling_side() {
    assert_eq!(scrolling_span(10., 300., 34., 82., false), (82., 300.));
    assert_eq!(scrolling_span(10., 300., 228., 276., true), (10., 228.));
    assert_eq!(scrolling_span(10., 30., 10., 58., false), (30., 30.));
}
