//! 🔤️ Native harness for the exact IDML text-wrap codec.
#[path = "../../../../../../../✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🔀️interchange/📦️idml/🔤️wrap.rs"]
mod text_wrap;

fn main() {
    for argument in std::env::args().skip(1) {
        let (direction, value) = argument.split_once(':').expect("direction:value");
        let mapped = match direction {
            "encode" => text_wrap::encode(value),
            "decode" => text_wrap::decode(value),
            _ => panic!("unknown direction"),
        };
        println!("{}", mapped.unwrap_or("-"));
    }
}
