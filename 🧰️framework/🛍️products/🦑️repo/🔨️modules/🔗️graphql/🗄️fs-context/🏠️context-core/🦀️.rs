//! 🏛️ Context core of the production context: the filesystem repo context, its construction, accessors, wiring of the ticket, goal and todo aggregates and its readers. See [`super`].

use super::*;
use semio_framework_repo_tickets::NullIssueTracker;

//#region 🗄️FsRepoContext
/// 🗄️ The production context: every aggregate answered from the repository on disk through the
/// domain crate that owns it. Twin of `NewRepoContext` in `🔗️graphql/📦️packages/🐹️go/🩻️context/🐹️.go`.
pub struct FsRepoContext {
    pub(super) root: std::path::PathBuf,
    pub(super) codebase: Codebase,
    cancelled: Option<Box<dyn Fn() -> bool + Send + Sync>>,
}

impl FsRepoContext {
    /// 🆕️ Opens the context of one repository root.
    pub fn open(root: &std::path::Path) -> FsRepoContext {
        FsRepoContext { root: root.to_path_buf(), codebase: Codebase::new(root), cancelled: None }
    }

    /// 🛑️ Observes transport cancellation between records in a collection read.
    pub fn with_cancellation(mut self, cancelled: impl Fn() -> bool + Send + Sync + 'static) -> Self {
        self.cancelled = Some(Box::new(cancelled));
        self
    }

    pub(super) fn may_read(&self) -> bool {
        self.cancelled.as_ref().is_none_or(|cancelled| !cancelled())
    }

    /// 🏠️ The repository root the context reads.
    pub fn root(&self) -> &std::path::Path {
        &self.root
    }

    /// 🗂️ The codebase the context walks.
    pub fn codebase(&self) -> &Codebase {
        &self.codebase
    }

    /// ✍️ The alias the invoking git identity resolves to.
    pub fn author(&self) -> String {
        semio_framework_repo_contributors::git_author_alias(&self.root)
    }

    pub(super) fn slash_root(&self) -> String {
        self.root.display().to_string().replace('\\', "/")
    }

    fn layout(&self) -> TicketLayout {
        TicketLayout::new(format!("{}/{}/{}", self.slash_root(), semio_framework_repo_workspace::SEMIO_DIR_NAME, semio_framework_repo_workspace::REPO_DIR_NAME))
    }

    /// 🎫️ Runs one operation against the ticket domain bound to this repository.
    pub fn with_tickets<R>(&self, kind: McpClientKind, body: impl FnOnce(&TicketService<'_, FileTicketStore, ManagementProviders, TicketSystemClock, CoordinatorEventSink>) -> R) -> R {
        let store = FileTicketStore::new();
        let tracker = semio_framework_repo_providers::system_management_provider();
        let clock = TicketSystemClock;
        let events = CoordinatorEventSink;
        let roots = PlanRoots { repo_root: self.slash_root(), home_dir: std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")).unwrap_or_default().replace('\\', "/") };
        let metadata = InteractionMetadata { author: self.author(), system: (if cfg!(target_os = "macos") { "mac" } else if cfg!(windows) { "windows" } else { "linux" }).into(), checkpoint: VersionControlProvider::current_checkpoint(&semio_framework_repo_providers::system_version_control_provider(), &self.slash_root()).unwrap_or_default() };
        let service = TicketService::new(self.layout(), &store, &tracker, &clock, &events).with_roots(roots).with_mcp_client(kind).with_interaction_metadata(metadata).with_index(self.ticket_index_path());
        body(&service)
    }

    fn cache_file(&self, prefix: &str) -> std::path::PathBuf {
        let identity = self.slash_root().bytes().fold(0xcbf29ce484222325u64, |hash, byte| (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3));
        machine_state::path(&self.root, [".cache", "t", &format!("{prefix}-{identity:016x}.json")], &|name| std::env::var(name).ok())
    }

    /// 🧭️ Where the persisted ticket listing index of this repository lives, routed with the machine's other caches and named by the checkout it describes.
    pub fn ticket_index_path(&self) -> String {
        self.cache_file("tickets").to_string_lossy().replace('\\', "/")
    }

    /// 📇️ Where the persisted todo index and its stamp table live, named like the ticket listing index.
    pub fn todo_index_files(&self) -> IndexFiles {
        IndexFiles { index: self.cache_file("todos"), stamps: self.cache_file("todo-stamps") }
    }

    /// 📚️ Reads ticket storage without assembling interaction metadata or management ports.
    pub(super) fn with_ticket_reads<R>(&self, body: impl FnOnce(&TicketService<'_, FileTicketStore, NullIssueTracker, TicketSystemClock, CoordinatorEventSink>) -> R) -> R {
        body(&TicketService::new(self.layout(), &FileTicketStore::new(), &NullIssueTracker, &TicketSystemClock, &CoordinatorEventSink))
    }

    /// 🗂️ Visits dated ticket records after a key without decoding earlier documents.
    pub fn visit_ticket_page(&self, date: [Option<i64>; 3], after: Option<([i64; 3], &str)>, permit: impl FnMut() -> bool, visit: impl FnMut(Ticket) -> bool) {
        let key = after.map(|([year, month, day], slug)| TicketId::new(year, month, day, slug));
        self.with_ticket_reads(|service| service.visit_page(date, key.as_ref(), permit, visit));
    }

    /// 🔍️ Finds a ticket by its full slug or leaf name without opening a management connection.
    pub fn ticket_for_slug(&self, slug: &str) -> Result<Ticket, ContextError> {
        let cache = self.ticket_index_path();
        self.with_ticket_reads(|service| service.find_by_slug_indexed(&cache, slug)).map_err(|error| ContextError::new(error.message))
    }

    /// 🎯️ Runs one operation against the goal aggregate bound to this repository.
    pub fn with_goals<R>(&self, no_management: bool, body: impl FnOnce(&Goals<'_>) -> R) -> R {
        let store = FsGoalStore::new(&self.root);
        let emitter = CoordinatorEmitter;
        let author = self.author();
        if no_management {
            body(&Goals::new(&store, &NullManagement, &emitter, &author))
        } else {
            body(&Goals::new(&store, &ProviderManagement::system(), &emitter, &author))
        }
    }

    fn start_recorder(&self, folder: &std::path::Path) {
        #[cfg(target_os = "linux")]
        {
            use std::os::unix::process::CommandExt;
            let mark = folder.join("history.spawn");
            let fresh = std::fs::metadata(&mark).and_then(|metadata| metadata.modified()).ok().and_then(|time| time.elapsed().ok()).is_some_and(|age| age < std::time::Duration::from_secs(120));
            if fresh { return; }
            let _ = std::fs::create_dir_all(folder);
            let _ = std::fs::write(&mark, b"");
            if let Ok(program) = std::env::current_exe() {
                let _ = std::process::Command::new(program).args(["todo", "watch"]).current_dir(&self.root).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).process_group(0).spawn();
            }
        }
        #[cfg(not(target_os = "linux"))]
        let _ = folder;
    }

    /// 🎙️ Records the changes of this checkout into the file journal until nobody asks for it, for the `todo watch` process every listing starts where the system keeps no journal of its own.
    pub fn record_changes(&self, stop: &std::sync::atomic::AtomicBool) -> std::io::Result<()> {
        let files = self.todo_index_files();
        semio_framework_repo_todos::record_changes(&self.root, files.index.parent().unwrap_or(&self.root), std::time::Duration::from_secs(21_600), stop)
    }

    pub(super) fn listed_todos(&self) -> Result<Vec<Todo>, semio_framework_repo_todos::TodoError> {
        use std::io::{IsTerminal, Write};
        use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
        let (started, shown, entered) = (std::time::Instant::now(), AtomicBool::new(false), AtomicU64::new(0));
        let terminal = std::io::stderr().is_terminal();
        let observe = |path: &str| {
            if !self.may_read() { return false; }
            let count = entered.fetch_add(1, Ordering::Relaxed) + 1;
            if terminal && count % 64 == 0 && started.elapsed() > std::time::Duration::from_secs(1) {
                shown.store(true, Ordering::Relaxed);
                let _ = write!(std::io::stderr(), "\r\x1b[K🔎️ {count} 📁️ {path}");
            }
            true
        };
        let ensure = |folder: &std::path::Path| self.start_recorder(folder);
        let found = TodoIndex::new(&self.root, self.todo_index_files()).with_observer(&observe).with_recorder(&ensure).list();
        if shown.load(Ordering::Relaxed) { let _ = write!(std::io::stderr(), "\r\x1b[K"); }
        found
    }

    pub(super) fn with_todos<R>(&self, body: impl FnOnce(&Todos<'_>) -> R) -> R {
        let tree = FsTodoTree::new(&self.root);
        let emitter = CoordinatorEmitter;
        let observe = |_: &str| self.may_read();
        let ensure = |folder: &std::path::Path| self.start_recorder(folder);
        let index = TodoIndex::new(&self.root, self.todo_index_files()).with_observer(&observe).with_recorder(&ensure);
        body(&Todos::new(&tree, &emitter, &self.author()).with_observer(&|_| self.may_read()).with_locator(&index))
    }

    pub(super) fn considered(&self) -> CodebaseContext<'_> {
        let mut context = CodebaseContext::new(&self.codebase);
        context.load_bundles();
        context.load_files();
        context
    }

    pub(super) fn read(&self, path: &str) -> Option<String> {
        use std::io::Read;
        let path = self.root.join(path);
        if self.cancelled.is_none() { return std::fs::read_to_string(path).ok(); }
        if !self.may_read() { return None; }
        let mut file = std::fs::File::open(path).ok()?;
        let mut result = Vec::new();
        let mut buffer = [0; 64 * 1024];
        while self.may_read() {
            match file.read(&mut buffer) {
                Ok(0) => return String::from_utf8(result).ok(),
                Ok(size) => result.extend_from_slice(&buffer[..size]),
                Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(_) => return None,
            }
        }
        None
    }

    pub(super) fn ticket(&self, year: i64, month: i64, day: i64, slug: &str) -> Result<Ticket, ContextError> {
        self.with_ticket_reads(|service| service.read(&TicketId::new(year, month, day, slug))).map_err(|error| ContextError::new(error.message))
    }

    pub fn ticket_by_id(&self, id: &str) -> Result<Ticket, ContextError> {
        let id = TicketId::parse(id).map_err(|error| ContextError::new(error.message))?;
        self.ticket(id.year, id.month, id.day, &id.slug)
    }
}
//#endregion 🗄️FsRepoContext
