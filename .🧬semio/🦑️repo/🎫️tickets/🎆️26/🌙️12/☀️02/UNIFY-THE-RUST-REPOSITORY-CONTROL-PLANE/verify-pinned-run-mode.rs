//! 🧪️ Observes one physical target declaration and checks its custody on command.
use semio_framework_repo_graph_generation_reader::pinned_snapshot::RunMode;
use std::io::{BufRead, Write};
use std::path::Path;

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [root, project, target] = args.as_slice() else { std::process::exit(2); };
    let root = Path::new(root);
    let Some(mode) = RunMode::observe(root, project, target, 1048576, &|| false) else {
        std::process::exit(75);
    };
    println!("{} {}", mode.fixed.unwrap_or("-"), mode.default.unwrap_or("-"));
    std::io::stdout().flush().unwrap();
    let mut command = String::new();
    if std::io::stdin().lock().read_line(&mut command).unwrap() != 0 {
        println!("{}", mode.recheck(root, &|| command.trim() == "cancel"));
    }
}
