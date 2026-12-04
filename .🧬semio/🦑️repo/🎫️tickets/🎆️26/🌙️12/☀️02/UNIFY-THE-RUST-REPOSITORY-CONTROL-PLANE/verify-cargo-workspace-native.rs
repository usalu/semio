//! 🧪️ Runs the actual linked test-file planning entry against an explicit private or live workspace.

use semio_framework_repo_test_file_plan::{direct_plan, Outcome};
use std::{path::Path, process::ExitCode};

fn main() -> ExitCode {
    let mut cli = std::env::args().skip(1);
    let root = cli.next().expect("root");
    let root = Path::new(&root);
    let language = cli.next().expect("language");
    let arguments = ["test-file".into(), "--dry-run".into(), "--json".into()].into_iter().chain(cli).collect::<Vec<_>>();
    match direct_plan(root, root, &arguments, &language, &||false) {
        Some(Outcome::Output(output)) => { println!("{output}"); ExitCode::SUCCESS }
        Some(Outcome::Refused(message)) => { eprintln!("{message}"); ExitCode::from(2) }
        _ => { eprintln!("Planning deferred"); ExitCode::from(3) }
    }
}
