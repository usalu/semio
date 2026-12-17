#[path = "../../../../../../../✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-ifc-geometry/📜️serializer.rs"]
mod serializer;
use std::io::Write;
fn main(){ let args: Vec<_> = std::env::args().skip(1).map(|s|s.parse::<f64>().unwrap()).collect(); assert_eq!(args.len(),3); match serializer::BoxReceipt::new(args[0],args[1],args[2]) { Ok(receipt)=>std::io::stdout().write_all(receipt.as_bytes()).unwrap(), Err(_)=>std::process::exit(2) } }
