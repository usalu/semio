//! 📎️ Picker tasks for declared paged natural-file actions.
use super::*;
use semio_framework::kernel::{NaturalSourceWireAction, NaturalSourceWireDeclaration};
#[cfg(not(target_arch = "wasm32"))]
use std::{collections::VecDeque, fs::File, io::Read, path::PathBuf};
use std::sync::{Arc, atomic::{AtomicU64, Ordering}};

/// 🔗️ The files of one operation read as one source, each opened when the one before it ends.
#[cfg(not(target_arch = "wasm32"))]
pub struct JoinedFiles {
    paths: VecDeque<PathBuf>,
    open: Option<File>,
}

#[cfg(not(target_arch = "wasm32"))]
impl JoinedFiles {
    pub fn new(paths: Vec<PathBuf>) -> Self {
        Self { paths: paths.into(), open: None }
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Read for JoinedFiles {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        loop {
            if let Some(file) = self.open.as_mut() {
                let count = file.read(buffer)?;
                if count != 0 || buffer.is_empty() {
                    return Ok(count);
                }
                self.open = None;
            }
            let Some(path) = self.paths.pop_front() else { return Ok(0) };
            self.open = Some(File::open(path)?);
        }
    }
}

/// 🏃️ One running operation; dropping it requests cancellation of its guest job.
pub struct NaturalActionTask {
    pub id: u64,
    pub name: String,
    pub owner: (String, u32),
    pub controller: String,
    pub program: ProgramBridgeEntry,
    pub observed: (u64, u64),
    pub cancel: CancelToken,
    pub progress: Arc<(AtomicU64, AtomicU64)>,
    pub answer: ShellDetached<(Result<bool, String>, Option<Vec<u8>>, bool)>,
}

impl Drop for NaturalActionTask {
    fn drop(&mut self) {
        self.cancel.cancel_now();
    }
}

/// 🪪️ A declared picker waiting for its owner lane.
pub struct NaturalActionRequest {
    pub id: u64,
    pub owner: (String, u32),
    pub controller: String,
    pub program: ProgramBridgeEntry,
    pub action: String,
    pub spec: crate::natural_file_plan::NaturalFileAction,
    pub args: Option<semio_framework::DslValue>,
    pub multiple: bool,
}

/// 📂️ Selects and streams the declared files under one cancellable owner lane.
pub fn start_picker(id: u64, request: NaturalActionRequest) -> NaturalActionTask {
    #[cfg(not(target_arch = "wasm32"))]
    use crate::natural_file_plan::{plan_natural_files, NaturalFileItem};
    let NaturalActionRequest { id: _, owner, controller, program, action, spec, args, multiple } = request;
    let identity = program.clone();
    let name = action.clone();
    let instance = owner.1;
    let cancel = CancelToken::root_now();
    let worker_cancel = cancel.clone();
    let progress = Arc::new((AtomicU64::new(0), AtomicU64::new(0)));
    let worker_progress = Arc::clone(&progress);
    #[cfg(not(target_arch = "wasm32"))]
    let answer = ShellDetached::spawn_waking(async move {
        let mut notice = None;
        let result = async {
            let extensions = spec.accept.iter().map(|value| value.trim_start_matches('.').to_owned()).collect();
            let paths = ui_host::select_native_paths(ui_host::NativeFileDialogRequest::open(extensions, multiple)).await;
            if worker_cancel.is_cancelled_now() || paths.is_empty() { return Ok(false); }
            let mut files = Vec::new();
            for path in paths {
                let size = std::fs::metadata(&path).map_err(|error| error.to_string())?.len();
                let name = path.file_name().and_then(|name| name.to_str()).ok_or("natural-source.file-name")?.to_owned();
                files.push(NaturalFileItem { handle: path, name, media_type: String::new(), size });
            }
            let (operations, left) = plan_natural_files(&spec, args.as_ref(), files);
            if !left.is_empty() { return Err("natural-source.file-refused".to_owned()); }
            let mut applied = false;
            for operation in operations {
                if worker_cancel.is_cancelled_now() { break; }
                let extent = u32::try_from(operation.extent).map_err(|_| "natural-source.file-too-large")?;
                let declaration = NaturalSourceWireDeclaration { format_kind: action.clone(), media_type: spec.media_type.clone(), extension: operation.extension, binary: true };
                let wire_action = NaturalSourceWireAction { id: action.clone(), args: semio_os_kernel::pack_rt::encode_wire_value(&operation.args) };
                applied |= program.send_native_natural_action(instance, declaration, wire_action, JoinedFiles::new(operation.files), extent, &worker_cancel, &mut notice, |completed, total| {
                    worker_progress.1.store(total, Ordering::Release);
                    worker_progress.0.store(completed, Ordering::Release);
                    if completed == total || completed % (256 * 1024) == 0 { semio_renderer_wgpu_host_base::wake_host(); }
                }).await?;
            }
            Ok(applied)
        }.await;
        let unconfirmed = result.as_ref().is_err_and(|error| error.starts_with("natural-source.unconfirmed-retirement:"));
        (result, notice, unconfirmed)
    });
    #[cfg(target_arch = "wasm32")]
    let answer = ShellDetached::spawn_waking(browser_picker(program, instance, action, spec, args, multiple, worker_cancel, worker_progress));
    NaturalActionTask { id, name, owner, controller, program: identity, observed: (0, 0), cancel, progress, answer }
}

#[cfg(target_arch = "wasm32")]
async fn release_tokens(tokens: &[u32], released: &std::rc::Rc<std::cell::RefCell<std::collections::HashSet<u32>>>) -> Result<(), String> {
    let mut failure = None;
    for &token in tokens {
        if released.borrow().contains(&token) { continue; }
        let request = serde_json::json!({ "op": "release-picked-file", "token": token }).to_string();
        match semio_renderer_wgpu_host_base::host_io_call(&request, None).await {
            Ok(_) => { released.borrow_mut().insert(token); }
            Err(error) => { if failure.is_none() { failure = Some(error); } }
        }
    }
    failure.map_or(Ok(()), Err)
}

#[cfg(any(test, target_arch = "wasm32"))]
fn joined_file_ranges(files: &[(u32, u64)], start: u32, end: u32) -> Result<Vec<(u32, u64, u64)>, String> {
    if start > end || end - start > 1024 * 1024 { return Err("natural-source.invalid-range".into()); }
    let mut offset = 0u64;
    let mut ranges = Vec::new();
    for &(token, size) in files {
        let next = offset.checked_add(size).ok_or("natural-source.invalid-range")?;
        let from = u64::from(start).max(offset);
        let to = u64::from(end).min(next);
        if from < to { ranges.push((token, from - offset, to - offset)); }
        offset = next;
    }
    if u64::from(end) > offset { return Err("natural-source.invalid-range".into()); }
    Ok(ranges)
}

#[cfg(target_arch = "wasm32")]
async fn read_joined_range(files: &[(u32, u64)], start: u32, end: u32) -> Result<Vec<u8>, String> {
    use super::staged_doc_open__theme_file_import_and_accessibility::read_picked_range;
    let ranges = joined_file_ranges(files, start, end)?;
    let mut bytes = Vec::with_capacity((end - start) as usize);
    for (token, from, to) in ranges {
        bytes.extend_from_slice(&read_picked_range(token, from, to).await?);
    }
    Ok(bytes)
}

#[cfg(any(test, target_arch = "wasm32"))]
fn settle_browser_custody(result: Result<bool, String>, cleanup: Result<(), String>) -> (Result<bool, String>, bool) {
    let unconfirmed = cleanup.is_err() || result.as_ref().is_err_and(|error| error.contains("unconfirmed-retirement"));
    let result = match result { Ok(applied) => cleanup.map(|()| applied), Err(error) => Err(error) };
    (result, unconfirmed)
}

#[cfg(target_arch = "wasm32")]
async fn browser_picker(
    program: ProgramBridgeEntry, instance: u32, action: String, spec: crate::natural_file_plan::NaturalFileAction,
    args: Option<semio_framework::DslValue>, multiple: bool, cancel: CancelToken, progress: Arc<(AtomicU64, AtomicU64)>,
) -> (Result<bool, String>, Option<Vec<u8>>, bool) {
    use crate::natural_file_plan::{plan_natural_files, NaturalFileItem};
    use super::staged_doc_open__theme_file_import_and_accessibility::BrowserPickedFile;
    use semio_renderer_wgpu_host_base::host_io_call;
    use semio_renderer_wgpu_program_bridge::{BrowserNaturalControl, BrowserNaturalRange};
    use std::{cell::RefCell, collections::HashSet, rc::Rc};
    let notice = Rc::new(RefCell::new(None));
    let heard = Rc::clone(&notice);
    let cleanup_failed = std::cell::Cell::new(false);
    let result = async {
        if cancel.is_cancelled_now() { return Ok(false); }
        if !program.supports_browser_natural_action() { return Err("natural-source.owner-unavailable".into()); }
        let op = if multiple { "request-picked-files" } else { "request-picked-file" };
        let answer = host_io_call(&serde_json::json!({ "op": op, "accept": spec.accept.join(",") }).to_string(), None).await?;
        let files = if multiple {
            serde_json::from_str::<Vec<BrowserPickedFile>>(&answer).map_err(|error| error.to_string())?
        } else {
            serde_json::from_str::<Option<BrowserPickedFile>>(&answer).map_err(|error| error.to_string())?.into_iter().collect()
        };
        if files.is_empty() { return Ok(false); }
        let tokens: Vec<u32> = files.iter().map(|file| file.token).collect();
        let sizes: std::collections::HashMap<u32, u64> = files.iter().map(|file| (file.token, file.size)).collect();
        let released = Rc::new(RefCell::new(HashSet::new()));
        let result = async {
            if cancel.is_cancelled_now() { return Ok(false); }
            let (operations, left) = plan_natural_files(&spec, args.as_ref(), files.into_iter().map(|file| NaturalFileItem { handle: file.token, name: file.name, size: file.size, media_type: file.mime }).collect());
            if !left.is_empty() { return Err("natural-source.file-refused".to_owned()); }
            let mut applied = false;
            for operation in operations {
                if cancel.is_cancelled_now() { break; }
                let size = u32::try_from(operation.extent).map_err(|_| "natural-source.file-too-large")?;
                let parts: Vec<(u32, u64)> = operation.files.iter().map(|token| (*token, sizes[token])).collect();
                let selected = operation.files;
                let selected_released = Rc::clone(&released);
                let cancel_probe = cancel.clone();
                let task_progress = Arc::clone(&progress);
                let task_notice = Rc::clone(&heard);
                program.send_browser_natural_action(
                    instance,
                    NaturalSourceWireDeclaration { format_kind: action.clone(), extension: operation.extension, media_type: spec.media_type.clone(), binary: true },
                    NaturalSourceWireAction { id: action.clone(), args: semio_os_kernel::pack_rt::encode_wire_value(&operation.args) },
                    BrowserNaturalRange {
                        size,
                        read: Box::new(move |start, end| { let parts = parts.clone(); Box::pin(async move { read_joined_range(&parts, start, end).await }) }),
                        release: Box::new(move || { let selected = selected.clone(); let released = Rc::clone(&selected_released); Box::pin(async move { release_tokens(&selected, &released).await }) }),
                    },
                    BrowserNaturalControl {
                        cancelled: Box::new(move || cancel_probe.is_cancelled_now()),
                        progress: Box::new(move |completed, total| {
                            task_progress.0.store(u64::from(completed), Ordering::Release);
                            task_progress.1.store(u64::from(total.unwrap_or(completed)), Ordering::Release);
                            semio_renderer_wgpu_program_bridge::wake_js_plugin_reload();
                        }),
                        notice: Box::new(move |bytes| *task_notice.borrow_mut() = Some(bytes)),
                    },
                ).await?;
                applied = true;
            }
            Ok(applied)
        }.await;
        let result = match result {
            Err(error) if cancel.is_cancelled_now() && error.contains("AbortError") && !error.contains("unconfirmed-retirement") => Ok(false),
            result => result,
        };
        let cleanup = release_tokens(&tokens, &released).await;
        let (result, unconfirmed) = settle_browser_custody(result, cleanup);
        cleanup_failed.set(unconfirmed);
        result
    }.await;
    let unconfirmed = cleanup_failed.get() || result.as_ref().is_err_and(|error| error.contains("unconfirmed-retirement"));
    (result, notice.take(), unconfirmed)
}

/// 📨️ A settled or changed natural-file transfer.
pub struct NaturalActionPoll {
    pub owner: (String, u32),
    pub result: Option<Result<bool, String>>,
    pub notice: Option<Vec<u8>>,
}

/// 🛑️ A source transfer whose mounted program could not confirm retirement.
pub struct NaturalActionRetirement {
    owner: (String, u32),
    program: ProgramBridgeEntry,
}

fn same_mounted_program(current: &ProgramBridgeEntry, expected: &ProgramBridgeEntry) -> bool {
    #[cfg(not(target_arch = "wasm32"))]
    { expected.native_generation_is_active() && current.same_native_identity(expected) }
    #[cfg(target_arch = "wasm32")]
    { current.same_browser_identity(expected) }
}

fn action_blocked(blocked: &[NaturalActionRetirement], owner: &(String, u32), program: &ProgramBridgeEntry) -> bool {
    blocked.iter().any(|blocked| &blocked.owner == owner && same_mounted_program(program, &blocked.program))
}

impl OpeningState {
    /// 📥️ Queues a declared action behind every unresolved native action.
    pub fn queue_natural_action(&mut self, mut request: NaturalActionRequest) -> bool {
        if action_blocked(&self.blocked_natural_actions, &request.owner, &request.program) || self.pending_natural_actions.len() >= 128 { return false; }
        request.id = self.import_transfer_next;
        self.import_transfer_next = request.id.wrapping_add(1).max(1);
        self.pending_natural_actions.push_back(request);
        #[cfg(not(target_arch = "wasm32"))]
        semio_renderer_wgpu_host_base::wake_host();
        #[cfg(target_arch = "wasm32")]
        semio_renderer_wgpu_program_bridge::wake_js_plugin_reload();
        true
    }

    /// 🛑️ Cancels a running transfer without releasing its lane before retirement.
    pub fn cancel_natural_action(&mut self, id: u64) -> bool {
        if let Some(position) = self.pending_natural_actions.iter().position(|request| request.id == id) {
            self.pending_natural_actions.remove(position);
            return true;
        }
        let Some(task) = self.natural_actions.iter().find(|task| task.id == id) else { return false; };
        task.cancel.cancel_now();
        true
    }

    /// ⏱️ Advances owner-scoped tasks and starts the next only after the previous receipt.
    pub fn poll_natural_actions(&mut self, docs: &DocumentState, plugins: &PluginState) -> Vec<NaturalActionPoll> {
        let owner_session = |owner: &(String, u32), controller: Option<&str>| {
            docs.session.iter().chain(docs.spawned_session.iter()).any(|session|
                session.plugin_id == owner.0 && session.instance_id == owner.1 &&
                controller.is_none_or(|controller| session.app.controller_id == controller))
        };
        let mounted = |owner: &(String, u32), expected: &ProgramBridgeEntry| {
            plugins.plugins.iter().any(|program| program.plugin_id == owner.0 && same_mounted_program(program, expected))
        };
        let live = |owner: &(String, u32), controller: &str, expected: &ProgramBridgeEntry| {
            owner_session(owner, Some(controller)) && mounted(owner, expected)
        };
        let mut receipts = Vec::new();
        self.blocked_natural_actions.retain(|blocked| owner_session(&blocked.owner, None) && mounted(&blocked.owner, &blocked.program));
        let blocked = &mut self.blocked_natural_actions;
        self.natural_actions.retain_mut(|task| {
            let mounted = live(&task.owner, &task.controller, &task.program);
            if !mounted { task.cancel.cancel_now(); }
            let answer = task.answer.take();
            let now = (task.progress.0.load(Ordering::Acquire), task.progress.1.load(Ordering::Acquire));
            if mounted && answer.as_ref().is_some_and(|(result, _, unconfirmed)| result.is_err() && *unconfirmed) {
                blocked.push(NaturalActionRetirement { owner: task.owner.clone(), program: task.program.clone() });
            }
            let settled = answer.is_some();
            if mounted && (settled || now != task.observed) {
                let (result, notice) = answer.map_or((None, None), |(result, notice, _)| (Some(result), notice));
                receipts.push(NaturalActionPoll { owner: task.owner.clone(), result, notice });
            }
            task.observed = now;
            !settled
        });
        if self.natural_actions.is_empty() {
            while let Some(request) = self.pending_natural_actions.pop_front() {
                if action_blocked(&self.blocked_natural_actions, &request.owner, &request.program) || !live(&request.owner, &request.controller, &request.program) { continue; }
                let id = request.id;
                receipts.push(NaturalActionPoll { owner: request.owner.clone(), result: None, notice: None });
                self.natural_actions.push(start_picker(id, request));
                break;
            }
        }
        receipts
    }
}

#[cfg(test)]
mod range_tests {
    use super::{joined_file_ranges, settle_browser_custody};

    #[test]
    fn custody_follows_fixture() {
        let rows: serde_json::Value = serde_json::from_str(include_str!("custody-cases.json")).unwrap();
        for row in rows.as_array().unwrap() {
            let sender = row["senderError"].as_str().map_or(Ok(true), |error| Err(error.to_owned()));
            let cleanup = row["cleanupError"].as_str().map_or(Ok(()), |error| Err(error.to_owned()));
            let expected = row["expectedError"].as_str().map_or(Ok(true), |error| Err(error.to_owned()));
            assert_eq!(settle_browser_custody(sender, cleanup), (expected, row["blocked"].as_bool().unwrap()));
        }
    }

    #[test]
    fn joined_ranges_follow_fixture() {
        let rows: serde_json::Value = serde_json::from_str(include_str!("joined-ranges.json")).unwrap();
        for row in rows.as_array().unwrap() {
            let files: Vec<(u32, u64)> = serde_json::from_value(row["files"].clone()).unwrap();
            let start = row["start"].as_u64().unwrap() as u32;
            let end = row["end"].as_u64().unwrap() as u32;
            let expected: Option<Vec<(u32, u64, u64)>> = serde_json::from_value(row["ranges"].clone()).unwrap();
            assert_eq!(joined_file_ranges(&files, start, end).ok(), expected);
        }
    }
}
