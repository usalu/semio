//! 🕰️ Measures the frozen ticket index through a read-only filesystem port.
use semio_framework_repo_tickets::{CoordinatorEventSink, DirectoryEntry, FileTicketStore, NodeMetadata, NullIssueTracker, SystemClock, TicketError, TicketLayout, TicketResult, TicketService, TicketStore};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::Instant;

#[derive(Default)]
struct Cost {
    calls: AtomicU64,
    ns: AtomicU64,
}

impl Cost {
    fn measure<T>(&self, observe: impl FnOnce() -> T) -> T {
        let start = Instant::now();
        let value = observe();
        self.calls.fetch_add(1, Relaxed);
        self.ns.fetch_add(start.elapsed().as_nanos() as u64, Relaxed);
        value
    }

    fn print(&self, name: &str) {
        println!("{name}\t{}\t{:.3}", self.calls.load(Relaxed), self.ns.load(Relaxed) as f64 / 1e6);
    }
}

#[derive(Default)]
struct Observed {
    files: FileTicketStore,
    metadata: Cost,
    index_read: Cost,
    document_read: Cost,
    entries: Cost,
    writes: AtomicU64,
    cache: String,
    can_publish: bool,
}

impl Observed {
    fn stage(&self, path: &str) -> bool { path == format!("{}.{}.tmp", self.cache, std::process::id()) }

    fn refuse(&self) -> TicketResult<()> {
        self.writes.fetch_add(1, Relaxed);
        Err(TicketError::store("read-only listing profile"))
    }
}

impl TicketStore for Observed {
    fn metadata(&self, path: &str) -> Option<NodeMetadata> { self.metadata.measure(|| self.files.metadata(path)) }
    fn read(&self, path: &str) -> TicketResult<String> {
        let counter = if path == self.cache { &self.index_read } else { &self.document_read };
        counter.measure(|| self.files.read(path))
    }
    fn write(&self, path: &str, data: &str) -> TicketResult<()> {
        self.writes.fetch_add(1, Relaxed);
        if self.can_publish && self.stage(path) { self.files.write(path, data) } else { Err(TicketError::store("read-only listing profile")) }
    }
    fn create_directory(&self, _: &str) -> TicketResult<()> { self.refuse() }
    fn create_directory_exclusive(&self, _: &str) -> TicketResult<()> { self.refuse() }
    fn remove_file(&self, path: &str) -> TicketResult<()> {
        if self.can_publish && (path == self.cache || self.stage(path)) { self.files.remove_file(path) } else { self.refuse() }
    }
    fn remove_directory(&self, _: &str) -> TicketResult<()> { self.refuse() }
    fn remove_tree(&self, _: &str) -> TicketResult<()> { self.refuse() }
    fn rename(&self, source: &str, destination: &str) -> TicketResult<()> {
        if self.can_publish && self.stage(source) && destination == self.cache {
            self.files.rename(source, destination)
        } else { self.refuse() }
    }
    #[cfg(live_store)]
    fn replace_file(&self, path: &str, content: &str) -> TicketResult<()> {
        self.writes.fetch_add(1, Relaxed);
        if self.can_publish && path == self.cache { self.files.replace_file(path, content) }
        else { Err(TicketError::store("read-only listing profile")) }
    }
    fn entries(&self, path: &str) -> TicketResult<Vec<DirectoryEntry>> { self.entries.measure(|| self.files.entries(path)) }
}

fn main() {
    let arguments: Vec<_> = std::env::args().skip(1).collect();
    let [path, cache, workload] = arguments.as_slice() else { panic!("ticket root, index and workload required") };
    let can_publish = std::env::var("SEMIO_LISTING_PROFILE_CACHE").is_ok_and(|allowed| allowed == *cache);
    let store = Observed { cache: cache.clone(), can_publish, ..Default::default() };
    let service = TicketService::new(TicketLayout::new(path), &store, &NullIssueTracker, &SystemClock, &CoordinatorEventSink);
    let elapsed = Instant::now();
    let rows = match workload.as_str() {
        "tickets" => service.summaries_parallel_while(cache, None, None, None, |_| true, || true),
        "interactions" => service.interactions_parallel_while(cache, || true),
        _ => None,
    }.expect("listing completed");
    println!("{workload}\t{}\t{:.3}\t{}", rows.len(), elapsed.elapsed().as_secs_f64()*1000.0, store.writes.load(Relaxed));
    store.metadata.print("metadata");
    store.entries.print("directory read");
    store.index_read.print("cache read");
    store.document_read.print("document read");
}
