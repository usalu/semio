//! 🫧️ `shell-surfaces` staging of `shell-async-runners`: RENDERER-WP4 steps S0 and T1, the part of the former chunk that plan Appendix B and C (re-homed by the call graph) assign to this crate.
//!
//! Members of tier-1 crates are methods of their component struct with the lower components as parameters; use-case members stay `impl ShellState` and address the components as `self.<component>.<field>`; a private item that crossed a module boundary was widened to `pub(super)`.

use super::*;

//#region ShellTypes
//#region 🧵️ShellDetached
/// 🧵️ One request the shell hands off and never waits on: the future owns everything it touches and
/// runs on the shared pool (native) or the page's executor (browser), and the frame pump only asks,
/// once per frame, whether it answered — so the guest turn behind it never holds the shell, and with it
/// the frame build, checked out.
pub struct ShellDetached<T> {
    pub answer: std::sync::Arc<std::sync::Mutex<Option<T>>>,
}

#[cfg(not(target_arch = "wasm32"))]
fn store_shell_answer_and_wake<T>(slot: &std::sync::Mutex<Option<T>>, value: T, wake: impl FnOnce()) {
    *slot.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(value);
    wake();
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn detached_answer_is_visible_during_wake() {
    let answer = std::sync::Mutex::new(None);
    store_shell_answer_and_wake(&answer, 42, || assert_eq!(*answer.lock().unwrap(), Some(42)));
}

impl<T: 'static> ShellDetached<T> {
    #[cfg(not(target_arch = "wasm32"))]
    pub fn spawn(request: impl std::future::Future<Output = T> + Send + 'static) -> Self
    where
        T: Send,
    {
        let answer = std::sync::Arc::new(std::sync::Mutex::new(None));
        let slot = answer.clone();
        semio_renderer_wgpu_host_base::spawn_app_task(async move {
            let value = request.await;
            *slot.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(value);
        });
        Self { answer }
    }

    /// 🔔️ Stores the answer before notifying the native frame owner.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn spawn_waking(request: impl std::future::Future<Output = T> + Send + 'static) -> Self
    where
        T: Send,
    {
        Self::spawn_native_waking(semio_framework_async::Lane::Interactive, request)
    }

    /// 📦️ Runs retained file I/O away from interactive work and wakes the host on settlement.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn spawn_io_waking(request: impl std::future::Future<Output = T> + Send + 'static) -> Self
    where
        T: Send,
    {
        Self::spawn_native_waking(semio_framework_async::Lane::Io, request)
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn spawn_native_waking(lane: semio_framework_async::Lane, request: impl std::future::Future<Output = T> + Send + 'static) -> Self
    where
        T: Send,
    {
        let answer = std::sync::Arc::new(std::sync::Mutex::new(None));
        let slot = answer.clone();
        let _ = semio_renderer_wgpu_host_base::KernelPoolFuture::spawn(
            semio_renderer_wgpu_host_base::renderer_worker_pool(), lane, async move {
                let value = request.await;
                store_shell_answer_and_wake(&slot, value, semio_renderer_wgpu_host_base::wake_host);
            },
        );
        Self { answer }
    }

    #[cfg(target_arch = "wasm32")]
    pub fn spawn(request: impl std::future::Future<Output = T> + 'static) -> Self {
        let answer = std::sync::Arc::new(std::sync::Mutex::new(None));
        let slot = answer.clone();
        semio_renderer_wgpu_host_base::spawn_app_task(async move {
            let value = request.await;
            *slot.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(value);
        });
        Self { answer }
    }

    /// 🔔️ Stores a browser answer before requesting a frame.
    #[cfg(target_arch = "wasm32")]
    pub fn spawn_waking(request: impl std::future::Future<Output = T> + 'static) -> Self {
        let answer = std::sync::Arc::new(std::sync::Mutex::new(None));
        let slot = answer.clone();
        semio_renderer_wgpu_host_base::spawn_app_task(async move {
            let value = request.await;
            *slot.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(value);
            semio_renderer_wgpu_program_bridge::wake_js_plugin_reload();
        });
        Self { answer }
    }

    /// 📬️ The answer, once, if it has arrived.
    pub fn take(&self) -> Option<T> {
        self.answer.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take()
    }
}

/// 🖼️ What one owed refresh read off the shell for one app instance: the guest bodies it names, keyed by
/// surface id, each with the host effects its render returned, and the reserved sections it read. A read
/// the refresh no longer wants is handed back by its document's own `Drop`.
pub struct ShellRenderedRefresh {
    pub instance_id: u32,
    pub authored_roster_component: Option<[u8; 32]>,
    pub surfaces: HashMap<String, (Result<UiDocumentLease, semio_renderer_wgpu_program_bridge::ProgramFault>, Vec<semio_framework::kernel::Effect>, Option<String>)>,
    pub catalogue: Option<Result<UiDocumentLease, semio_renderer_wgpu_program_bridge::ProgramFault>>,
    pub engagements: Option<Result<UiDocumentLease, semio_renderer_wgpu_program_bridge::ProgramFault>>,
    pub measures: Option<Result<UiDocumentLease, semio_renderer_wgpu_program_bridge::ProgramFault>>,
    pub tools: Option<(Option<String>, Result<UiDocumentLease, semio_renderer_wgpu_program_bridge::ProgramFault>)>,
}

impl ShellRenderedRefresh {
    /// 🫙️ Nothing read ahead: every wanted body and section is read by the refresh itself.
    pub fn empty(instance_id: u32) -> Self {
        Self { instance_id, authored_roster_component: None, surfaces: HashMap::new(), catalogue: None, engagements: None, measures: None, tools: None }
    }
}

//#endregion 🧵️ShellDetached
#[cfg(not(target_arch = "wasm32"))]
/// 🔄️ A retained-waker future polled once per shared-pool turn; no worker waits for completion.
pub struct ShellPoolFuture {
    pub pool: WorkerPool,
    pub lane: Lane,
    pub future: std::sync::Mutex<Option<std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send>>>>,
    pub scheduled: std::sync::atomic::AtomicBool,
    pub notified: std::sync::atomic::AtomicBool,
    pub cancelled: std::sync::atomic::AtomicBool,
}

#[cfg(not(target_arch = "wasm32"))]
impl ShellPoolFuture {
    pub fn spawn(pool: WorkerPool, lane: Lane, future: impl std::future::Future<Output = ()> + Send + 'static) -> std::sync::Arc<Self> {
        let task = std::sync::Arc::new(Self {
            pool,
            lane,
            future: std::sync::Mutex::new(Some(Box::pin(future))),
            scheduled: std::sync::atomic::AtomicBool::new(false),
            notified: std::sync::atomic::AtomicBool::new(true),
            cancelled: std::sync::atomic::AtomicBool::new(false),
        });
        task.schedule();
        task
    }

    pub fn schedule(self: &std::sync::Arc<Self>) {
        self.notified.store(true, std::sync::atomic::Ordering::Release);
        if self.cancelled.load(std::sync::atomic::Ordering::Acquire) || self.scheduled.swap(true, std::sync::atomic::Ordering::AcqRel) {
            return;
        }
        let task = self.clone();
        self.pool.submit(self.lane, Box::new(move || task.run_turn()));
    }

    pub fn run_turn(self: std::sync::Arc<Self>) {
        self.notified.store(false, std::sync::atomic::Ordering::Release);
        let future = self.future.lock().expect("ShellPoolFuture mutex poisoned").take();
        if let Some(mut future) = future {
            if !self.cancelled.load(std::sync::atomic::Ordering::Acquire) {
                let waker = std::task::Waker::from(self.clone());
                let mut context = std::task::Context::from_waker(&waker);
                if std::future::Future::poll(future.as_mut(), &mut context).is_pending() && !self.cancelled.load(std::sync::atomic::Ordering::Acquire) {
                    *self.future.lock().expect("ShellPoolFuture mutex poisoned") = Some(future);
                }
            }
        }
        self.scheduled.store(false, std::sync::atomic::Ordering::Release);
        if self.notified.load(std::sync::atomic::Ordering::Acquire) && self.future.lock().expect("ShellPoolFuture mutex poisoned").is_some() {
            self.schedule();
        }
    }

    pub fn cancel(&self) {
        self.cancelled.store(true, std::sync::atomic::Ordering::Release);
        self.future.lock().expect("ShellPoolFuture mutex poisoned").take();
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl std::task::Wake for ShellPoolFuture {
    fn wake(self: std::sync::Arc<Self>) {
        self.schedule();
    }

    fn wake_by_ref(self: &std::sync::Arc<Self>) {
        self.schedule();
    }
}

/// 🗂️ The approved catalog location and exact plugin generation for a stored artifact read.
#[cfg(not(target_arch = "wasm32"))]
pub struct NativeLinkedFile {
    pub document_id: String,
    pub schema: String,
    pub name: String,
    pub target: String,
    pub plugin_id: String,
    pub app_id: String,
    pub admitted_at_ms: u64,
    pub artifact: semio_framework_artifact_reference::ArtifactRef,
    pub program: semio_renderer_wgpu_program_bridge::ProgramBridgeEntry,
}

#[cfg(not(target_arch = "wasm32"))]
impl NativeLinkedFile {
    pub fn matches_row(&self, document_id: &str, schema: &str, name: &str, target: &str, plugin_id: &str, app_id: &str, admitted_at_ms: u64) -> bool {
        self.document_id == document_id && self.schema == schema && self.name == name &&
            self.target == target && self.plugin_id == plugin_id && self.app_id == app_id && self.admitted_at_ms == admitted_at_ms
    }

    pub fn matches_runtime_descriptor(&self, program: &semio_renderer_wgpu_program_bridge::ProgramBridgeEntry) -> bool {
        program.plugin_id == self.plugin_id && program.package_id == self.program.package_id &&
            program.component_sha256.is_some() && program.component_sha256 == self.program.component_sha256 &&
            program.wasm_artifact_path() == self.program.wasm_artifact_path() && program.manifest == self.program.manifest &&
            program.native_consumes() == self.program.native_consumes() && program.native_artifact_kinds() == self.program.native_artifact_kinds()
    }

    pub fn matches_program(&self, program: &semio_renderer_wgpu_program_bridge::ProgramBridgeEntry) -> bool {
        let mut apps = program.manifest.apps.iter().filter(|app| app.id == self.app_id);
        program.plugin_id == self.plugin_id && program.native_generation_is_active() && program.same_native_identity(&self.program) &&
            apps.next().is_some_and(|app| app.role == semio_framework::manifest::AppRole::Editor && app.io.artifact_schema == self.schema && app.dialect == self.artifact.dialect) &&
            apps.next().is_none()
    }
}

/// 🪪️ A live mounted source whose complete identity was captured by the linked reader.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone)]
pub struct NativeLinkedActor {
    pub program: semio_renderer_wgpu_program_bridge::ProgramBridgeEntry,
    pub app_id: String,
    pub instance: u32,
}

/// 🗺️ The shell's selected local runtime manifest for a reader that is not resident.
#[cfg(not(target_arch = "wasm32"))]
pub struct NativeLinkedRuntime {
    pub modules_root: std::path::PathBuf,
    pub plugin_filter: String,
}

/// 🔏️ What the shell must still own before it can return the detached snapshot.
#[cfg(not(target_arch = "wasm32"))]
pub enum NativeLinkedReadSource {
    Blob(crate::NativeCatalogDocument),
    Mounted { actor: NativeLinkedActor, document: String, revision: u64, is_live: std::sync::Arc<dyn Fn() -> bool + Send + Sync> },
    Kept { file: Box<NativeLinkedFile>, observed_actors: Vec<NativeLinkedActor>, runtime: Option<NativeLinkedRuntime> },
}

/// 📬️ What one detached shell I/O operation answers with; the shell takes it on a later frame, so no operation ever holds the interaction while a person is still choosing.
pub enum ShellIoCompletion {
    Actions(Vec<ActionDescriptor>),
    Import(PickedImport),
    #[cfg(target_arch = "wasm32")]
    PickSelection(HeldPickSelection),
    MediaFrames { owner: (String, u32), controller_id: String, frames: Vec<ActionDescriptor> },
    #[cfg(not(target_arch = "wasm32"))]
    LinkedArtifactRead {
        requester: semio_renderer_wgpu_program_bridge::ProgramBridgeEntry,
        requester_live: std::sync::Arc<dyn Fn() -> bool + Send + Sync>,
        owner: (String, u32),
        capture: Option<(String, u32)>,
        controller_id: String,
        request: u64,
        answer: Result<(Vec<u8>, NativeLinkedReadSource), &'static str>,
    },
    #[cfg(not(target_arch = "wasm32"))]
    LinkedArtifact {
        requester_live: std::sync::Arc<dyn Fn() -> bool + Send + Sync>,
        owner: (String, u32),
        capture: Option<(String, u32)>,
        controller_id: String,
        source: Option<NativeLinkedReadSource>,
        answer: Result<semio_framework::kernel::InvocationResult, semio_renderer_wgpu_program_bridge::ProgramFault>,
    },
    Program(Result<(), semio_renderer_wgpu_program_bridge::ProgramFault>),
    Finished,
}

/// ⏳️ One detached operation the shell still awaits.
pub struct PendingShellIo {
    pub receiver: std::sync::mpsc::Receiver<ShellIoCompletion>,
    pub answered: std::sync::Arc<std::sync::atomic::AtomicBool>,
    #[cfg(not(target_arch = "wasm32"))]
    pub task: Option<std::sync::Arc<ShellPoolFuture>>,
}

impl PendingShellIo {
    /// 🎟️ A pending operation without its task, paired with the one answer it owes.
    pub fn channel() -> (Self, ShellIoAnswer) {
        let (sender, receiver) = std::sync::mpsc::channel();
        let answered = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        (
            Self {
                receiver,
                answered: answered.clone(),
                #[cfg(not(target_arch = "wasm32"))]
                task: None,
            },
            ShellIoAnswer { sender, answered },
        )
    }

    pub fn is_answered(&self) -> bool {
        self.answered.load(std::sync::atomic::Ordering::Acquire)
    }
}

/// ✉️ The producing half of one [`PendingShellIo`]; dropping it unanswered settles the operation as finished.
pub struct ShellIoAnswer {
    sender: std::sync::mpsc::Sender<ShellIoCompletion>,
    answered: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

impl ShellIoAnswer {
    pub fn send(self, completion: ShellIoCompletion) {
        let _ = self.sender.send(completion);
    }
}

impl Drop for ShellIoAnswer {
    fn drop(&mut self) {
        self.answered.store(true, std::sync::atomic::Ordering::Release);
    }
}

//#endregion ShellTypes

