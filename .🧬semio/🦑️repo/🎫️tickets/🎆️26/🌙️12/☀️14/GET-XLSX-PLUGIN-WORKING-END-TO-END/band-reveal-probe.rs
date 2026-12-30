extern crate self as ui_contract;
#[path = "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🖱️ui/🧬️contract/📊️table-cell-pick/table-band.rs"]
mod table_band;
pub use table_band::TableBandAxis;
#[path = "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚙️engine/band-reveal.rs"]
mod band_reveal;
#[test]
fn reveal_fixed_and_scrolling_columns() {
    let fixture = include_str!("/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚙️engine/band-reveal-fixture.tsv");
    for line in fixture.lines() {
        let fields: Vec<_> = line.split('\t').collect();
        let [id, total, offset, length, fixed, target, expected_offset, expected_length] = fields.as_slice() else { panic!("fixture") };
        let n = |value: &str| value.parse::<u32>().unwrap();
        let expected = if *expected_offset == "-" { None } else { Some((n(expected_offset), n(expected_length))) };
        assert_eq!(band_reveal::reveal_columns_banded(n(total), n(offset), n(length), n(fixed), n(target)), expected, "{id}");
    }
}

#[test]
fn measured_reveal_excludes_fixed_rows() {
    let fixture = include_str!("/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚙️engine/reveal-band-scroll.tsv");
    for line in fixture.lines() {
        let fields: Vec<_> = line.split('\t').collect();
        let n = |index: usize| fields[index].parse::<f32>().unwrap();
        let fixed = (fields[5] != "-").then(|| [n(5), n(6)]);
        assert_eq!(band_reveal::reveal_banded_offset(n(1), n(2), [n(3), n(4)], fixed, [n(8), n(9)], fields[7] == "true"), Some(n(10)), "{}", fields[0]);
    }
    assert_eq!(band_reveal::reveal_banded_offset(0.0, 100.0, [0.0, 50.0], Some([0.0, 60.0]), [5.0, 10.0], false), None);
}
