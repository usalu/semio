//! 🃏️ Compares production Rust glob semantics with the independent runtime on inventory paths.
use std::io::{self, Read};
use semio_framework_repo_workspace::Pattern;
fn main(){
    let mut source=String::new();
    io::stdin().read_to_string(&mut source).unwrap();
    let (patterns,paths):(Vec<String>,Vec<String>)=serde_json::from_str(&source).unwrap();
    let rows: Vec<_>=patterns.iter().map(|pattern|Pattern::compile(pattern).ok().map(|rule|paths.iter().map(|path|rule.matches(path)).collect::<Vec<_>>())).collect();
    println!("{}",serde_json::to_string(&rows).unwrap());
}
