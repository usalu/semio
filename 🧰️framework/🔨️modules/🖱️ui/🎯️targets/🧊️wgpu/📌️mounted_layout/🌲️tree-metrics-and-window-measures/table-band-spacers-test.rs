use super::table_band_spacers::band_spacers;

#[test]
fn fixed_and_scrolling_bands_account_for_each_logical_row_once() {
    for line in include_str!("table-band-spacers.tsv").lines() {
        let fields: Vec<_> = line.split('\t').collect();
        let [id, total, offset, length, fixed, lead, trail] = fields.as_slice() else { panic!("band fixture") };
        let n = |value: &str| value.parse::<u32>().unwrap();
        assert_eq!(band_spacers(n(total), n(offset), n(length) as usize, n(fixed)), Some((n(lead), n(trail))), "{id}");
    }
    assert_eq!(band_spacers(100, 0, 3, 1), None);
}
