use semio_framework_replica_journal::event::Operation;
use std::{path::Path, time::{SystemTime, UNIX_EPOCH}};

fn main() {
    let store = std::env::args().nth(1).expect("store");
    let now = || SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64;
    let folded = semio_framework_replica_operations::fold_store(Path::new(&store), &now, &|| false, &mut |_, _| {}).expect("fold");
    assert!(!folded.incomplete, "incomplete fleet history");
    let prefix = std::env::args().nth(2).unwrap_or_else(|| "🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/".into());
    let mut rows: Vec<_> = folded.manifest.iter().filter(|(path, _)| path.starts_with(&prefix)).collect();
    rows.sort_by(|a, b| a.0.cmp(b.0));
    eprintln!("folded {} rows, head {}", rows.len(), folded.hlc);
    for (path, entry) in rows {
        let encoded: String = path.as_bytes().iter().map(|byte| format!("{byte:02x}")).collect();
        let (kind, content) = match &entry.operation { Operation::Put { sha256, .. } => ("put", sha256.as_str()), Operation::Delete => ("delete", ""), Operation::Link { .. } => ("link", "") };
        println!("{encoded}\t{}\t{kind}\t{content}", entry.hlc);
    }
}
