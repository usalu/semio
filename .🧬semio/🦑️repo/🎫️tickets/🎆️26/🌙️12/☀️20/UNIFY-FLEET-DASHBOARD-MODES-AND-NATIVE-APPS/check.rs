#[path="../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🎛️console/mod.rs"]
mod console;
fn main(){std::process::exit(console::run(&std::env::current_dir().unwrap(),&std::env::args().skip(1).collect::<Vec<_>>()));}

fn dev_projects(_: &std::path::Path)->serde_json::Map<String,serde_json::Value>{Default::default()}
