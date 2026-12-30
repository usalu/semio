#[path = "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧲️shell-plugins/⏳️reload-deferral/🦀️.rs"]
mod partition;
use std::collections::BTreeSet;
fn set(value: &str) -> BTreeSet<String> { value.split(',').filter(|s| !s.is_empty()).map(str::to_string).collect() }
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let edges: Vec<_> = args[3].split(';').filter(|s| !s.is_empty()).map(|row| { let (owner, requires) = row.split_once(':').unwrap(); (owner.to_string(), set(requires).into_iter().collect()) }).collect();
    let (safe, held) = partition::partition_plugin_reload(&set(&args[1]), &edges, &set(&args[2]));
    println!("{}|{}", safe.into_iter().collect::<Vec<_>>().join(","), held.into_iter().collect::<Vec<_>>().join(","));
}
