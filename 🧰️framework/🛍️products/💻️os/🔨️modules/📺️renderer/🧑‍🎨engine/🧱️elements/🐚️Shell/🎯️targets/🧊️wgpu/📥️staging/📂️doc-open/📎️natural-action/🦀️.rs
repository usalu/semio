//! 📎️ Native shell tasks of the paged natural-file route: one task per operation of a declared import action, with the
//! transfer's progress and Cancel. Mounted by the edits in the draw ticket's `🖼️large-content.md`.
use super::*;
use semio_framework::kernel::{NaturalSourceWireAction, NaturalSourceWireDeclaration};
use std::{collections::VecDeque, fs::File, io::Read, path::PathBuf, sync::{Arc, atomic::{AtomicU64, Ordering}}};

/// 🔗️ The files of one operation read as one source, each opened when the one before it ends.
pub struct JoinedFiles {
    paths: VecDeque<PathBuf>,
    open: Option<File>,
}

impl JoinedFiles {
    pub fn new(paths: Vec<PathBuf>) -> Self {
        Self { paths: paths.into(), open: None }
    }
}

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

/// 🏃️ One running operation; dropping it cancels the guest's job, which then publishes nothing.
pub struct NaturalActionTask {
    pub id: u64,
    pub name: String,
    pub cancel: CancelToken,
    pub progress: Arc<(AtomicU64, AtomicU64)>,
    pub answer: ShellDetached<(Result<bool, String>, Option<Vec<u8>>)>,
}

impl Drop for NaturalActionTask {
    fn drop(&mut self) {
        self.cancel.cancel_now();
    }
}

/// 🚀️ Sends one planned operation to the live instance; the answer carries the guest's packed notice.
#[allow(clippy::too_many_arguments)]
pub fn start_natural_action(
    id: u64, name: String, program: ProgramBridgeEntry, instance: u32, action: String, media_type: String,
    extension: String, args: &semio_framework::DslValue, extent: u32, paths: Vec<PathBuf>,
) -> NaturalActionTask {
    let declaration = NaturalSourceWireDeclaration { format_kind: action.clone(), media_type, extension, binary: true };
    let action = NaturalSourceWireAction { id: action, args: semio_os_kernel::pack_rt::encode_wire_value(args) };
    let cancel = CancelToken::root_now();
    let worker_cancel = cancel.clone();
    let progress = Arc::new((AtomicU64::new(0), AtomicU64::new(0)));
    let worker_progress = Arc::clone(&progress);
    let answer = ShellDetached::spawn(async move {
        let mut notice = None;
        let outcome = program
            .send_native_natural_action(instance, declaration, action, JoinedFiles::new(paths), extent, &worker_cancel, &mut notice, |completed, total| {
                worker_progress.1.store(total, Ordering::Release);
                worker_progress.0.store(completed, Ordering::Release);
            })
            .await;
        (outcome, notice)
    });
    NaturalActionTask { id, name, cancel, progress, answer }
}
