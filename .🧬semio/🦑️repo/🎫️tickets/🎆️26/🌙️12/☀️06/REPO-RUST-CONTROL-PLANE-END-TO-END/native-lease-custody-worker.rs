//! 🧪️ Drives the actual Repo lease namespace requester without opening a physical backing.
use semio_framework_repo_cache_custody::{GraphReservationError, GraphStoreBackend, GraphStoreRequest, LeaseNamespaceRequest};
use std::cell::Cell;
use std::io::{self,Write};
use std::path::Path;
use std::time::{Duration,Instant};

fn main() {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let control = Path::new(&args[0]);
    let partition = Path::new(&args[1]);
    let mode = args.get(2).and_then(|mode| mode.to_str()).unwrap_or("pre");
    let document = mode.starts_with("document-");
    let race = matches!(mode,"race"|"document-race"|"document-contention");
    let entered = Cell::new(false);
    let request = LeaseNamespaceRequest { backend: GraphStoreBackend::Directory, image: partition, control_directory: control,
        filesystem_bytes: 33554432, capacity_bytes: 34603008 };
    let progress = |_:&str| {
        if entered.replace(true) { return; }
        assert!(race,"a pending fence let the native route publish a control ticket");
        println!("ready");
        io::stdout().flush().unwrap();
        let mut signal=String::new();
        io::stdin().read_line(&mut signal).unwrap();
        assert_eq!(signal,"go\n");
    };
    if document {
        let data = partition.join("m/data");
        let image = partition.parent().unwrap().join(if mode=="document-foreign" { "wrong-graph" } else { "g" });
        let graph = GraphStoreRequest { backend: GraphStoreBackend::Directory, image: &image, namespace: &data,
            filesystem_bytes: 33554432, capacity_bytes: 34603008, artifact_bytes: 1048576 };
        let result: Result<(),_> = graph.read_document(Instant::now()+Duration::from_secs(8),&||false,&progress,|_|panic!("closed graph document read was admitted"));
        assert_eq!(entered.get(),race);
        match result {
            Err(GraphReservationError::LeaseBusy) => println!("busy"),
            Err(GraphReservationError::Invalid) => println!("invalid"),
            _ => panic!("{result:?}"),
        }
        return;
    }
    let result: Result<(),_> = request.read(Instant::now()+Duration::from_secs(8),&||false,&progress,|_|panic!("pending fence entered native lease data"));
    assert!(matches!(result,Err(GraphReservationError::LeaseBusy)), "{result:?}");
    assert_eq!(entered.get(),race);
    println!("pending");
}
