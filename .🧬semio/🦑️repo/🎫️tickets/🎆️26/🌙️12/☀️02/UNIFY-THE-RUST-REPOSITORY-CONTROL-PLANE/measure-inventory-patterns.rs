//! 🕰️ Measures compiled workspace glob evaluation over the held public task inventory.
use semio_framework_repo_workspace::Pattern;
use std::io::{self, Read};
use std::time::Instant;

fn main() {
    let mut source=String::new();
    io::stdin().read_to_string(&mut source).unwrap();
    let (patterns,paths):(Vec<String>,Vec<String>)=serde_json::from_str(&source).unwrap();
    let rules: Vec<_>=patterns.iter().map(|pattern|Pattern::compile(pattern).unwrap()).collect();
    let mut samples=Vec::new();
    let mut selected=Vec::new();
    for _ in 0..3 {
        let start=Instant::now();
        selected=paths.iter().filter(|path|rules.iter().any(|rule|rule.matches_repository_path(path))).collect();
        samples.push(start.elapsed().as_secs_f64()*1000.);
    }
    println!("{}",serde_json::json!({"selected":selected,"samples":samples}));
}
