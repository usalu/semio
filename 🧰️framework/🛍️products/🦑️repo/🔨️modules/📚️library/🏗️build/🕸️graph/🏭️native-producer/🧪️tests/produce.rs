use semio_framework_repo_graph_producer::{custody::DirectoryStore, prepare, produce, publish, Options};
use std::path::PathBuf;

fn main() {
    let mut arguments = std::env::args().skip(1);
    let root = PathBuf::from(arguments.next().expect("workspace root"));
    let dump = arguments.next().map(PathBuf::from);
    let options = Options { output: std::env::var_os("SEMIO_PRODUCER_OUTPUT").map(PathBuf::from), ..Options::default() };
    let say = |line: &str| eprintln!("{line}");
    let report = match std::env::var_os("SEMIO_PRODUCER_STORE").map(PathBuf::from) {
        Some(base) => {
            let store = DirectoryStore::new(&base.join("m"), &base.join("leases"), &root.canonicalize().expect("workspace")).expect("store");
            publish(prepare(&root, &options, &|| false, &say).expect("prepared"), &store, &options, &|| false, &say).expect("published")
        }
        None => produce(&root, &options, &|| false, &say).expect("produced"),
    };
    println!("generation={} projects={} targets={} edges={} reused={} read={} ms={} phases={:?}", report.generation, report.projects, report.targets, report.edges, report.reused, report.read, report.milliseconds, report.phases);
    if let Some(path) = dump { std::fs::write(path, serde_json::to_vec_pretty(&report.graph).unwrap()).unwrap(); }
}
