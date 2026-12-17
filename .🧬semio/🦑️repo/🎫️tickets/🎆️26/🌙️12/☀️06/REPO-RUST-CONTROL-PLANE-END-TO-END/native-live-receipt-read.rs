//! 🧾️ Reads current lease admission and directory attachment observations without holding a lease.
use semio_framework_process_lease_transaction::require_namespace_open;
use semio_framework_repo_cache_store::DirectoryAttachment;
use std::path::PathBuf;

fn main() {
    let mut args = std::env::args_os().skip(1);
    let root = PathBuf::from(args.next().expect("repository root"));
    let stopped = || false;
    let leases = root.join(".cache/b/l");
    let control = root.join(".cache/b/c");
    println!("namespace_fence={:?}", require_namespace_open(&control, &leases, &stopped));
    for (label, partition) in [("leases", leases), ("dependencies", root.join(".cache/b/d"))] {
        let filesystem: u64 = args.next().expect("filesystem bytes").to_str().unwrap().parse().unwrap();
        let physical: u64 = args.next().expect("physical bytes").to_str().unwrap().parse().unwrap();
        let result = DirectoryAttachment::observe(&partition, filesystem, physical, &stopped)
            .and_then(|attachment| attachment.recheck(&stopped));
        println!("{label}_attachment={result:?}");
    }
}
