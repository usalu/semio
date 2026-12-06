//! 🔬 Times the existing production inventory and record projection independently.

use semio_framework_repo_graphql::RepoContext;
use semio_framework_repo_graphql_fs::FsRepoContext;
use std::{io::{self, Write}, path::PathBuf, time::Instant};

fn main() -> io::Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let root = PathBuf::from(&args[0]);
    let scope = args[1].to_str().unwrap();
    let inventory_only = args[2] == "inventory";
    let context = FsRepoContext::open(&root);
    let start = Instant::now();
    let _ = context.technologies();
    let _ = context.bundles();
    let selector_ms = start.elapsed().as_secs_f64() * 1000.0;
    let mut output = io::BufWriter::new(io::stdout().lock());
    let start = Instant::now();
    if inventory_only {
        let (mut folders, mut files) = (0, 0);
        assert!(context.codebase().visit_tree_paths(scope, &mut || true, &mut |_, directory| {
            if directory { folders += 1; } else { files += 1; }
            true
        }));
        let inventory_ms = start.elapsed().as_secs_f64() * 1000.0;
        eprintln!("{selector_ms}\t{inventory_ms}\t{folders}\t{files}");
    } else {
        let (folders, files) = context.tree_paths(scope);
        let projection_ms = start.elapsed().as_secs_f64() * 1000.0;
        eprintln!("{selector_ms}\t{projection_ms}\t{}\t{}", folders.len(), files.len());
        for folder in folders {
            writeln!(output, "folder\t{}\t{}\t{}\t{}\t{:?}\t{:?}\t{}",
                folder.path, folder.id, folder.uri, folder.kind.as_str(), folder.parent_id, folder.bundle_id, folder.generated)?;
        }
        for file in files {
            writeln!(output, "file\t{}\t{}\t{}\t{}\t{:?}\t{:?}\t{}",
                file.path, file.id, file.uri, file.kind, file.folder_id, file.bundle_id, file.generated)?;
        }
    }
    output.flush()
}
