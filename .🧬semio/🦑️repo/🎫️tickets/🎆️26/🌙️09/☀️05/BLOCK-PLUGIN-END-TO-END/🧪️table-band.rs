#[path = "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧬️contract/📊️table-cell-pick/🦀️.rs"]
mod contract;

fn main() {
    let values: Vec<u32> = std::env::args().skip(1).map(|value| value.parse().unwrap()).collect();
    match contract::TableBandAxis::new(values[0], values[1], values[2] as usize, values[3]) {
        None => println!("invalid"),
        Some(axis) => {
            let forward: Vec<_> = (0..values[2]).map(|index| axis.materialized_to_logical(index).unwrap()).collect();
            let reverse: Vec<_> = forward.iter().map(|logical| axis.logical_to_materialized(*logical).unwrap()).collect();
            assert_eq!(axis.materialized_to_logical(values[2]), None);
            println!("{}|{:?}|{:?}", contract::TABLE_COLUMN_WIDTH_PX, forward, reverse);
        }
    }
}
