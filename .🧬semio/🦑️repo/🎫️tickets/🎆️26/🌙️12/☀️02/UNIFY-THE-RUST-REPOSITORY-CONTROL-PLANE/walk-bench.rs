//! ⏱️ Times source path visits independently of GraphQL serialization.
use semio_framework_repo_codebase::Codebase;
use std::time::Instant;

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let codebase = Codebase::new(&args[0]);
    let limit: usize = args[1].parse().unwrap();
    let start = Instant::now();
    let mut count = 0;
    let mut first = None;
    let mut visit = |_: &str| {
        if first.is_none() { first = Some(start.elapsed()); }
        count += 1;
        count < limit
    };
    let complete = if args[2] == "files" { codebase.visit_scope_files_after("", "", &mut || true, &mut visit) }
        else { codebase.visit_scope_folders_after("", "", &mut || true, &mut visit) };
    println!("{} rows={} first={first:?} elapsed={:?} full={complete}",args[2],count,start.elapsed());
}
