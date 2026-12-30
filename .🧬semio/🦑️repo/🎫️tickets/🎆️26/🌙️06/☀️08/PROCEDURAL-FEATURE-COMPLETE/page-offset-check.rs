#[path = "../../../../../../../✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🕹️flow-command/📄️page-input/🦀️.rs"]
mod page_input;
fn main() {
    let input = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    for line in input.lines().skip(1) {
        let (raw, expected) = line.split_once(',').unwrap();
        let value: f64 = raw.parse().unwrap();
        let actual = page_input::page_offset(value).map(|n| n.to_string()).unwrap_or_else(|| "invalid".into());
        assert_eq!(actual, expected, "{raw}");
        println!("{raw},{actual}");
    }
}
