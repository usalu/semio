#[path = "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/⌨️roving/🦀️.rs"]
mod roving;
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let n = |index: usize| args[index].parse::<u32>().unwrap();
    match roving::tree_window_boundary(&args[1], args[2] == "up", n(3), n(4), n(5), n(6), args[7] == "true") {
        Some(index) => println!("{index}"),
        None => println!("none"),
    }
}
