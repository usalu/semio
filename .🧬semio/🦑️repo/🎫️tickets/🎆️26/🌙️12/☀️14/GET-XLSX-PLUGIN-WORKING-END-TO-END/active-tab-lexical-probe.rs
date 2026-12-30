#[path = "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences/📘️workbook/active-tab.rs"]
mod active_tab;
fn main() {
    let visible = [false,true,false,true];
    for value in std::env::args().skip(1) {
        let active = active_tab::parse(&value);
        println!("{}:{}",active.map_or_else(|| "invalid".to_owned(), |value| value.to_string()),active_tab::select(&visible,active).unwrap());
    }
    assert!(active_tab::select(&[false,false],Some(1)).is_none());
}
