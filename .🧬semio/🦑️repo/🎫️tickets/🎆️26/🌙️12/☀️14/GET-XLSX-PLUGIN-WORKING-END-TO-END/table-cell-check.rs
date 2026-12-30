#[path = "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧬️contract/📊️table-cell-pick/🦀️.rs"]
mod pick;
fn main() {
    let value = pick::TableCellPick { row: 4095, column: 27, window: "Fenster:雪", table: "sheet:雪", scope: "r:id:2!AB4096" };
    assert_eq!(pick::TableCellPick::parse(&value.id()), Some(value));
    assert!(pick::TableCellPick::parse("table-cell:0:0:1:1:éx").is_none());
    assert_eq!(pick::table_column_window_key("grid"), "grid.columns");
    println!("Rust table identity verified");
}
