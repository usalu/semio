#[path = "../../../../../../../✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🕹️flow-command/📄️page-input/🦀️.rs"]
mod input;
fn main() {
    for (number, accepted) in [(0.0, true), (50.0, true), (9_007_199_254_740_991.0, true), (-1.0, false), (1.5, false), (9_007_199_254_740_992.0, false), (f64::INFINITY, false), (f64::NAN, false)] {
        assert_eq!(input::page_offset(number).is_some(), accepted);
    }
}
