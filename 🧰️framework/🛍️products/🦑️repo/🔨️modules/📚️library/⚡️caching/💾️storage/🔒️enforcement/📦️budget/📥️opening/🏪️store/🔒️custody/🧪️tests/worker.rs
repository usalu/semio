//! 🧪️ Keeps the graph image and mapping transactions live for an independent original queue client.

use semio_framework_process_lease_transaction::QueueRegistration;
use semio_framework_repo_cache_custody::{GraphMarker, GraphReservationError, GraphStoreLeaseKeys};
use std::cell::Cell;
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

fn main() -> Result<(), String> {
    let mut args = std::env::args_os().skip(1).peekable();
    if args.peek().and_then(|v| v.to_str()).is_some_and(|mode| matches!(mode, "repository-graph-read" | "repository-graph-held")) {
        use semio_framework_repo_cache_custody::{read_existing_repository_graph, GraphStoreBackend};
        let held = args.next().is_some_and(|mode| mode == "repository-graph-held");
        let budget_root = PathBuf::from(args.next().ok_or("missing budget root")?);
        if args.next().is_some() { return Err("extra arguments".into()); }
        let marker = read_existing_repository_graph(&budget_root, GraphStoreBackend::Directory,
            Instant::now() + Duration::from_secs(12), &|| false, &|_| (), |store| {
                if held { tell("held").and_then(|()| wait()).map_err(|_| GraphReservationError::Unavailable(semio_framework_repo_cache_store::UnavailableCheck::LeaseTransaction))?; }
                store.read_graph_marker(&|| false)
            })
            .map_err(|e| format!("{e:?}"))?;
        return tell(&format!("{marker:?}"));
    }
    let namespace = PathBuf::from(args.next().ok_or("missing namespace")?);
    let image = PathBuf::from(args.next().ok_or("missing image")?);
    let mode = args.next().and_then(|value| value.into_string().ok()).ok_or("missing verification mode")?;
    if mode == "namespace-read" || mode == "namespace-mounted" {
        use semio_framework_repo_cache_custody::{GraphStoreBackend, LeaseNamespaceRequest};
        let backend = if mode == "namespace-mounted" { GraphStoreBackend::Mounted } else { GraphStoreBackend::Directory };
        let mut number = || args.next().and_then(|v| v.into_string().ok()).and_then(|v| v.parse().ok()).ok_or("missing policy bytes");
        let request = LeaseNamespaceRequest { backend, image: &image, control_directory: &namespace,
            filesystem_bytes: number()?, capacity_bytes: number()? };
        if args.next().is_some() { return Err("extra arguments".into()); }
        request.read(Instant::now() + Duration::from_secs(30), &|| false, &|_| (), |directory| {
            if directory != image.join("m").join("data") { return Err(GraphReservationError::Invalid); }
            tell("held").and_then(|()| wait()).map_err(|_| GraphReservationError::Unavailable(semio_framework_repo_cache_store::UnavailableCheck::LeaseTransaction))
        }).map_err(|error| format!("{error:?}"))?;
        return tell("accepted");
    }
    if mode == "mounted-read" {
        use semio_framework_repo_cache_custody::{GraphStoreRequest,GraphStoreBackend};
        let mut number = || args.next().and_then(|next| next.into_string().ok()).and_then(|text| text.parse::<u64>().ok()).ok_or("missing policy bytes");
        let request = GraphStoreRequest { backend: GraphStoreBackend::Mounted, image: &image, namespace: &namespace,
            filesystem_bytes: number()?, capacity_bytes: number()?, artifact_bytes: number()? };
        if args.next().is_some() { return Err("extra arguments".into()); }
        let marker = request.read(Instant::now()+Duration::from_secs(8),&||false,&mut |_|(),|store|store.read_graph_marker(&||false))
            .map_err(|error|format!("{error:?}"))?;
        println!("{marker:?}");
        return Ok(());
    }
    let three = matches!(mode.as_str(), "three" | "three-swapped" | "three-foreign" | "three-cancelled");
    let policy = if three {
        let mut number = || args.next().and_then(|next| next.into_string().ok()).and_then(|text| text.parse::<u64>().ok()).ok_or("missing policy bytes");
        Some((number()?, number()?, PathBuf::from(args.next().ok_or("missing alternate namespace")?)))
    } else { None };
    if args.next().is_some() || (!three && !matches!(mode.as_str(), "bound" | "swapped" | "foreign")) { return Err("invalid arguments".into()); }
    let keys = GraphStoreLeaseKeys::for_image(&image).map_err(|error| format!("{error:?}"))?;
    let deadline = Instant::now() + Duration::from_secs(8);
    let cancelled = || Instant::now() >= deadline;
    let register = |directory: &Path, resource: &str, owner: &str| QueueRegistration::try_publish_reader(directory, resource, owner, &cancelled)
        .map_err(|error| format!("{error:?}"));
    let mut outer = register(&namespace,keys.image(),"store-interop")?;
    let image_read = loop {
        if let Some(grant) = outer.try_grant(&cancelled).map_err(|error| format!("{error:?}"))? { break grant; }
        std::thread::sleep(Duration::from_millis(10));
    };
    let mut inner = register(&namespace,keys.mapping(),"store-interop")?;
    let mapping_read = loop {
        if let Some(grant) = inner.try_grant(&cancelled).map_err(|error| format!("{error:?}"))? { break grant; }
        std::thread::sleep(Duration::from_millis(10));
    };
    if let Some((filesystem, physical, foreign)) = policy {
        let grants = keys.bind(&namespace,image_read,mapping_read).map_err(|error| format!("{error:?}"))?;
        let attachment = grants.observe_directory(filesystem,physical,&cancelled).map_err(|error| format!("{error:?}"))?;
        let journal_directory = if mode == "three-foreign" { &foreign } else { &namespace };
        let resource = if mode == "three-swapped" { keys.mapping() } else { attachment.journal_resource() };
        let mut journal = register(journal_directory,resource,"store-interop-third")?;
        let journal_read = loop {
            if let Some(grant) = journal.try_grant(&cancelled).map_err(|error| format!("{error:?}"))? { break grant; }
            std::thread::sleep(Duration::from_millis(10));
        };
        let steps = Cell::new(0);
        let observation_cancelled = || {
            let count = steps.get();
            steps.set(count + 1);
            cancelled() || (mode == "three-cancelled" && count == 16)
        };
        let result = grants.recover(attachment,journal_read,physical,filesystem,&observation_cancelled);
        match (mode.as_str(),result) {
            ("three",Ok(store)) => {
                if store.read_graph_marker(&cancelled) != Ok(GraphMarker::Current) { return Err("original marker refused".into()); }
                tell("current")?;
                wait()?;
                if store.read_graph_marker(&cancelled) != Ok(GraphMarker::Current) { return Err("original marker changed after holder wait".into()); }
            }
            ("three-swapped" | "three-foreign",Err(GraphReservationError::Invalid)) => { tell("refused")?; wait()?; }
            ("three-cancelled",Err(GraphReservationError::Cancelled)) => { tell("cancelled")?; wait()?; }
            (_,Ok(_)) => return Err(format!("unexpected admitted {mode}")),
            (_,Err(error)) => return Err(format!("unexpected {mode}: {error:?}")),
        }
        journal.close().map_err(|error| format!("{error:?}"))?;
    } else {
        let result = match mode.as_str() {
            "swapped" => keys.bind(&namespace, mapping_read, image_read),
            "foreign" => keys.bind(&image, image_read, mapping_read),
            _ => keys.bind(&namespace, image_read, mapping_read),
        };
        tell(if result.is_ok() { "held" } else { "refused" })?;
        wait()?;
        if let Ok(grants) = result { grants.recheck().map_err(|error| format!("{error:?}"))?; }
    }
    inner.close().map_err(|error| format!("{error:?}"))?;
    outer.close().map_err(|error| format!("{error:?}"))
}

fn tell(status: &str) -> Result<(),String> {
    let mut output = std::io::stdout().lock();
    writeln!(output,"{status}").and_then(|()| output.flush()).map_err(|error| error.to_string())
}

fn wait() -> Result<(),String> {
    std::io::stdin().lock().read_line(&mut String::new()).map(|_| ()).map_err(|error| error.to_string())
}
