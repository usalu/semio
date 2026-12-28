use super::frozen_column::column_frame;

#[test]
fn sticky_and_scrolling_tracks_share_one_edge_in_both_directions() {
    assert_eq!(column_frame(10., 600., 0, 1, 192., 4., false), (Some(14.), [10., 202.]));
    assert_eq!(column_frame(10., 600., 2, 1, 192., 4., false), (None, [202., 610.]));
    assert_eq!(column_frame(10., 600., 0, 1, 192., 4., true), (Some(422.), [418., 610.]));
    assert_eq!(column_frame(10., 600., 2, 1, 192., 4., true), (None, [10., 418.]));
    assert_eq!(column_frame(10., 100., 2, 2, 192., 4., false), (None, [110., 110.]));
}

#[test]
fn heading_frames_share_authored_tracks_and_band_clips() {
    use super::{table_heading_y, TableHeadingFrame};
    for line in include_str!("heading-frame.tsv").lines().skip(1) {
        let values = line.split('\t').collect::<Vec<_>>();
        let number = |index: usize| values[index].parse::<f32>().unwrap();
        let geometry = TableHeadingFrame {
            left: number(1), width: number(2), gutter: number(3), content: number(4), scroll: number(5),
            fixed: values[6].parse().unwrap(), rtl: values[0] == "rtl",
        };
        assert_eq!(geometry.column(values[7].parse().unwrap()), (number(8), [number(9), number(10)]), "{line}");
        assert_eq!(geometry.gutter_left(), number(11), "{line}");
    }
    assert_eq!(table_heading_y(20., 260., 100., 22., false), 20.);
    assert_eq!(table_heading_y(20., 260., 100., 22., true), 258.);
    assert_eq!(table_heading_y(20., 260., 330., 22., true), 328.);
}
