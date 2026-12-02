#[path = "../../../../../../../🧰️framework/🔨️modules/🧬️schema/📽️projection/🦀️.rs"]
mod projection;

fn main() {
    projection::validate().unwrap();
    print!("{}", projection::render_typescript());
}
