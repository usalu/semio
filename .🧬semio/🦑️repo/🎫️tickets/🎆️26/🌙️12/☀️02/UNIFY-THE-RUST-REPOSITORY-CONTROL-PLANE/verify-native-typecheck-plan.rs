#[path = "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️typecheck/📋️plan/🦀️.rs"]
mod planner;
#[path = "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️typecheck/🧾️declarations/🦀️.rs"]
mod declarations;
fn main() {
 let root=std::env::current_dir().unwrap().canonicalize().unwrap();
 let path=root.join("/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️typecheck/🔣️.json");
 let policy=serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
 let rows=declarations::check(&root,&policy,&||false).unwrap();
 println!("{}",serde_json::json!(rows));
}
