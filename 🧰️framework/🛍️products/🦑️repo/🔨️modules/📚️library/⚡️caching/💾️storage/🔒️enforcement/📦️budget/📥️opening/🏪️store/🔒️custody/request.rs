//! 📥️ Opens one existing graph store through its image, mapping and journal queues.

use crate::{GraphStoreLeaseKeys,GraphStoreRead};
use semio_framework_repo_cache_store::{named_entry,observation_error,read_charge_record,Charge,GraphReservationError};
use semio_framework_process_lease_transaction::{LeaseTransactionError,NamespaceFenceError,QueueRegistration,QueuedRead,require_namespace_open};
use std::path::Path;
use std::sync::atomic::{AtomicU64,Ordering};
use std::sync::LazyLock;
use std::time::{Duration,Instant};

/// 🔁️ The bounded retry of a transient lease refusal, declared in `contention.json`.
struct Retry { initial:u64, maximum:u64, budget:Duration, notice:Duration }

static RETRY:LazyLock<Retry>=LazyLock::new(|| {
    let source=include_str!("contention.json");
    let document=semio_framework_schema_validator::parse_bounded_buffer(source,semio_framework_schema_validator::JsonBufferBounds::for_bytes(source.len()),&||false).expect("lease contention declaration");
    let rule=&document["transientRetry"];
    let field=|name:&str|rule[name].as_u64().expect("lease contention bound");
    Retry { initial:field("initialMilliseconds"), maximum:field("maximumMilliseconds"), budget:Duration::from_millis(field("budgetMilliseconds")), notice:Duration::from_millis(field("noticeMilliseconds")) }
});

fn transient(error:&GraphReservationError)->bool {
    matches!(error,GraphReservationError::Unavailable(semio_framework_repo_cache_store::UnavailableCheck::LeaseTransaction))
}

/// ⏳️ Paces the retries of one queued step: exponential delay up to the declared maximum, a progress notice per interval, an end at the declared budget.
struct Pace { began:Instant, delay:u64, noticed:Option<Instant> }

impl Pace {
    fn new()->Self { Self { began:Instant::now(), delay:RETRY.initial, noticed:None } }
}

static SERIAL: AtomicU64 = AtomicU64::new(0);

/// 💽️ Selects the declared native partition backend.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GraphStoreBackend { Directory, Mounted }

impl GraphStoreBackend {
    fn observe(self, grants: &crate::GraphImageReadLeases<'_>, filesystem: u64, capacity: u64,
        deadline: Instant, cancelled: &dyn Fn() -> bool) -> Result<crate::GraphAttachment, GraphReservationError> {
        match self {
            Self::Directory => grants.observe_directory(filesystem, capacity, cancelled),
            #[cfg(target_os = "macos")]
            Self::Mounted => grants.observe_mounted(filesystem, capacity, deadline, cancelled),
            #[cfg(not(target_os = "macos"))]
            Self::Mounted => { let _ = deadline; Err(GraphReservationError::Unsupported) }
        }
    }
}

/// 📔️ How a read holds the storage journal: queued behind its writers, or lease-free through the append-only prefix of the committed lines.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum JournalCustody { Held, Snapshot }

/// 🧭️ The original partition location, machine lease namespace and graph storage policy.
pub struct GraphStoreRequest<'a> {
    pub backend: GraphStoreBackend,
    pub image: &'a Path,
    pub namespace: &'a Path,
    pub filesystem_bytes: u64,
    pub capacity_bytes: u64,
    pub artifact_bytes: u64,
}

fn refusal(error: LeaseTransactionError) -> GraphReservationError {
    match error {
        LeaseTransactionError::Invalid => GraphReservationError::Invalid,
        LeaseTransactionError::Cancelled => GraphReservationError::Cancelled,
        LeaseTransactionError::Busy => GraphReservationError::LeaseBusy,
        LeaseTransactionError::Unavailable => GraphReservationError::Unavailable(semio_framework_repo_cache_store::UnavailableCheck::LeaseTransaction),
    }
}

fn namespace_refusal(error: NamespaceFenceError) -> GraphReservationError {
    match error {
        NamespaceFenceError::Pending => GraphReservationError::LeaseBusy,
        NamespaceFenceError::Changed => GraphReservationError::Changed,
        NamespaceFenceError::Cancelled => GraphReservationError::Cancelled,
        NamespaceFenceError::Invalid => GraphReservationError::Invalid,
        NamespaceFenceError::Unavailable => GraphReservationError::Unavailable(crate::UnavailableCheck::LeaseNamespaceDirectory),
    }
}

/// ⏱️ The short class of a queued resource that a lease-wait span names: the fixed image, the storage mapping or the storage journal.
fn resource_class(resource: &str) -> &'static str {
    if resource.starts_with("native-fixed-image:") { "image" }
    else if resource.starts_with(semio_framework_repo_cache_store::mapping_resource_prefix()) { "mapping" }
    else if resource.starts_with("native-storage:") { "journal" }
    else { "other" }
}

struct Queue<'a> {
    directory: &'a Path,
    owner: String,
    cancelled: &'a dyn Fn()->bool,
    progress: &'a dyn Fn(&str),
}

impl Queue<'_> {
    fn wait(&self) -> Result<(),GraphReservationError> {
        if (self.cancelled)() { return Err(GraphReservationError::Cancelled); }
        std::thread::sleep(Duration::from_millis(10));
        Ok(())
    }

    fn retry(&self, pace:&mut Pace, resource:&str, error:GraphReservationError) -> Result<(),GraphReservationError> {
        if !transient(&error) || pace.began.elapsed()>=RETRY.budget || (self.cancelled)() { return Err(error); }
        if pace.noticed.is_none_or(|at| at.elapsed()>=RETRY.notice) { (self.progress)(resource); pace.noticed=Some(Instant::now()); }
        std::thread::sleep(Duration::from_millis(pace.delay));
        pace.delay=(pace.delay*2).min(RETRY.maximum);
        Ok(())
    }

    fn with_read<R>(&self, resource: &str, body: impl FnOnce(QueuedRead<'_>)->Result<R,GraphReservationError>) -> Result<R,GraphReservationError> {
        (self.progress)(resource);
        let mut pace = Pace::new();
        let mut registration = loop {
            match QueueRegistration::try_publish_reader(self.directory,resource,&self.owner,self.cancelled) {
                Ok(value) => break value,
                Err(LeaseTransactionError::Busy) => self.wait()?,
                Err(error) => self.retry(&mut pace,resource,refusal(error))?,
            }
        };
        let mut pace = Pace::new();
        let mut notice = Instant::now();
        let profiled = std::env::var("SEMIO_REPO_PROFILE").is_ok_and(|value| !matches!(value.to_ascii_lowercase().as_str(), "" | "0" | "off" | "false"));
        let mut waiting = false;
        let result = loop {
            match registration.try_grant(self.cancelled) {
                Ok(Some(grant)) => {
                    if waiting { (self.progress)("profile:end:lease-wait"); }
                    break body(grant)
                }
                Ok(None) => {
                    if profiled && !waiting { waiting = true; (self.progress)(&format!("profile:begin:lease-wait.{}",resource_class(resource))); }
                    if notice.elapsed() >= Duration::from_secs(1) { (self.progress)(resource); notice = Instant::now(); }
                    if let Err(error) = self.wait() { if waiting { (self.progress)("profile:end:lease-wait"); } break Err(error); }
                }
                Err(error) => {
                    let refused = refusal(error);
                    match self.retry(&mut pace,resource,refused) {
                        Ok(()) => (),
                        Err(refused) => { if waiting { (self.progress)("profile:end:lease-wait"); } break Err(refused) }
                    }
                }
            }
        };
        let closed = registration.close().map_err(refusal);
        let value = result?;
        match closed {
            Err(error) if transient(&error) => (self.progress)(resource),
            other => other?,
        }
        Ok(value)
    }
}

pub(crate) fn with_content_read<T>(directory: &Path, resource: &str, cancelled: &dyn Fn() -> bool,
    progress: &dyn Fn(&str), observe: impl FnOnce() -> Result<T, GraphReservationError>) -> Result<T, GraphReservationError> {
    let queue = Queue { directory, owner: format!("graph-{}", SERIAL.fetch_add(1, Ordering::Relaxed)), cancelled, progress };
    queue.with_read(resource, |grant| {
        if !grant.covers(directory, resource) { return Err(GraphReservationError::Changed); }
        let result = observe()?;
        if !grant.covers(directory, resource) { return Err(GraphReservationError::Changed); }
        Ok(result)
    })
}

pub(crate) fn with_namespace_identity<R>(directory: &Path, cancelled: &dyn Fn() -> bool,
    body: impl FnOnce() -> Result<R, GraphReservationError>) -> Result<R, GraphReservationError> {
    let identity = || {
        let entry = named_entry(directory, cancelled)?;
        if !entry.directory { return Err(GraphReservationError::Unavailable(semio_framework_repo_cache_store::UnavailableCheck::LeaseNamespaceDirectory)); }
        Ok(entry.physical_identity())
    };
    if cancelled() { return Err(GraphReservationError::Cancelled); }
    let anchor = semio_framework_filesystem_workspace::ObservedDirectory::open(directory).map_err(observation_error)?;
    let before = anchor.identity().map_err(observation_error)?;
    if identity()? != before { return Err(GraphReservationError::Changed); }
    let value = body()?;
    match identity() {
        Ok(after) if after == before => Ok(value),
        Err(GraphReservationError::Cancelled) => Err(GraphReservationError::Cancelled),
        _ => Err(GraphReservationError::Changed),
    }
}

impl GraphStoreRequest<'_> {
    /// 🔏️ Runs a bounded observation with all three canonical queued reads alive through the callback.
    pub fn read<R>(&self, deadline: Instant, cancelled: &dyn Fn()->bool, progress: &dyn Fn(&str),
        body: impl FnOnce(&GraphStoreRead<'_>)->Result<R,GraphReservationError>) -> Result<R,GraphReservationError> {
        self.read_charge(Charge::Graph,JournalCustody::Held,deadline,cancelled,progress,body)
    }

    /// 📖️ Reads a sealed graph document under image and mapping custody with an append-only journal snapshot.
    pub fn read_document<R>(&self, deadline: Instant, cancelled: &dyn Fn()->bool, progress: &dyn Fn(&str),
        body: impl FnOnce(&GraphStoreRead<'_>)->Result<R,GraphReservationError>) -> Result<R,GraphReservationError> {
        self.read_charge(Charge::Graph,JournalCustody::Snapshot,deadline,cancelled,progress,body)
    }

    pub(crate) fn read_charge<R>(&self, charge:Charge, journal:JournalCustody, deadline:Instant, cancelled:&dyn Fn()->bool, progress:&dyn Fn(&str),
        body: impl FnOnce(&GraphStoreRead<'_>)->Result<R,GraphReservationError>) -> Result<R,GraphReservationError> {
        let cancelled = || cancelled() || Instant::now() >= deadline;
        if cancelled() { return Err(GraphReservationError::Cancelled); }
        if self.filesystem_bytes == 0 || self.artifact_bytes == 0 || self.filesystem_bytes > self.capacity_bytes || self.artifact_bytes > self.capacity_bytes {
            return Err(GraphReservationError::Invalid);
        }
        let keys = GraphStoreLeaseKeys::for_image(self.image)?;
        let queue = Queue { directory:self.namespace, owner:format!("graph-{}",SERIAL.fetch_add(1,Ordering::Relaxed)), cancelled:&cancelled, progress };
        with_namespace_identity(self.namespace, &cancelled, || queue.with_read(keys.image(),|outer| queue.with_read(keys.mapping(),|inner| {
            let grants = keys.bind(self.namespace,outer,inner)?;
            let attachment = self.backend.observe(&grants, self.filesystem_bytes, self.capacity_bytes, deadline, &cancelled)?;
            if journal == JournalCustody::Snapshot {
                let read = grants.recover_charge(attachment,None,self.capacity_bytes,self.artifact_bytes,charge,&cancelled)?;
                let value = body(&read)?;
                read.recheck(&cancelled)?;
                return Ok(value);
            }
            let resource = attachment.journal_resource().to_owned();
            queue.with_read(&resource,|held| {
                let read = grants.recover_charge(attachment,Some(held),self.capacity_bytes,self.artifact_bytes,charge,&cancelled)?;
                let value = body(&read)?;
                read.recheck(&cancelled)?;
                Ok(value)
            })
        })))
    }
}


/// 🗝️ Opens the existing lease partition under its control queue for a nested store read.
pub struct LeaseNamespaceRequest<'a> {
    pub backend: GraphStoreBackend,
    pub image: &'a Path,
    pub control_directory: &'a Path,
    pub filesystem_bytes: u64,
    pub capacity_bytes: u64,
}

impl LeaseNamespaceRequest<'_> {
    /// 📂️ Keeps the image transaction alive and checks its mapping on each side of the callback.
    pub fn read<R>(&self, deadline: Instant, cancelled: &dyn Fn() -> bool, progress: &dyn Fn(&str),
        body: impl FnOnce(&Path) -> Result<R, GraphReservationError>) -> Result<R, GraphReservationError> {
        self.read_controlled(Some(deadline), &|| Ok(deadline), false, cancelled, progress, body)
    }

    #[cfg(target_os = "macos")]
    fn read_fresh<R>(&self, lifetime:Option<Instant>, cancelled:&dyn Fn()->bool, progress:&dyn Fn(&str),
        body:impl FnOnce(&Path)->Result<R,GraphReservationError>)->Result<R,GraphReservationError>{
        self.read_controlled(lifetime, &|| semio_framework_repo_cache_store::inventory_deadline(lifetime).ok_or(GraphReservationError::Cancelled), true, cancelled, progress, body)
    }

    fn read_controlled<R>(&self,lifetime:Option<Instant>,observation:&dyn Fn()->Result<Instant,GraphReservationError>,fresh:bool,cancelled:&dyn Fn()->bool,progress:&dyn Fn(&str),
        body:impl FnOnce(&Path)->Result<R,GraphReservationError>)->Result<R,GraphReservationError>{
        let cancelled = || cancelled() || lifetime.is_some_and(|deadline| Instant::now() >= deadline);
        if cancelled() { return Err(GraphReservationError::Cancelled); }
        if self.filesystem_bytes == 0 || self.filesystem_bytes > self.capacity_bytes { return Err(GraphReservationError::Invalid); }
        let keys = GraphStoreLeaseKeys::for_image(self.image)?;
        let check_admission = || require_namespace_open(self.control_directory, self.image, &cancelled).map_err(namespace_refusal);
        check_admission()?;
        let queue = Queue { directory: self.control_directory, owner: format!("lease-{}", SERIAL.fetch_add(1, Ordering::Relaxed)), cancelled: &cancelled, progress };
        with_namespace_identity(self.control_directory, &cancelled, || queue.with_read(keys.image(), |image| {
            check_admission()?;
            let attachment = queue.with_read(keys.mapping(), |mapping| {
                let grants = keys.bind(self.control_directory, image.reborrow(), mapping)?;
                self.backend.observe(&grants, self.filesystem_bytes, self.capacity_bytes, observation()?, &cancelled)
            })?;
            let namespace = attachment.root().join("data");
            with_namespace_identity(&namespace, &cancelled, || {
                let value = body(&namespace)?;
                if cancelled() { return Err(GraphReservationError::Cancelled); }
                queue.with_read(keys.mapping(), |mapping| {
                    let grants = keys.bind(self.control_directory, image.reborrow(), mapping)?;
                    #[cfg(target_os = "macos")]
                    if fresh { attachment.recheck_at(observation()?,&cancelled)?; } else { attachment.recheck(&cancelled)?; }
                    #[cfg(not(target_os = "macos"))]
                    { let _=fresh; attachment.recheck(&cancelled)?; }
                    grants.recheck()?;
                    Ok(value)
                })
            })
        }))
    }
}

/// 🗄️ Reads the existing graph using the partition sizes admitted by the repository ledger.
pub(crate) fn read_budgeted_repository_charge<R>(budget: &semio_framework_repo_cache_budget::RepositoryBudget, charge:Charge, journal:JournalCustody,
    budget_root: &Path, backend: GraphStoreBackend, deadline: Instant, cancelled: &dyn Fn() -> bool,
    progress: &dyn Fn(&str), settled_boot: bool, body: impl FnOnce(&GraphStoreRead<'_>) -> Result<R, GraphReservationError>) -> Result<R, GraphReservationError> {
    let partition = |id| {
        let partition = budget.partitions.get(id).ok_or(GraphReservationError::Invalid)?;
        let relative = Path::new(&partition.directory).strip_prefix(".cache/b").map_err(|_| GraphReservationError::Invalid)?;
        Ok::<_, GraphReservationError>((budget_root.join(relative), partition))
    };
    let (lease_image, leases) = partition("leases")?;
    let (graph_image, graph) = partition(charge.partition())?;
    let control = budget_root.join("c");
    let lease = LeaseNamespaceRequest { backend, image: &lease_image, control_directory: &control,
        filesystem_bytes: leases.filesystem_bytes, capacity_bytes: leases.capacity_bytes };
    lease.read(deadline, cancelled, progress, |namespace| {
        let boot = if settled_boot { Some(crate::boot::BootAuthority::observe(namespace, cancelled)?) } else { None };
        let store = GraphStoreRequest { backend, image: &graph_image, namespace, filesystem_bytes: graph.filesystem_bytes,
            capacity_bytes: graph.capacity_bytes, artifact_bytes: graph.maximum_artifact_bytes };
        let result = store.read_charge(charge, journal, deadline, cancelled, progress, body)?;
        if let Some(boot) = boot { boot.recheck(cancelled)?; }
        Ok(result)
    })
}

pub(crate) fn read_compiler_partition<R>(budget_root:&Path,backend:GraphStoreBackend,deadline:Instant,
    cancelled:&dyn Fn()->bool,progress:&dyn Fn(&str),
    body:impl FnOnce(&semio_framework_filesystem_workspace::Workspace,&dyn Fn()->bool)->Result<R,GraphReservationError>
)->Result<R,GraphReservationError>{
    compiler_partition(budget_root,backend,deadline,Some(deadline),cancelled,progress,false,|anchor,_,stop|body(anchor,stop))
}

/// 🪪️ A compiler mount held only while its original image and mapping grants are borrowed.
#[cfg(target_os = "macos")]
pub struct CompilerMount<'a>{root:&'a Path}
#[cfg(target_os = "macos")]
impl CompilerMount<'_>{
    /// 📍️ Borrows the exact case-sensitive mounted store under the enclosing custody.
    pub fn root(&self)->&Path{self.root}
}

/// 🔒️ Holds the published compiler image and mapping while its callback runs.
#[cfg(target_os = "macos")]
pub fn with_mounted_compiler_partition<R>(budget_root:&Path,lifetime:Option<Instant>,cancelled:&dyn Fn()->bool,progress:&dyn Fn(&str),
    body:impl FnOnce(&CompilerMount<'_>,&dyn Fn()->bool)->Result<R,GraphReservationError>
)->Result<R,GraphReservationError>{
    let deadline=semio_framework_repo_cache_store::inventory_deadline(lifetime).ok_or(GraphReservationError::Cancelled)?;
    compiler_partition(budget_root,GraphStoreBackend::Mounted,deadline,lifetime,cancelled,progress,true,|_,root,stop|body(&CompilerMount{root},stop))
}

fn compiler_partition<R>(budget_root:&Path,backend:GraphStoreBackend,deadline:Instant,lifetime:Option<Instant>,
    cancelled:&dyn Fn()->bool,progress:&dyn Fn(&str),case_sensitive:bool,
    body:impl FnOnce(&semio_framework_filesystem_workspace::Workspace,&Path,&dyn Fn()->bool)->Result<R,GraphReservationError>
)->Result<R,GraphReservationError>{
    use GraphReservationError::{Cancelled,Changed,Invalid,Unavailable};
    use semio_framework_filesystem_workspace::Workspace;
    let cancelled=||cancelled()||lifetime.is_some_and(|end|Instant::now()>=end);
    let observation=|| {
        #[cfg(target_os = "macos")]
        if case_sensitive { return semio_framework_repo_cache_store::inventory_deadline(lifetime).ok_or(Cancelled); }
        Ok(deadline)
    };
    let budget=Workspace::new(budget_root).map_err(observation_error)?;
    let partition=|selected:&str|{
        let (_,directory)=semio_framework_repo_cache_budget::RepositoryBudget::partition_directories().find(|(id,_)|*id==selected).ok_or(Invalid)?;
        let relative=directory.strip_prefix(".cache/b/").ok_or(Invalid)?;
        let path=format!("{relative}/image.json");
        let facts=budget.entry_facts(&path,&cancelled).map_err(observation_error)?.ok_or(Unavailable(semio_framework_repo_cache_store::UnavailableCheck::CompilerPartitionReceipt))?;
        let bytes=read_charge_record(&budget,&path,4096,&facts,&cancelled)?;
        let text=std::str::from_utf8(&bytes).map_err(|_|Invalid)?;
        let receipt=semio_framework_schema_validator::parse_bounded_buffer(text,
            semio_framework_schema_validator::JsonBufferBounds::for_bytes(4096),&cancelled).map_err(|_|if cancelled(){Cancelled}else{Invalid})?;
        let filesystem=receipt["filesystemBytes"].as_u64().ok_or(Invalid)?;
        let ceiling=receipt["maximumPhysicalBytes"].as_u64().ok_or(Invalid)?;
        Ok::<_,GraphReservationError>((budget_root.join(relative),filesystem,ceiling,path,facts))
    };
    let (lease,lease_size,lease_ceiling,lease_receipt,lease_facts)=partition("leases")?;
    let (rust,rust_size,rust_ceiling,rust_receipt,rust_facts)=partition("rust")?;
    let control=budget_root.join("c");
    let lease=LeaseNamespaceRequest{backend,image:&lease,control_directory:&control,filesystem_bytes:lease_size,capacity_bytes:lease_ceiling};
    let checked=||{
        for (path,expected) in [(&lease_receipt,&lease_facts),(&rust_receipt,&rust_facts)]{
            if budget.entry_facts(path,&cancelled).map_err(observation_error)?.as_ref()!=Some(expected){return Err(Changed);}
        }
        Ok(())
    };
    let execute=|namespace:&Path|{
        let keys=GraphStoreLeaseKeys::for_image(&rust)?;
        let queue=Queue {directory:namespace,owner:format!("compiler-{}",SERIAL.fetch_add(1,Ordering::Relaxed)),cancelled:&cancelled,progress};
        with_namespace_identity(namespace,&cancelled,||queue.with_read(keys.image(),|image|queue.with_read(keys.mapping(),|mapping|{
            let grants=keys.bind(namespace,image,mapping)?;
            progress("compiler-held-mapping");
            let attachment=backend.observe(&grants,rust_size,rust_ceiling,observation()?,&cancelled)?;
            progress("compiler-attached-volume");
            checked()?;
            if case_sensitive {
                if rust_ceiling.checked_sub(rust_size)!=Some(1_048_576){return Err(Invalid);}
                #[cfg(target_os = "macos")]
                attachment.require_compiler_mount(observation()?,&cancelled)?;
                #[cfg(not(target_os = "macos"))]
                return Err(GraphReservationError::Unsupported);
            }
            let anchor=Workspace::new(attachment.root()).map_err(observation_error)?;
            let value=body(&anchor,attachment.root(),&cancelled)?;
            #[cfg(target_os = "macos")]
            if case_sensitive { attachment.require_compiler_mount(observation()?,&cancelled)?; }
            #[cfg(target_os = "macos")]
            if case_sensitive { attachment.recheck_at(observation()?,&cancelled)?; } else { attachment.recheck(&cancelled)?; }
            #[cfg(not(target_os = "macos"))]
            attachment.recheck(&cancelled)?;
            grants.recheck()?;
            checked()?;
            Ok(value)
        })))
    };
    #[cfg(target_os = "macos")]
    if case_sensitive { return lease.read_fresh(lifetime,&cancelled,progress,execute); }
    lease.read(deadline,&cancelled,progress,execute)
}

#[cfg(test)]
#[path = "🧪️tests/contention.rs"]
mod contention;
