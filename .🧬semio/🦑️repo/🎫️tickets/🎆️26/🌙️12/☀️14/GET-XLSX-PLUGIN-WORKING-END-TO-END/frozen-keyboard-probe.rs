#[path = "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🖱️ui/🧬️contract/📊️table-cell-pick/table-band.rs"]
mod band;
#[path = "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚡️events/table-keyboard.rs"]
mod keyboard;

fn main() {
    let rows = band::TableBandAxis::new(1, 30, 3, 100).unwrap();
    let columns = band::TableBandAxis::new(1, 30, 3, 100).unwrap();
    for line in include_str!("/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚡️events/frozen-keyboard.tsv").lines() {
        let fields: Vec<_> = line.split('\t').collect();
        let number = |index: usize| fields[index].parse::<u32>().unwrap();
        let source = (number(1), number(2));
        assert!(rows.logical_to_materialized(source.0).is_some() && columns.logical_to_materialized(source.1).is_some());
        let target = keyboard::table_key_target(keyboard::TableKeyInput { key: fields[0], row: source.0, column: source.1, rows: 100, columns: 100, end: None, ctrl: fields[3] == "1", meta: false, shift: false, alt: false, dirty: false, composing: false, caret: 0, anchor: 0, length: 0 });
        let admitted = target.filter(|(row, column)| rows.logical_to_materialized(*row).is_some() && columns.logical_to_materialized(*column).is_some());
        let expected = (fields[4] != "-").then(|| (number(4), number(5)));
        assert_eq!(admitted, expected, "{line}");
    }
    assert!(band::TableBandAxis::new(2, 1, 3, 100).is_none());
    println!("actual frozen axis and keyboard source verified");
}
